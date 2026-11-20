//! Humbled Signer Service
//!
//! Provides the core signing and key generation logic for Humbled.
//! In accordance with the security policy:
//! - Ephemeral identities can be generated on demand.
//! - Public keys can be exported in OpenSSH wire format and authorized_keys format.
//! - Signatures are generated over arbitrary challenge payloads using pure-Rust constant-time Ed25519.
//! - Private key export is PERMANENTLY PROHIBITED.

use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use rand::rngs::OsRng;
use std::sync::{Arc, Mutex};
use thiserror::Error;

use humbled_protocol::*;

pub const SIGNER_NAME: &str = "humbled-signer";
pub const SIGNER_VERSION: &str = "0.1.0";

#[derive(Error, Debug, PartialEq, Eq)]
pub enum SignerError {
    #[error("No identity currently loaded; generate one first")]
    NoIdentity,
    #[error("Private key export is strictly forbidden by policy")]
    NotPermitted,
    #[error("Invalid payload: {0}")]
    InvalidPayload(String),
    #[error("Internal signer error: {0}")]
    Internal(String),
}

pub struct KeyState {
    signing_key: SigningKey,
    _verifying_key: VerifyingKey,
    _comment: String,
    pubkey_info: PublicKeyInfo,
}

#[derive(Clone)]
pub struct SignerService {
    state: Arc<Mutex<Option<KeyState>>>,
}

impl Default for SignerService {
    fn default() -> Self {
        Self::new()
    }
}

