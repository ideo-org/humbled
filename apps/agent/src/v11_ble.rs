//! Humbled v1.1.0: Browser-Mediated BLE Signing & Paste Fallback Primitives
//!
//! Implements:
//! - Configurable app origin (`https://app.humbled.ideomind.org` default) and request expiry
//! - One-time fragment token generation & single-use validation
//! - Agent-side OpenSSH Ed25519 signature verification (PRD Section 4)
//! - `HMBL1:<base64url>` paste fallback encoding, checksum verification, and decoding
//! - Single-pending-request enforcement (AG-03) and disconnect cleanup (AG-09)

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use data_encoding::{BASE64, BASE64URL_NOPAD};
use ed25519_dalek::{Signature, VerifyingKey};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const DEFAULT_APP_ORIGIN: &str = match option_env!("HUMBLED_APP_URL") {
    Some(val) if !val.is_empty() => val,
    _ => "https://app.humbled.ideomind.org",
};
pub const DEFAULT_REQUEST_TIMEOUT_SECS: u64 = 60;
pub const MAX_V11_BODY_BYTES: usize = 16 * 1024;
pub const MAX_PASTE_STRING_BYTES: usize = 4096;
pub const PASTE_PREFIX: &str = "HMBL1:";

/// BLE GATT UUIDs recorded in `docs/protocols/v1.1.0-ble-spec.md`.
pub const BLE_SERVICE_UUID: &str = "7a540001-686d-626c-6564-313130000001";
pub const BLE_RX_CHAR_UUID: &str = "7a540001-686d-626c-6564-313130000002";
pub const BLE_TX_CHAR_UUID: &str = "7a540001-686d-626c-6564-313130000003";
pub const BLE_STATUS_CHAR_UUID: &str = "7a540001-686d-626c-6564-313130000004";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasteEnvelope {
    pub v: u8,
    pub req_id: String,
    pub sig: String,
    pub sha256: String,
}

#[derive(Debug, Clone)]
pub struct DecodedPaste {
    pub req_id: String,
    pub signature_blob: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingPublicDetails {
    pub req_id: String,
    pub key_fingerprint: String,
    pub remaining_secs: u64,
    pub payload_digest: String,
    pub data_to_sign_b64: String,
    pub signer_session_id: Option<String>,
    pub skip_1p_protocol: bool,
}

/// Generates a 128-bit CSPRNG request ID (`req-<32 hex chars>`).
pub fn generate_req_id() -> String {
    let mut raw = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut raw);
    format!("req-{}", hex::encode(raw))
}

#[derive(Debug, Clone)]
pub struct PendingSignEntry {
    pub req_id: String,
    pub token_sha256: [u8; 32],
    pub key_fingerprint: String,
    pub ssh_public_key_blob: Vec<u8>,
    pub data_to_sign: Vec<u8>,
    pub expires_at: Instant,
    pub consumed: bool,
    pub submitted_signature: Option<Vec<u8>>,
    pub signer_session_id: Option<String>,
    pub skip_1p_protocol: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubmitError {
    NoPendingRequest,
    Busy,
    Expired,
    TokenInvalidOrReused,
    RequestMismatch,
    MalformedPayload(String),
    InvalidSignature(String),
}

impl std::fmt::Display for SubmitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoPendingRequest => write!(f, "No pending signing request"),
            Self::Busy => write!(f, "Another signing request is already pending"),
            Self::Expired => write!(f, "Pending signing request expired"),
            Self::TokenInvalidOrReused => write!(f, "One-time token invalid, expired, or reused"),
            Self::RequestMismatch => write!(f, "Result does not match active request ID"),
            Self::MalformedPayload(msg) => write!(f, "Malformed payload: {msg}"),
            Self::InvalidSignature(msg) => write!(f, "Signature verification failed: {msg}"),
        }
    }
}

/// Shared single-slot pending signing registry (AG-03, AG-04, AG-09).
#[derive(Clone, Default)]
pub struct PendingSignRegistry {
    inner: Arc<Mutex<Option<PendingSignEntry>>>,
}

