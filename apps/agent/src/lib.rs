//! Humbled SSH-Agent Adapter
//!
//! Implements the SSH agent protocol (RFC-draft / OpenSSH ssh-agent specification)
//! and bridges client signing requests to either:
//! - Hosted Xous Signer (over loopback TCP)
//! - Mock In-Memory Signer (when `--mock` is enabled)

use std::io::{self, Cursor, Read, Write};
use thiserror::Error;

use ed25519_dalek::{Signer, SigningKey};
use humbled_protocol::*;
use humbled_xous_bridge::HumbledClient;
use rand::rngs::OsRng;

// OpenSSH Agent Protocol Message Numbers
pub const SSH_AGENT_FAILURE: u8 = 5;
pub const SSH_AGENT_SUCCESS: u8 = 6;
pub const SSH_AGENTC_REQUEST_IDENTITIES: u8 = 11;
pub const SSH_AGENT_IDENTITIES_ANSWER: u8 = 12;
pub const SSH_AGENTC_SIGN_REQUEST: u8 = 13;
pub const SSH_AGENT_SIGN_RESPONSE: u8 = 14;

#[derive(Error, Debug)]
pub enum AgentError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("Protocol error: {0}")]
    Protocol(String),
    #[error("Backend unavailable: {0}")]
    BackendUnavailable(String),
    #[error("Signing failed: {0}")]
    SigningFailed(String),
    #[error("Key not found")]
    KeyNotFound,
}

pub trait AgentBackend: Send + Sync {
    /// Returns a list of (wire_public_key, comment)
    fn get_identities(&self) -> Result<Vec<(Vec<u8>, String)>, AgentError>;

    /// Signs data with the key corresponding to `wire_public_key`
    fn sign(&self, wire_public_key: &[u8], data: &[u8], flags: u32) -> Result<Vec<u8>, AgentError>;
}

/// Standalone mock backend operating completely in memory.
pub struct MockBackend {
    signing_key: SigningKey,
    wire_public_key: Vec<u8>,
    comment: String,
}

impl MockBackend {
    pub fn new(comment: &str) -> Self {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let pub_bytes = *verifying_key.as_bytes();
        let wire_public_key = encode_ed25519_public_wire(&pub_bytes);

        Self {
            signing_key,
            wire_public_key,
            comment: comment.to_string(),
        }
    }

    pub fn from_seed(seed: [u8; 32], comment: &str) -> Self {
        let signing_key = SigningKey::from_bytes(&seed);
        let verifying_key = signing_key.verifying_key();
        let pub_bytes = *verifying_key.as_bytes();
        let wire_public_key = encode_ed25519_public_wire(&pub_bytes);

        Self {
            signing_key,
            wire_public_key,
            comment: comment.to_string(),
        }
    }

    pub fn dabao_static() -> Self {
        Self::from_seed(DABAO_STATIC_SEED, "dabao@humbled-chip")
    }

    pub fn from_openssh_key_file<P: AsRef<std::path::Path>>(path: P) -> Result<Self, AgentError> {
        let content = std::fs::read_to_string(path).map_err(AgentError::Io)?;
        let (seed, comment) = parse_openssh_ed25519_private_key(&content)
            .map_err(|e| AgentError::Protocol(e.to_string()))?;
        Ok(Self::from_seed(seed, &comment))
    }
}

impl AgentBackend for MockBackend {
    fn get_identities(&self) -> Result<Vec<(Vec<u8>, String)>, AgentError> {
        Ok(vec![(self.wire_public_key.clone(), self.comment.clone())])
    }

    fn sign(
        &self,
        wire_public_key: &[u8],
        data: &[u8],
        _flags: u32,
    ) -> Result<Vec<u8>, AgentError> {
        if wire_public_key != self.wire_public_key.as_slice() {
            return Err(AgentError::KeyNotFound);
        }
        let sig = self.signing_key.sign(data);
        Ok(encode_ed25519_signature_wire(&sig.to_bytes()))
    }
}

/// Hosted backend that relays queries to the Humbled Xous signer over TCP.
pub struct HostedBackend {
    signer_addr: String,
}

impl HostedBackend {
    pub fn new(signer_addr: &str) -> Self {
        Self {
            signer_addr: signer_addr.to_string(),
        }
    }