impl SignerService {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(None)),
        }
    }

    /// Creates a signer service pre-seeded with a new ephemeral identity.
    pub fn with_ephemeral_identity(comment: &str) -> Self {
        let service = Self::new();
        service
            .generate_identity(comment)
            .expect("failed to generate initial identity");
        service
    }

    /// Creates a signer service pre-seeded with a specific 32-byte Ed25519 seed.
    pub fn from_seed(seed: [u8; 32], comment: &str) -> Self {
        let service = Self::new();
        service.load_from_seed(seed, comment).expect("valid seed");
        service
    }

    /// Creates a signer service initialized with the hardcoded Dabao static identity.
    pub fn dabao_static() -> Self {
        Self::from_seed(DABAO_STATIC_SEED, "dabao@humbled-chip")
    }

    /// Loads an identity from an OpenSSH private key file (e.g. ~/.ssh/id_ed25519).
    pub fn from_openssh_key_file<P: AsRef<std::path::Path>>(path: P) -> Result<Self, SignerError> {
        let content =
            std::fs::read_to_string(path).map_err(|e| SignerError::Internal(e.to_string()))?;
        let (seed, comment) = parse_openssh_ed25519_private_key(&content)
            .map_err(|e| SignerError::InvalidPayload(e.to_string()))?;
        let service = Self::new();
        service.load_from_seed(seed, &comment)?;
        Ok(service)
    }

    /// Loads a private key from a 32-byte seed.
    pub fn load_from_seed(
        &self,
        seed: [u8; 32],
        comment: &str,
    ) -> Result<PublicKeyInfo, SignerError> {
        let signing_key = SigningKey::from_bytes(&seed);
        let verifying_key = signing_key.verifying_key();
        let pub_bytes = *verifying_key.as_bytes();

        let ssh_wire_blob = encode_ed25519_public_wire(&pub_bytes);
        let authorized_keys_line = make_authorized_keys_line(&ssh_wire_blob, comment);
        let fingerprint = calculate_fingerprint(&ssh_wire_blob);

        let pubkey_info = PublicKeyInfo {
            algorithm: SSH_KEY_TYPE.to_string(),
            public_key_raw: pub_bytes.to_vec(),
            ssh_wire_blob,
            authorized_keys_line,
            fingerprint,
        };

        let mut lock = self
            .state
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;
        *lock = Some(KeyState {
            signing_key,
            _verifying_key: verifying_key,
            _comment: comment.to_string(),
            pubkey_info: pubkey_info.clone(),
        });

        Ok(pubkey_info)
    }

    /// Generates a fresh ephemeral Ed25519 identity inside the service.
    /// The private key is retained in memory and never exported.
    pub fn generate_identity(&self, comment: &str) -> Result<PublicKeyInfo, SignerError> {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        let pub_bytes = *verifying_key.as_bytes();

        let ssh_wire_blob = encode_ed25519_public_wire(&pub_bytes);
        let authorized_keys_line = make_authorized_keys_line(&ssh_wire_blob, comment);
        let fingerprint = calculate_fingerprint(&ssh_wire_blob);

        let pubkey_info = PublicKeyInfo {
            algorithm: SSH_KEY_TYPE.to_string(),
            public_key_raw: pub_bytes.to_vec(),
            ssh_wire_blob,
            authorized_keys_line,
            fingerprint,
        };

        let mut lock = self
            .state
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;
        *lock = Some(KeyState {
            signing_key,
            _verifying_key: verifying_key,
            _comment: comment.to_string(),
            pubkey_info: pubkey_info.clone(),
        });

        Ok(pubkey_info)
    }

    /// Service version metadata.
    pub fn get_version(&self) -> VersionInfo {
        VersionInfo {
            name: SIGNER_NAME.to_string(),
            version: SIGNER_VERSION.to_string(),
            tagline: PRODUCT_TAGLINE.to_string(),
            banner: DEV_MODE_BANNER.to_string(),
        }
    }

    /// Service capabilities metadata.
    pub fn get_capabilities(&self) -> CapabilitiesInfo {
        CapabilitiesInfo {
            algorithms: vec![SSH_KEY_TYPE.to_string()],
            max_payload_len: MAX_PAYLOAD_LEN,
            hardware_key_protection: false,
        }
    }

    /// Returns public key representation (wire format, authorized_keys line, SHA256 fingerprint).
    pub fn get_public_key(&self) -> Result<PublicKeyInfo, SignerError> {
        let lock = self
            .state
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;
        let state = lock.as_ref().ok_or(SignerError::NoIdentity)?;
        Ok(state.pubkey_info.clone())
    }

    /// Signs an arbitrary challenge/payload using the loaded identity.
    /// Returns OpenSSH wire-encoded signature block:
    /// string "ssh-ed25519" || string signature_bytes
    pub fn sign(&self, payload: &[u8]) -> Result<SignResponsePayload, SignerError> {
        if payload.is_empty() {
            return Err(SignerError::InvalidPayload(
                "Payload cannot be empty".to_string(),
            ));
        }
        if payload.len() > MAX_PAYLOAD_LEN {
            return Err(SignerError::InvalidPayload(format!(
                "Payload size {} exceeds limit {}",
                payload.len(),
                MAX_PAYLOAD_LEN
            )));
        }

        let lock = self
            .state
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;
        let state = lock.as_ref().ok_or(SignerError::NoIdentity)?;

        let sig = state.signing_key.sign(payload);
        let sig_bytes = sig.to_bytes();
        let ssh_signature_blob = encode_ed25519_signature_wire(&sig_bytes);

        Ok(SignResponsePayload {
            algorithm: SSH_KEY_TYPE.to_string(),
            signature_raw: sig_bytes.to_vec(),
            ssh_signature_blob,
        })
    }

    /// Explicitly forbidden: export private key.
    /// MUST ALWAYS return `Err(SignerError::NotPermitted)`.
    pub fn export_private_key(&self) -> Result<Vec<u8>, SignerError> {
        Err(SignerError::NotPermitted)
    }

    /// Dispatches a high-level Humbled Request and generates a Response.
    pub fn dispatch(&self, request: &Request) -> Response {
        match request.op {
            Opcode::Ping => Response::ok(request.req_id, request.payload.clone())
                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string())),
            Opcode::GetVersion => {
                let ver = self.get_version();
                let payload = serde_json::to_vec(&ver).unwrap_or_default();
                Response::ok(request.req_id, payload)
                    .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
            }
            Opcode::GetCapabilities => {
                let caps = self.get_capabilities();
                let payload = serde_json::to_vec(&caps).unwrap_or_default();
                Response::ok(request.req_id, payload)
                    .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
            }
            Opcode::GenerateEphemeralIdentity => {
                let comment = if request.payload.is_empty() {
                    "humbled-ephemeral@xous".to_string()
                } else {
                    String::from_utf8_lossy(&request.payload).to_string()
                };
                match self.generate_identity(&comment) {
                    Ok(pubkey) => {
                        let payload = serde_json::to_vec(&pubkey).unwrap_or_default();
                        Response::ok(request.req_id, payload)
                            .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                    }
                    Err(e) => Response::error(request.req_id, &e.to_string()),
                }
            }
            Opcode::GetPublicKey => match self.get_public_key() {
                Ok(pubkey) => {
                    let payload = serde_json::to_vec(&pubkey).unwrap_or_default();
                    Response::ok(request.req_id, payload)
                        .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                }
                Err(e) => Response::error(request.req_id, &e.to_string()),
            },
            Opcode::Sign => {
                let sign_req: Result<SignRequestPayload, _> =
                    serde_json::from_slice(&request.payload);
                match sign_req {
                    Ok(req) => match self.sign(&req.data) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => {
                        Response::error(request.req_id, &format!("Invalid sign request json: {e}"))
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humbled_test_support::verify_ssh_wire_signature;

    #[test]
    fn test_initial_state_requires_identity() {
        let signer = SignerService::new();
        assert_eq!(signer.get_public_key(), Err(SignerError::NoIdentity));
        assert_eq!(signer.sign(b"test"), Err(SignerError::NoIdentity));
    }

    #[test]
    fn test_generate_and_sign_roundtrip() {
        let signer = SignerService::new();
        let id = signer
            .generate_identity("test-user@humbled")
            .expect("generation failed");
        assert!(id.authorized_keys_line.contains("test-user@humbled"));
        assert!(id.fingerprint.starts_with("SHA256:"));

        let pub_resp = signer.get_public_key().expect("pubkey failed");
        assert_eq!(pub_resp.ssh_wire_blob, id.ssh_wire_blob);

        let data = b"SSH authentication challenge payload";
        let sign_resp = signer.sign(data).expect("signing failed");
        assert_eq!(sign_resp.algorithm, SSH_KEY_TYPE);

        // Verify with test support helper using OpenSSH wire format
        let valid =
            verify_ssh_wire_signature(&id.public_key_raw, data, &sign_resp.ssh_signature_blob);
        assert!(valid, "SSH wire signature verification must succeed");
    }

    #[test]
    fn test_dabao_static_identity() {
        let signer1 = SignerService::dabao_static();
        let signer2 = SignerService::dabao_static();

        let pk1 = signer1.get_public_key().unwrap();
        let pk2 = signer2.get_public_key().unwrap();

        // Dabao static key must be perfectly reproducible across instances
        assert_eq!(pk1.public_key_raw, pk2.public_key_raw);
        assert_eq!(pk1.fingerprint, pk2.fingerprint);
        assert!(pk1.authorized_keys_line.contains("dabao@humbled-chip"));

        // Signature must verify against static public key
        let challenge = b"DABAO_CHALLENGE";
        let sig = signer1.sign(challenge).unwrap();
        assert!(verify_ssh_wire_signature(
            &pk1.public_key_raw,
            challenge,
            &sig.ssh_signature_blob
        ));
    }

    #[test]
    fn test_export_private_key_strictly_forbidden() {
        let signer = SignerService::with_ephemeral_identity("secure@humbled");
        let res = signer.export_private_key();
        assert_eq!(res, Err(SignerError::NotPermitted));
    }

    #[test]
    fn test_ping_dispatch() {
        let signer = SignerService::new();
        let ping_body = b"ping-12345".to_vec();
        let req = Request::new(Opcode::Ping, 1, ping_body.clone()).unwrap();
        let resp = signer.dispatch(&req);

        assert_eq!(resp.status, StatusCode::Ok);
        assert_eq!(resp.payload, ping_body);
    }

    #[test]
    fn test_version_and_capabilities() {
        let signer = SignerService::new();
        let ver = signer.get_version();
        assert_eq!(ver.name, SIGNER_NAME);
        assert_eq!(ver.version, SIGNER_VERSION);
        assert_eq!(ver.tagline, PRODUCT_TAGLINE);

        let caps = signer.get_capabilities();
        assert!(!caps.hardware_key_protection);
        assert_eq!(caps.algorithms, vec![SSH_KEY_TYPE]);
    }
}
