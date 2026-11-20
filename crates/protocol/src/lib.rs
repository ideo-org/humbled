use std::convert::TryFrom;
use thiserror::Error;

pub const MAGIC: [u8; 4] = *b"HMBL";
pub const PROTOCOL_VERSION: u8 = 1;
pub const MAX_PAYLOAD_LEN: usize = 65536;
pub const HEADER_LEN: usize = 14;

pub const DEV_MODE_BANNER: &str = "DEVELOPMENT MODE — AUTOMATIC SIGNING — EPHEMERAL TEST IDENTITY";
pub const PRODUCT_TAGLINE: &str = "Your laptop can ask. The chip decides.";
pub const SSH_KEY_TYPE: &str = "ssh-ed25519";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Opcode {
    Ping = 0,
    GetVersion = 1,
    GetCapabilities = 2,
    GenerateEphemeralIdentity = 3,
    GetPublicKey = 4,
    Sign = 5,
}

impl TryFrom<u8> for Opcode {
    type Error = ProtocolError;

    fn try_from(v: u8) -> Result<Self, ProtocolError> {
        match v {
            0 => Ok(Opcode::Ping),
            1 => Ok(Opcode::GetVersion),
            2 => Ok(Opcode::GetCapabilities),
            3 => Ok(Opcode::GenerateEphemeralIdentity),
            4 => Ok(Opcode::GetPublicKey),
            5 => Ok(Opcode::Sign),
            other => Err(ProtocolError::UnsupportedOpcode(other)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum StatusCode {
    Ok = 0,
    Error = 1,
}

impl TryFrom<u8> for StatusCode {
    type Error = ProtocolError;

    fn try_from(v: u8) -> Result<Self, ProtocolError> {
        match v {
            0 => Ok(StatusCode::Ok),
            1 => Ok(StatusCode::Error),
            other => Err(ProtocolError::InvalidStatus(other)),
        }
    }
}

#[derive(Error, Debug, PartialEq, Eq)]
pub enum ProtocolError {
    #[error("Message too short: received {0} bytes, expected at least {HEADER_LEN}")]
    TooShort(usize),
    #[error("Invalid magic: expected {expected:?}, got {actual:?}")]
    InvalidMagic { expected: [u8; 4], actual: [u8; 4] },
    #[error("Unsupported protocol version: {0} (expected {PROTOCOL_VERSION})")]
    UnsupportedVersion(u8),
    #[error("Unsupported opcode: {0}")]
    UnsupportedOpcode(u8),
    #[error("Invalid status code: {0}")]
    InvalidStatus(u8),
    #[error("Payload length {0} exceeds maximum allowed {MAX_PAYLOAD_LEN}")]
    PayloadTooLarge(usize),
    #[error("Incomplete payload: expected {expected} bytes, available {available}")]
    IncompletePayload { expected: usize, available: usize },
    #[error("Payload serialization error: {0}")]
    Serialization(String),
    #[error("I/O error: {0}")]
    Io(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub version: u8,
    pub op: Opcode,
    pub req_id: u32,
    pub payload: Vec<u8>,
}

impl Request {
    pub fn new(op: Opcode, req_id: u32, payload: Vec<u8>) -> Result<Self, ProtocolError> {
        if payload.len() > MAX_PAYLOAD_LEN {
            return Err(ProtocolError::PayloadTooLarge(payload.len()));
        }
        Ok(Self {
            version: PROTOCOL_VERSION,
            op,
            req_id,
            payload,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(HEADER_LEN + self.payload.len());
        buf.extend_from_slice(&MAGIC);
        buf.push(self.version);
        buf.push(self.op as u8);
        buf.extend_from_slice(&self.req_id.to_be_bytes());
        buf.extend_from_slice(&(self.payload.len() as u32).to_be_bytes());
        buf.extend_from_slice(&self.payload);
        buf
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ProtocolError> {
        if bytes.len() < HEADER_LEN {
            return Err(ProtocolError::TooShort(bytes.len()));
        }

        let mut actual_magic = [0u8; 4];
        actual_magic.copy_from_slice(&bytes[0..4]);
        if actual_magic != MAGIC {
            return Err(ProtocolError::InvalidMagic {
                expected: MAGIC,
                actual: actual_magic,
            });
        }

        let version = bytes[4];
        if version != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(version));
        }

        let op = Opcode::try_from(bytes[5])?;

        let req_id = u32::from_be_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]);
        let payload_len = u32::from_be_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]) as usize;

        if payload_len > MAX_PAYLOAD_LEN {
            return Err(ProtocolError::PayloadTooLarge(payload_len));
        }

        if bytes.len() < HEADER_LEN + payload_len {
            return Err(ProtocolError::IncompletePayload {
                expected: payload_len,
                available: bytes.len() - HEADER_LEN,
            });
        }

        let payload = bytes[HEADER_LEN..HEADER_LEN + payload_len].to_vec();

        Ok(Self {
            version,
            op,
            req_id,
            payload,
        })
    }

    pub fn read_from<R: std::io::Read>(reader: &mut R) -> Result<Self, ProtocolError> {
        let mut header = [0u8; HEADER_LEN];
        reader
            .read_exact(&mut header)
            .map_err(|e| ProtocolError::Io(e.to_string()))?;
        let mut actual_magic = [0u8; 4];
        actual_magic.copy_from_slice(&header[0..4]);
        if actual_magic != MAGIC {
            return Err(ProtocolError::InvalidMagic {
                expected: MAGIC,
                actual: actual_magic,
            });
        }
        let version = header[4];
        if version != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(version));
        }
        let op = Opcode::try_from(header[5])?;
        let req_id = u32::from_be_bytes([header[6], header[7], header[8], header[9]]);
        let payload_len =
            u32::from_be_bytes([header[10], header[11], header[12], header[13]]) as usize;
        if payload_len > MAX_PAYLOAD_LEN {
            return Err(ProtocolError::PayloadTooLarge(payload_len));
        }
        let mut payload = vec![0u8; payload_len];
        reader
            .read_exact(&mut payload)
            .map_err(|e| ProtocolError::Io(e.to_string()))?;
        Ok(Self {
            version,
            op,
            req_id,
            payload,
        })
    }