impl PendingSignRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a new pending request, returning its one-time fragment token.
    /// Rejects with `SubmitError::Busy` if another unexpired request is active (AG-03).
    pub fn begin(
        &self,
        req_id: String,
        key_fingerprint: String,
        ssh_public_key_blob: Vec<u8>,
        data_to_sign: Vec<u8>,
        timeout: Duration,
    ) -> Result<String, SubmitError> {
        self.begin_with_1p(
            req_id,
            key_fingerprint,
            ssh_public_key_blob,
            data_to_sign,
            timeout,
            None,
            true,
        )
    }

    /// Registers a new pending request with optional linked 1P* signer session tracking.
    #[allow(clippy::too_many_arguments)]
    pub fn begin_with_1p(
        &self,
        req_id: String,
        key_fingerprint: String,
        ssh_public_key_blob: Vec<u8>,
        data_to_sign: Vec<u8>,
        timeout: Duration,
        signer_session_id: Option<String>,
        skip_1p_protocol: bool,
    ) -> Result<String, SubmitError> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(existing) = guard.as_ref() {
            if !existing.consumed && Instant::now() < existing.expires_at {
                return Err(SubmitError::Busy);
            }
        }

        let mut raw_token = [0u8; 24];
        rand::thread_rng().fill_bytes(&mut raw_token);
        let token = BASE64URL_NOPAD.encode(&raw_token);
        let token_sha256: [u8; 32] = Sha256::digest(token.as_bytes()).into();

        *guard = Some(PendingSignEntry {
            req_id,
            token_sha256,
            key_fingerprint,
            ssh_public_key_blob,
            data_to_sign,
            expires_at: Instant::now() + timeout,
            consumed: false,
            submitted_signature: None,
            signer_session_id,
            skip_1p_protocol,
        });

        Ok(token)
    }

    /// Returns `(signer_session_id, skip_1p_protocol)` for an active pending request.
    pub fn check_1p_requirement(&self, req_id: &str) -> Option<(Option<String>, bool)> {
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let entry = guard.as_ref()?;
        if entry.req_id != req_id || entry.consumed || Instant::now() >= entry.expires_at {
            return None;
        }
        Some((entry.signer_session_id.clone(), entry.skip_1p_protocol))
    }

    /// Clears the pending request if `req_id` matches (or unconditionally if empty) (AG-09).
    pub fn clear(&self, req_id: &str) {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if req_id.is_empty() || guard.as_ref().map(|e| e.req_id == req_id).unwrap_or(false) {
            *guard = None;
        }
    }

    /// Returns lightweight public metadata for an active pending request (never returns token).
    pub fn peek_public_status(&self, req_id: &str) -> Option<(String, String, u64)> {
        let details = self.peek_pending_details(req_id)?;
        Some((
            details.req_id,
            details.key_fingerprint,
            details.remaining_secs,
        ))
    }

    /// Returns public metadata + signing payload/digest for an active 128-bit `req_id`.
    /// Never returns the one-time fragment token.
    pub fn peek_pending_details(&self, req_id: &str) -> Option<PendingPublicDetails> {
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let entry = guard.as_ref()?;
        if entry.req_id != req_id || entry.consumed {
            return None;
        }
        let now = Instant::now();
        if now >= entry.expires_at {
            return None;
        }
        let rem = (entry.expires_at - now).as_secs();
        let payload_digest = hex::encode(Sha256::digest(&entry.data_to_sign));
        let data_to_sign_b64 = BASE64.encode(&entry.data_to_sign);
        Some(PendingPublicDetails {
            req_id: entry.req_id.clone(),
            key_fingerprint: entry.key_fingerprint.clone(),
            remaining_secs: rem,
            payload_digest,
            data_to_sign_b64,
            signer_session_id: entry.signer_session_id.clone(),
            skip_1p_protocol: entry.skip_1p_protocol,
        })
    }

    /// Submits a signature from the local server (`POST /api/v1.1/sign-result`),
    /// validating the one-time fragment token, expiry, request ID, and Ed25519 signature.
    pub fn submit_with_token(
        &self,
        req_id: &str,
        token: &str,
        ssh_sig_blob: Vec<u8>,
    ) -> Result<(), SubmitError> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let entry = guard.as_mut().ok_or(SubmitError::NoPendingRequest)?;

        if Instant::now() >= entry.expires_at {
            *guard = None;
            return Err(SubmitError::Expired);
        }

        if entry.consumed {
            return Err(SubmitError::TokenInvalidOrReused);
        }

        if entry.req_id != req_id {
            return Err(SubmitError::RequestMismatch);
        }

        let candidate_hash: [u8; 32] = Sha256::digest(token.as_bytes()).into();
        if !constant_time_eq_32(&candidate_hash, &entry.token_sha256) {
            return Err(SubmitError::TokenInvalidOrReused);
        }

        // Single-use token: invalidate immediately on first attempt.
        entry.consumed = true;

        verify_ssh_ed25519_signature(
            &entry.ssh_public_key_blob,
            &entry.data_to_sign,
            &ssh_sig_blob,
        )
        .map_err(SubmitError::InvalidSignature)?;

        entry.submitted_signature = Some(ssh_sig_blob);
        Ok(())
    }

    /// Validates `req_id` + single-use `token` and immediately cancels/burns the pending slot,
    /// returning any linked signer `session_id` so the daemon can cancel upstream challenge state.
    pub fn cancel_with_token(
        &self,
        req_id: &str,
        token: &str,
    ) -> Result<Option<String>, SubmitError> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let entry = guard.as_mut().ok_or(SubmitError::NoPendingRequest)?;

        if Instant::now() >= entry.expires_at {
            *guard = None;
            return Err(SubmitError::Expired);
        }

        if entry.consumed {
            return Err(SubmitError::TokenInvalidOrReused);
        }

        if entry.req_id != req_id {
            return Err(SubmitError::RequestMismatch);
        }

        let candidate_hash: [u8; 32] = Sha256::digest(token.as_bytes()).into();
        if !constant_time_eq_32(&candidate_hash, &entry.token_sha256) {
            return Err(SubmitError::TokenInvalidOrReused);
        }

        let signer_sid = entry.signer_session_id.clone();
        *guard = None;
        Ok(signer_sid)
    }

    /// Submits a signature via the paste fallback (`humbled paste` -> `POST /api/v1.1/paste`).
    pub fn submit_paste(&self, paste_str: &str) -> Result<String, SubmitError> {
        let decoded =
            decode_and_verify_paste_string(paste_str).map_err(SubmitError::MalformedPayload)?;

        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let entry = guard.as_mut().ok_or(SubmitError::NoPendingRequest)?;

        if Instant::now() >= entry.expires_at {
            *guard = None;
            return Err(SubmitError::Expired);
        }

        if entry.consumed {
            return Err(SubmitError::TokenInvalidOrReused);
        }

        if entry.req_id != decoded.req_id {
            return Err(SubmitError::RequestMismatch);
        }

        verify_ssh_ed25519_signature(
            &entry.ssh_public_key_blob,
            &entry.data_to_sign,
            &decoded.signature_blob,
        )
        .map_err(SubmitError::InvalidSignature)?;

        entry.consumed = true;
        entry.submitted_signature = Some(decoded.signature_blob);
        Ok(entry.req_id.clone())
    }

    /// Polls whether a verified signature has been submitted for `req_id`.
    pub fn take_verified_signature(&self, req_id: &str) -> Option<Vec<u8>> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let entry = guard.as_mut()?;
        if entry.req_id == req_id {
            return entry.submitted_signature.take();
        }
        None
    }
}