    fn connect(&self) -> Result<HumbledClient, AgentError> {
        HumbledClient::connect(&self.signer_addr)
            .map_err(|e| AgentError::BackendUnavailable(format!("{}: {}", self.signer_addr, e)))
    }
}

impl AgentBackend for HostedBackend {
    fn get_identities(&self) -> Result<Vec<(Vec<u8>, String)>, AgentError> {
        let mut client = self.connect()?;
        let pk_resp = client
            .get_public_key()
            .map_err(|e| AgentError::BackendUnavailable(e.to_string()))?;

        let comment = pk_resp
            .authorized_keys_line
            .split_whitespace()
            .nth(2)
            .unwrap_or("humbled-hosted@xous")
            .to_string();

        Ok(vec![(pk_resp.ssh_wire_blob, comment)])
    }

    fn sign(
        &self,
        wire_public_key: &[u8],
        data: &[u8],
        _flags: u32,
    ) -> Result<Vec<u8>, AgentError> {
        let mut client = self.connect()?;
        let pk_resp = client
            .get_public_key()
            .map_err(|e| AgentError::BackendUnavailable(e.to_string()))?;

        if wire_public_key != pk_resp.ssh_wire_blob.as_slice() {
            return Err(AgentError::KeyNotFound);
        }

        let sign_resp = client
            .sign(data)
            .map_err(|e| AgentError::SigningFailed(e.to_string()))?;

        Ok(sign_resp.ssh_signature_blob)
    }
}

pub fn read_ssh_string<R: Read>(reader: &mut R) -> io::Result<Vec<u8>> {
    let mut len_bytes = [0u8; 4];
    reader.read_exact(&mut len_bytes)?;
    let len = u32::from_be_bytes(len_bytes) as usize;
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    Ok(buf)
}

pub fn write_ssh_string<W: Write>(writer: &mut W, data: &[u8]) -> io::Result<()> {
    let len = (data.len() as u32).to_be_bytes();
    writer.write_all(&len)?;
    writer.write_all(data)?;
    Ok(())
}

/// Reads a single OpenSSH-agent wire frame: `[u32 length] [payload...]`
pub fn read_agent_packet<R: Read>(reader: &mut R) -> io::Result<Vec<u8>> {
    let mut len_bytes = [0u8; 4];
    reader.read_exact(&mut len_bytes)?;
    let len = u32::from_be_bytes(len_bytes) as usize;

    if len > 256 * 1024 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("agent packet length {len} exceeds limit"),
        ));
    }

    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    Ok(buf)
}

/// Writes a single OpenSSH-agent wire frame: `[u32 length] [payload...]`
pub fn write_agent_packet<W: Write>(writer: &mut W, payload: &[u8]) -> io::Result<()> {
    let len = (payload.len() as u32).to_be_bytes();
    writer.write_all(&len)?;
    writer.write_all(payload)?;
    writer.flush()?;
    Ok(())
}

fn build_failure_packet() -> Vec<u8> {
    vec![SSH_AGENT_FAILURE]
}

/// Processes a single OpenSSH-agent request buffer and produces the response buffer.
pub fn process_agent_request(backend: &dyn AgentBackend, req: &[u8]) -> Vec<u8> {
    if req.is_empty() {
        return build_failure_packet();
    }

    let msg_type = req[0];
    let payload = &req[1..];

    match msg_type {
        SSH_AGENTC_REQUEST_IDENTITIES => match backend.get_identities() {
            Ok(identities) => {
                let mut resp = Vec::new();
                resp.push(SSH_AGENT_IDENTITIES_ANSWER);

                let count = identities.len() as u32;
                resp.extend_from_slice(&count.to_be_bytes());

                for (wire_pubkey, comment) in identities {
                    let _ = write_ssh_string(&mut resp, &wire_pubkey);
                    let _ = write_ssh_string(&mut resp, comment.as_bytes());
                }
                resp
            }
            Err(e) => {
                eprintln!("[WARN] get_identities failed: {e}");
                build_failure_packet()
            }
        },

        SSH_AGENTC_SIGN_REQUEST => {
            let mut cursor = Cursor::new(payload);
            let wire_pubkey = match read_ssh_string(&mut cursor) {
                Ok(k) => k,
                Err(_) => return build_failure_packet(),
            };
            let data_to_sign = match read_ssh_string(&mut cursor) {
                Ok(d) => d,
                Err(_) => return build_failure_packet(),
            };
            let mut flags_bytes = [0u8; 4];
            let flags = match cursor.read_exact(&mut flags_bytes) {
                Ok(_) => u32::from_be_bytes(flags_bytes),
                Err(_) => 0,
            };

            match backend.sign(&wire_pubkey, &data_to_sign, flags) {
                Ok(sig_blob) => {
                    let mut resp = Vec::new();
                    resp.push(SSH_AGENT_SIGN_RESPONSE);
                    let _ = write_ssh_string(&mut resp, &sig_blob);
                    resp
                }
                Err(e) => {
                    eprintln!("[WARN] sign request rejected: {e}");
                    build_failure_packet()
                }
            }
        }

        unknown => {
            eprintln!("[INFO] Unsupported ssh-agent message type: {unknown}");
            build_failure_packet()
        }
    }
}