    pub fn write_to<W: std::io::Write>(&self, writer: &mut W) -> Result<(), ProtocolError> {
        writer
            .write_all(&self.to_bytes())
            .map_err(|e| ProtocolError::Io(e.to_string()))?;
        writer
            .flush()
            .map_err(|e| ProtocolError::Io(e.to_string()))?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub version: u8,
    pub status: StatusCode,
    pub req_id: u32,
    pub payload: Vec<u8>,
}

impl Response {
    pub fn ok(req_id: u32, payload: Vec<u8>) -> Result<Self, ProtocolError> {
        if payload.len() > MAX_PAYLOAD_LEN {
            return Err(ProtocolError::PayloadTooLarge(payload.len()));
        }
        Ok(Self {
            version: PROTOCOL_VERSION,
            status: StatusCode::Ok,
            req_id,
            payload,
        })
    }

    pub fn error(req_id: u32, message: &str) -> Self {
        let payload = message.as_bytes().to_vec();
        Self {
            version: PROTOCOL_VERSION,
            status: StatusCode::Error,
            req_id,
            payload,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(HEADER_LEN + self.payload.len());
        buf.extend_from_slice(&MAGIC);
        buf.push(self.version);
        buf.push(self.status as u8);
        buf.extend_from_slice(&self.req_id.to_be_bytes());
        buf.extend_from_slice(&(self.payload.len() as u32).to_be_bytes());
        buf.extend_from_slice(&self.payload);
        buf
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ProtocolError> {
        if bytes.len() < HEADER_LEN {
            return Err(ProtocolError::TooShort(bytes.len()));
        }

        let mut actual_magic = [0u8; 4];
        actual_magic.copy_from_slice(&bytes[0..4]);
        if actual_magic != MAGIC {
            return Err(ProtocolError::InvalidMagic {
                expected: MAGIC,
                actual: actual_magic,
            });
        }

        let version = bytes[4];
        if version != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(version));
        }

        let status = StatusCode::try_from(bytes[5])?;

        let req_id = u32::from_be_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]);
        let payload_len = u32::from_be_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]) as usize;

        if payload_len > MAX_PAYLOAD_LEN {
            return Err(ProtocolError::PayloadTooLarge(payload_len));
        }

        if bytes.len() < HEADER_LEN + payload_len {
            return Err(ProtocolError::IncompletePayload {
                expected: payload_len,
                available: bytes.len() - HEADER_LEN,
            });
        }

        let payload = bytes[HEADER_LEN..HEADER_LEN + payload_len].to_vec();

        Ok(Self {
            version,
            status,
            req_id,
            payload,
        })
    }

    pub fn read_from<R: std::io::Read>(reader: &mut R) -> Result<Self, ProtocolError> {
        let mut header = [0u8; HEADER_LEN];
        reader
            .read_exact(&mut header)
            .map_err(|e| ProtocolError::Io(e.to_string()))?;
        let mut actual_magic = [0u8; 4];
        actual_magic.copy_from_slice(&header[0..4]);
        if actual_magic != MAGIC {
            return Err(ProtocolError::InvalidMagic {
                expected: MAGIC,
                actual: actual_magic,
            });
        }
        let version = header[4];
        if version != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(version));
        }
        let status = StatusCode::try_from(header[5])?;
        let req_id = u32::from_be_bytes([header[6], header[7], header[8], header[9]]);
        let payload_len =
            u32::from_be_bytes([header[10], header[11], header[12], header[13]]) as usize;
        if payload_len > MAX_PAYLOAD_LEN {
            return Err(ProtocolError::PayloadTooLarge(payload_len));
        }
        let mut payload = vec![0u8; payload_len];
        reader
            .read_exact(&mut payload)
            .map_err(|e| ProtocolError::Io(e.to_string()))?;
        Ok(Self {
            version,
            status,
            req_id,
            payload,
        })
    }

    pub fn write_to<W: std::io::Write>(&self, writer: &mut W) -> Result<(), ProtocolError> {
        writer
            .write_all(&self.to_bytes())
            .map_err(|e| ProtocolError::Io(e.to_string()))?;
        writer
            .flush()
            .map_err(|e| ProtocolError::Io(e.to_string()))?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// High-level Typed Payloads
// ---------------------------------------------------------------------------

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct VersionInfo {
    pub name: String,
    pub version: String,
    pub tagline: String,
    pub banner: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct CapabilitiesInfo {
    pub algorithms: Vec<String>,
    pub max_payload_len: usize,
    pub hardware_key_protection: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct PublicKeyInfo {
    pub algorithm: String,
    /// 32-byte Ed25519 public key bytes
    pub public_key_raw: Vec<u8>,
    /// Wire-encoded SSH public key blob (string "ssh-ed25519", string <32-bytes>)
    pub ssh_wire_blob: Vec<u8>,
    /// OpenSSH authorized_keys format line: "ssh-ed25519 AAAA... comment"
    pub authorized_keys_line: String,
    /// SHA256 base64 fingerprint (RFC 4716 format: SHA256:...)
    pub fingerprint: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SignRequestPayload {
    pub data: Vec<u8>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SignResponsePayload {
    pub algorithm: String,
    /// 64-byte raw signature
    pub signature_raw: Vec<u8>,
    /// SSH agent wire format: string "ssh-ed25519", string <signature_raw>
    pub ssh_signature_blob: Vec<u8>,
}

// ---------------------------------------------------------------------------
// OpenSSH Wire Encoding Helpers
// ---------------------------------------------------------------------------

pub fn encode_ssh_string(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + s.len());
    out.extend_from_slice(&(s.len() as u32).to_be_bytes());
    out.extend_from_slice(s);
    out
}

pub fn encode_ed25519_public_wire(pubkey: &[u8; 32]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&encode_ssh_string(SSH_KEY_TYPE.as_bytes()));
    out.extend_from_slice(&encode_ssh_string(pubkey));
    out
}

pub fn encode_ed25519_signature_wire(sig: &[u8; 64]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&encode_ssh_string(SSH_KEY_TYPE.as_bytes()));
    out.extend_from_slice(&encode_ssh_string(sig));
    out
}

pub fn base64_encode(data: &[u8]) -> String {
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    let mut i = 0;
    while i < data.len() {
        let b0 = data[i];
        let b1 = if i + 1 < data.len() { data[i + 1] } else { 0 };
        let b2 = if i + 2 < data.len() { data[i + 2] } else { 0 };

        let idx0 = (b0 >> 2) as usize;
        let idx1 = (((b0 & 0x03) << 4) | (b1 >> 4)) as usize;
        let idx2 = (((b1 & 0x0f) << 2) | (b2 >> 6)) as usize;
        let idx3 = (b2 & 0x3f) as usize;

        out.push(CHARSET[idx0] as char);
        out.push(CHARSET[idx1] as char);
        if i + 1 < data.len() {
            out.push(CHARSET[idx2] as char);
        } else {
            out.push('=');
        }
        if i + 2 < data.len() {
            out.push(CHARSET[idx3] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

pub fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    fn char_to_val(c: u8) -> Result<u8, String> {
        match c {
            b'A'..=b'Z' => Ok(c - b'A'),
            b'a'..=b'z' => Ok(c - b'a' + 26),
            b'0'..=b'9' => Ok(c - b'0' + 52),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err(format!("Invalid base64 character: {}", c as char)),
        }
    }

    let trimmed = input.trim_end_matches('=');
    let mut out = Vec::new();
    let bytes = trimmed.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let chunk_len = (bytes.len() - i).min(4);
        let c0 = char_to_val(bytes[i])?;
        let c1 = if chunk_len > 1 {
            char_to_val(bytes[i + 1])?
        } else {
            0
        };
        let c2 = if chunk_len > 2 {
            char_to_val(bytes[i + 2])?
        } else {
            0
        };
        let c3 = if chunk_len > 3 {
            char_to_val(bytes[i + 3])?
        } else {
            0
        };

        out.push((c0 << 2) | (c1 >> 4));
        if chunk_len > 2 {
            out.push(((c1 & 0x0f) << 4) | (c2 >> 2));
        }
        if chunk_len > 3 {
            out.push(((c2 & 0x03) << 6) | c3);
        }
        i += 4;
    }
    Ok(out)
}

pub fn calculate_fingerprint(wire_blob: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let hash = Sha256::digest(wire_blob);
    let mut b64 = base64_encode(&hash);
    while b64.ends_with('=') {
        b64.pop();
    }
    format!("SHA256:{}", b64)
}

pub fn make_authorized_keys_line(wire_blob: &[u8], comment: &str) -> String {
    let b64 = base64_encode(wire_blob);
    format!("{} {} {}", SSH_KEY_TYPE, b64, comment)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_roundtrip() {
        let req = Request::new(Opcode::Sign, 42, b"hello payload".to_vec()).unwrap();
        let bytes = req.to_bytes();
        let parsed = Request::from_bytes(&bytes).unwrap();
        assert_eq!(req, parsed);
    }

    #[test]
    fn test_response_roundtrip() {
        let resp = Response::ok(101, b"success payload".to_vec()).unwrap();
        let bytes = resp.to_bytes();
        let parsed = Response::from_bytes(&bytes).unwrap();
        assert_eq!(resp, parsed);
    }

    #[test]
    fn test_response_error_roundtrip() {
        let resp = Response::error(102, "identity not initialized");
        let bytes = resp.to_bytes();
        let parsed = Response::from_bytes(&bytes).unwrap();
        assert_eq!(parsed.status, StatusCode::Error);
        assert_eq!(parsed.payload, b"identity not initialized");
    }

    #[test]
    fn test_invalid_magic() {
        let mut bytes = Request::new(Opcode::Ping, 1, vec![]).unwrap().to_bytes();
        bytes[0] = b'X';
        assert!(matches!(
            Request::from_bytes(&bytes),
            Err(ProtocolError::InvalidMagic { .. })
        ));
    }

    #[test]
    fn test_unsupported_version() {
        let mut bytes = Request::new(Opcode::Ping, 1, vec![]).unwrap().to_bytes();
        bytes[4] = 99;
        assert!(matches!(
            Request::from_bytes(&bytes),
            Err(ProtocolError::UnsupportedVersion(99))
        ));
    }

    #[test]
    fn test_unsupported_opcode() {
        let mut bytes = Request::new(Opcode::Ping, 1, vec![]).unwrap().to_bytes();
        bytes[5] = 250;
        assert!(matches!(
            Request::from_bytes(&bytes),
            Err(ProtocolError::UnsupportedOpcode(250))
        ));
    }

    #[test]
    fn test_payload_too_large() {
        let big = vec![0u8; MAX_PAYLOAD_LEN + 1];
        assert_eq!(
            Request::new(Opcode::Sign, 1, big),
            Err(ProtocolError::PayloadTooLarge(MAX_PAYLOAD_LEN + 1))
        );
    }

    #[test]
    fn test_base64_and_fingerprint() {
        let data = b"test vector string for base64";
        let enc = base64_encode(data);
        let dec = base64_decode(&enc).unwrap();
        assert_eq!(data.to_vec(), dec);

        let pubkey = [0x42u8; 32];
        let wire = encode_ed25519_public_wire(&pubkey);
        let fp = calculate_fingerprint(&wire);
        assert!(fp.starts_with("SHA256:"));
        let auth_line = make_authorized_keys_line(&wire, "test@host");
        assert!(auth_line.starts_with("ssh-ed25519 "));
        assert!(auth_line.ends_with(" test@host"));
    }
}