fn constant_time_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for i in 0..32 {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

fn read_ssh_field<'a>(input: &mut &'a [u8]) -> Result<&'a [u8], String> {
    if input.len() < 4 {
        return Err("truncated SSH length prefix".into());
    }
    let len = u32::from_be_bytes([input[0], input[1], input[2], input[3]]) as usize;
    *input = &input[4..];
    if input.len() < len {
        return Err("truncated SSH field body".into());
    }
    let (field, rest) = input.split_at(len);
    *input = rest;
    Ok(field)
}

/// Verifies an OpenSSH `ssh-ed25519` signature blob against an OpenSSH public key blob
/// and the exact `data` bytes requested by OpenSSH (PRD Section 4).
pub fn verify_ssh_ed25519_signature(
    ssh_pubkey_blob: &[u8],
    data: &[u8],
    ssh_sig_blob: &[u8],
) -> Result<(), String> {
    let mut pk_cur = ssh_pubkey_blob;
    let pk_alg = read_ssh_field(&mut pk_cur)?;
    if pk_alg != b"ssh-ed25519" {
        return Err("unsupported public key algorithm".into());
    }
    let pk_bytes = read_ssh_field(&mut pk_cur)?;
    if !pk_cur.is_empty() || pk_bytes.len() != 32 {
        return Err("invalid Ed25519 public key length".into());
    }
    let mut pk_arr = [0u8; 32];
    pk_arr.copy_from_slice(pk_bytes);
    let verifying_key =
        VerifyingKey::from_bytes(&pk_arr).map_err(|e| format!("invalid verifying key: {e}"))?;

    let mut sig_cur = ssh_sig_blob;
    let sig_alg = read_ssh_field(&mut sig_cur)?;
    if sig_alg != b"ssh-ed25519" {
        return Err("unsupported signature algorithm".into());
    }
    let sig_bytes = read_ssh_field(&mut sig_cur)?;
    if !sig_cur.is_empty() || sig_bytes.len() != 64 {
        return Err("invalid Ed25519 signature length".into());
    }
    let mut sig_arr = [0u8; 64];
    sig_arr.copy_from_slice(sig_bytes);
    let sig = Signature::from_bytes(&sig_arr);

    verifying_key
        .verify_strict(data, &sig)
        .map_err(|_| "Ed25519 signature does not match key and payload".into())
}