/// Handles an agent connection until EOF.
pub fn handle_agent_stream<S: Read + Write>(
    backend: &dyn AgentBackend,
    mut stream: S,
) -> io::Result<()> {
    loop {
        let req_buf = match read_agent_packet(&mut stream) {
            Ok(b) => b,
            Err(ref e) if e.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(e),
        };

        let resp_buf = process_agent_request(backend, &req_buf);
        write_agent_packet(&mut stream, &resp_buf)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use humbled_test_support::verify_ssh_wire_signature;

    #[test]
    fn test_mock_backend_request_identities() {
        let mock = MockBackend::new("mock-user@humbled");
        let req = vec![SSH_AGENTC_REQUEST_IDENTITIES];
        let resp = process_agent_request(&mock, &req);

        assert_eq!(resp[0], SSH_AGENT_IDENTITIES_ANSWER);
        let mut cursor = Cursor::new(&resp[1..]);
        let mut count_bytes = [0u8; 4];
        cursor.read_exact(&mut count_bytes).unwrap();
        let count = u32::from_be_bytes(count_bytes);
        assert_eq!(count, 1);

        let pubkey = read_ssh_string(&mut cursor).unwrap();
        let comment = read_ssh_string(&mut cursor).unwrap();
        assert_eq!(String::from_utf8_lossy(&comment), "mock-user@humbled");
        assert!(pubkey.starts_with(b"\0\0\0\x0bssh-ed25519"));
    }

    #[test]
    fn test_mock_backend_sign_request() {
        let mock = MockBackend::new("mock-user@humbled");
        let identities = mock.get_identities().unwrap();
        let (pubkey, _) = &identities[0];

        let challenge = b"TEST_CHALLENGE_PAYLOAD";
        let mut sign_req = vec![SSH_AGENTC_SIGN_REQUEST];
        write_ssh_string(&mut sign_req, pubkey).unwrap();
        write_ssh_string(&mut sign_req, challenge).unwrap();
        sign_req.extend_from_slice(&0u32.to_be_bytes()); // flags = 0

        let resp = process_agent_request(&mock, &sign_req);
        assert_eq!(resp[0], SSH_AGENT_SIGN_RESPONSE);

        let mut cursor = Cursor::new(&resp[1..]);
        let sig_blob = read_ssh_string(&mut cursor).unwrap();

        let raw_pubkey = &pubkey[19..51]; // 4 bytes type len + 11 bytes "ssh-ed25519" + 4 bytes key len = 19 bytes prefix
        let valid = verify_ssh_wire_signature(raw_pubkey, challenge, &sig_blob);
        assert!(
            valid,
            "Mock backend signature must be independently verifiable"
        );
    }

    #[test]
    fn test_unsupported_message_returns_failure() {
        let mock = MockBackend::new("test");
        let req = vec![99]; // unknown opcode
        let resp = process_agent_request(&mock, &req);
        assert_eq!(resp, vec![SSH_AGENT_FAILURE]);
    }

    #[test]
    fn test_wrong_key_signing_returns_failure() {
        let mock = MockBackend::new("test");
        let bogus_key = b"bogus-public-key-bytes";
        let mut sign_req = vec![SSH_AGENTC_SIGN_REQUEST];
        write_ssh_string(&mut sign_req, bogus_key).unwrap();
        write_ssh_string(&mut sign_req, b"data").unwrap();
        sign_req.extend_from_slice(&0u32.to_be_bytes());

        let resp = process_agent_request(&mock, &sign_req);
        assert_eq!(resp, vec![SSH_AGENT_FAILURE]);
    }
}