fn compute_paste_checksum(req_id: &str, sig_b64: &str) -> String {
    let material = format!("v1|{req_id}|{sig_b64}");
    hex::encode(Sha256::digest(material.as_bytes()))
}

/// Encodes a single-use paste fallback string (`HMBL1:<base64url>`).
/// Never includes a private key, seed, or local-server token.
pub fn encode_paste_string(req_id: &str, ssh_sig_blob: &[u8]) -> String {
    let sig_b64 = BASE64.encode(ssh_sig_blob);
    let sha256 = compute_paste_checksum(req_id, &sig_b64);
    let env = PasteEnvelope {
        v: 1,
        req_id: req_id.to_string(),
        sig: sig_b64,
        sha256,
    };
    let json_bytes = serde_json::to_vec(&env).unwrap_or_default();
    format!("{PASTE_PREFIX}{}", BASE64URL_NOPAD.encode(&json_bytes))
}

/// Decodes and checksum-verifies an `HMBL1:<base64url>` paste string.
pub fn decode_and_verify_paste_string(raw: &str) -> Result<DecodedPaste, String> {
    let trimmed = raw.trim();
    if trimmed.len() > MAX_PASTE_STRING_BYTES {
        return Err("paste string exceeds maximum length".into());
    }
    let b64 = trimmed
        .strip_prefix(PASTE_PREFIX)
        .ok_or_else(|| "missing HMBL1: prefix".to_string())?;
    let json_bytes = BASE64URL_NOPAD
        .decode(b64.as_bytes())
        .map_err(|_| "invalid base64url encoding".to_string())?;
    let env: PasteEnvelope =
        serde_json::from_slice(&json_bytes).map_err(|_| "invalid JSON envelope".to_string())?;
    if env.v != 1 {
        return Err(format!("unsupported paste version {}", env.v));
    }
    if env.req_id.is_empty() || env.req_id.len() > 64 {
        return Err("invalid req_id".into());
    }
    let expected = compute_paste_checksum(&env.req_id, &env.sig);
    if env.sha256 != expected {
        return Err("paste checksum mismatch".into());
    }
    let signature_blob = BASE64
        .decode(env.sig.as_bytes())
        .map_err(|_| "invalid signature base64".to_string())?;
    Ok(DecodedPaste {
        req_id: env.req_id,
        signature_blob,
    })
}

/// Normalizes an origin string (scheme + host + optional port, no trailing slash).
pub fn normalize_origin(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if let Some(scheme_end) = trimmed.find("://") {
        let rest = &trimmed[scheme_end + 3..];
        if let Some(path_idx) = rest.find('/') {
            return trimmed[..scheme_end + 3 + path_idx].to_string();
        }
    }
    trimmed.to_string()
}

/// Builds the browser authorization URL (`<app_origin>/sign#req=<id>&tok=<token>`).
/// Note: URL fragments (`#...`) are never transmitted to the HTTPS server.
pub fn build_sign_fragment_url(app_origin: &str, req_id: &str, token: &str) -> String {
    build_sign_fragment_url_with_port(app_origin, req_id, token, 9999)
}

/// Builds the browser authorization URL with an optional custom loopback HTTP bridge port.
pub fn build_sign_fragment_url_with_port(
    app_origin: &str,
    req_id: &str,
    token: &str,
    local_port: u16,
) -> String {
    let origin = normalize_origin(app_origin);
    if local_port >= 1024 && local_port != 9999 {
        format!("{origin}/sign#req={req_id}&tok={token}&port={local_port}")
    } else {
        format!("{origin}/sign#req={req_id}&tok={token}")
    }
}

/// Builds a token-scrubbed URL for workspace session files and terminal logs (`HMB-2026-018`).
pub fn build_redacted_sign_url(app_origin: &str, req_id: &str) -> String {
    let origin = normalize_origin(app_origin);
    format!("{origin}/sign#req={req_id}")
}
