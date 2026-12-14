use std::convert::TryFrom;
use thiserror::Error;

pub mod totp;
pub use totp::*;

pub mod config;
pub use config::*;

pub mod hid;
pub use hid::*;

pub const MAGIC: [u8; 4] = *b"HMBL";
pub const PROTOCOL_VERSION: u8 = 1;
pub const MAX_PAYLOAD_LEN: usize = 65536;
pub const HEADER_LEN: usize = 14;

pub const DEV_MODE_BANNER: &str = "DEVELOPMENT MODE — AUTOMATIC SIGNING — EPHEMERAL TEST IDENTITY";
pub const PRODUCT_TAGLINE: &str = "Your laptop can ask. The chip decides.";
pub const SSH_KEY_TYPE: &str = "ssh-ed25519";
pub const AUTH_FAILED_CODE: &str = "AUTHENTICATION_FAILED";

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct UnlockVaultPayload {
    pub password: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Opcode {
    Ping = 0,
    GetVersion = 1,
    GetCapabilities = 2,
    GenerateEphemeralIdentity = 3,
    GetPublicKey = 4,
    Sign = 5,
    BeginSigningRequest = 6,
    GetChallenge = 7,
    SubmitResponse = 8,
    GetSessionStatus = 9,
    CancelRequest = 10,
    BeginAdminSession = 11,
    ValidateAdminSession = 12,
    AdminLogout = 13,
    ListKeys = 14,
    GenerateKey = 15,
    SetActiveKey = 16,
    DeleteKey = 17,
    GetDabaoTelemetry = 18,
    TriggerTamper = 19,
    ResetEnclave = 20,
    GetEventLog = 21,
    SimulateRollback = 22,
    ClaimDeviceCode = 23,
    GetAuthPolicy = 24,
    UpdateAuthPolicy = 25,
    CompleteOnboarding = 26,
    GetActivityStats = 27,
    UnlockVault = 28,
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
            6 => Ok(Opcode::BeginSigningRequest),
            7 => Ok(Opcode::GetChallenge),
            8 => Ok(Opcode::SubmitResponse),
            9 => Ok(Opcode::GetSessionStatus),
            10 => Ok(Opcode::CancelRequest),
            11 => Ok(Opcode::BeginAdminSession),
            12 => Ok(Opcode::ValidateAdminSession),
            13 => Ok(Opcode::AdminLogout),
            14 => Ok(Opcode::ListKeys),
            15 => Ok(Opcode::GenerateKey),
            16 => Ok(Opcode::SetActiveKey),
            17 => Ok(Opcode::DeleteKey),
            18 => Ok(Opcode::GetDabaoTelemetry),
            19 => Ok(Opcode::TriggerTamper),
            20 => Ok(Opcode::ResetEnclave),
            21 => Ok(Opcode::GetEventLog),
            22 => Ok(Opcode::SimulateRollback),
            23 => Ok(Opcode::ClaimDeviceCode),
            24 => Ok(Opcode::GetAuthPolicy),
            25 => Ok(Opcode::UpdateAuthPolicy),
            26 => Ok(Opcode::CompleteOnboarding),
            27 => Ok(Opcode::GetActivityStats),
            28 => Ok(Opcode::UnlockVault),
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_fingerprint: Option<String>,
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
// PRD v0.2 Visual Challenge & Authorization State Machine Types
// ---------------------------------------------------------------------------

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Pending,
    Challenging,
    Authorized,
    Signing,
    Completed,
    Failed,
    Expired,
    Cancelled,
}

impl std::fmt::Display for SessionState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionState::Pending => write!(f, "Pending"),
            SessionState::Challenging => write!(f, "Challenging"),
            SessionState::Authorized => write!(f, "Authorized"),
            SessionState::Signing => write!(f, "Signing"),
            SessionState::Completed => write!(f, "Completed"),
            SessionState::Failed => write!(f, "Failed"),
            SessionState::Expired => write!(f, "Expired"),
            SessionState::Cancelled => write!(f, "Cancelled"),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct BeginSigningRequestPayload {
    pub payload_digest: String,
    pub payload_len: usize,
    pub key_type: String,
    pub timeout_secs: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_fingerprint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
}

impl BeginSigningRequestPayload {
    pub fn new(payload_digest: impl Into<String>, payload_len: usize, timeout_secs: u64) -> Self {
        Self {
            payload_digest: payload_digest.into(),
            payload_len,
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs,
            key_fingerprint: None,
            correlation_id: None,
        }
    }

    pub fn with_fingerprint(mut self, fingerprint: impl Into<String>) -> Self {
        self.key_fingerprint = Some(fingerprint.into());
        self
    }

    pub fn with_correlation_id(mut self, correlation_id: impl Into<String>) -> Self {
        self.correlation_id = Some(correlation_id.into());
        self
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct BeginSigningResponsePayload {
    pub session_id: String,
    pub challenge_id: String,
    pub expires_at: u64,
    pub timeout_secs: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    #[serde(default)]
    pub device_code: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ClaimDeviceCodePayload {
    pub code: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct GetChallengePayload {
    pub session_id: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct ChallengeColorGroups {
    pub red: Vec<String>,
    pub green: Vec<String>,
    pub blue: Vec<String>,
    pub yellow: Vec<String>,
}

fn default_total_rounds() -> u32 {
    1
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ChallengeData {
    pub session_id: String,
    pub challenge_id: String,
    pub round: u32,
    #[serde(default = "default_total_rounds")]
    pub total_rounds: u32,
    pub grid: String,
    pub color_groups: ChallengeColorGroups,
    #[serde(default, skip_serializing_if = "std::collections::HashMap::is_empty")]
    pub color_buckets: std::collections::HashMap<String, Vec<String>>,
    pub colors: std::collections::HashMap<String, String>,
    #[serde(default, skip_serializing_if = "std::collections::HashMap::is_empty")]
    pub legend: std::collections::HashMap<String, String>,
    pub directions: Vec<String>,
    pub timeout_remaining_secs: u64,
    pub payload_digest: String,
    pub key_fingerprint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
}

impl ChallengeData {
    /// Resolves the canonical expected direction (`"U"|"D"|"L"|"R"|"S"`) for `target_char`.
    /// Returns `"S"` (Skip) both when the character is absent from the grid and when
    /// the character's grid color is unmapped in `self.legend` (color mismatch).
    pub fn resolve_expected_direction(&self, target_char: char) -> String {
        let s = target_char.to_string();
        if !self.color_buckets.is_empty() {
            for (color, chars) in &self.color_buckets {
                if chars.contains(&s) {
                    return self
                        .legend
                        .get(color)
                        .cloned()
                        .unwrap_or_else(|| "S".to_string());
                }
            }
            return "S".to_string();
        }
        let color = if self.color_groups.yellow.contains(&s) {
            Some("yellow")
        } else if self.color_groups.green.contains(&s) {
            Some("green")
        } else if self.color_groups.blue.contains(&s) {
            Some("blue")
        } else if self.color_groups.red.contains(&s) {
            Some("red")
        } else {
            None
        };
        match color {
            Some(c) => self
                .legend
                .get(c)
                .cloned()
                .unwrap_or_else(|| "S".to_string()),
            None => "S".to_string(),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SessionPurpose {
    #[default]
    SshSigning,
    AdminAccess,
}

impl std::fmt::Display for SessionPurpose {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionPurpose::SshSigning => write!(f, "SshSigning"),
            SessionPurpose::AdminAccess => write!(f, "AdminAccess"),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SubmitResponsePayload {
    pub session_id: String,
    pub round: u32,
    pub response: String,
    #[serde(default)]
    pub totp: Option<String>,
}

impl SubmitResponsePayload {
    pub fn new(session_id: impl Into<String>, round: u32, response: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            round,
            response: response.into(),
            totp: None,
        }
    }

    pub fn with_totp(mut self, totp: impl Into<String>) -> Self {
        self.totp = Some(totp.into());
        self
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SubmitResponseResult {
    pub session_id: String,
    pub status: SessionState,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_token: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SessionStatusPayload {
    pub session_id: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SessionStatusResponse {
    pub session_id: String,
    pub state: SessionState,
    pub payload_digest: String,
    pub created_at: u64,
    pub expires_at: u64,
    pub message: String,
    #[serde(default)]
    pub purpose: SessionPurpose,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_fingerprint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct CancelRequestPayload {
    pub session_id: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct BeginAdminSessionPayload {
    pub timeout_secs: u64,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct BeginAdminSessionResponse {
    pub session_id: String,
    pub challenge_id: String,
    pub expires_at: u64,
    pub timeout_secs: u64,
    #[serde(default)]
    pub device_code: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ValidateAdminSessionPayload {
    pub token: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ValidateAdminSessionResponse {
    pub valid: bool,
    pub expires_at: u64,
    pub message: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct AdminLogoutPayload {
    pub token: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct AdminLogoutResponse {
    pub success: bool,
    pub message: String,
}

fn default_round_timeout_secs() -> u64 {
    60
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct AuthPolicyInfo {
    pub protocol: String,
    pub legend_rotation: String,
    pub ssh_min_rounds: u32,
    pub admin_min_rounds: u32,
    pub ssh_recent_failures: u32,
    pub admin_recent_failures: u32,
    pub ssh_effective_rounds: u32,
    pub admin_effective_rounds: u32,
    pub ssh_lockout_remaining_secs: u64,
    pub admin_lockout_remaining_secs: u64,
    pub decoy_rounds_enabled: bool,
    pub password_configured: bool,
    #[serde(default)]
    pub onboarded: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub palette_colors: Option<std::collections::HashMap<String, String>>,
    #[serde(default = "default_round_timeout_secs")]
    pub round_timeout_secs: u64,
    #[serde(default)]
    pub cvd_safe: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct UpdateAuthPolicyPayload {
    pub token: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ssh_min_rounds: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_min_rounds: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decoy_rounds_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_password: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub palette_colors: Option<std::collections::HashMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round_timeout_secs: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cvd_safe: Option<bool>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct CompleteOnboardingPayload {
    pub password: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ssh_min_rounds: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decoy_rounds_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_comment: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub palette_colors: Option<std::collections::HashMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legend: Option<std::collections::HashMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round_timeout_secs: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cvd_safe: Option<bool>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct CompleteOnboardingResponse {
    pub onboarded: bool,
    pub public_key: PublicKeyInfo,
    pub policy: AuthPolicyInfo,
    pub message: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ActivityDayEntry {
    pub date: String,
    pub success_count: u32,
    pub failed_count: u32,
    pub max_difficulty_rounds: u32,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct DifficultyPoint {
    pub timestamp: u64,
    pub ssh_effective_rounds: u32,
    pub outcome: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ActivityStatsResponse {
    pub days: Vec<ActivityDayEntry>,
    pub difficulty_history: Vec<DifficultyPoint>,
    pub total_success_year: u64,
    pub total_failed_year: u64,
    pub current_ssh_rounds: u32,
    pub current_owc: u64,
    pub tampered: bool,
}

/// Returns true if `key` is a built-in 1P* color or a valid `custom_<id>` user color key.
pub fn is_valid_palette_key(key: &str) -> bool {
    if ALL_1P_STAR_COLORS.iter().any(|(c, _)| *c == key)
        || matches!(key, "black" | "white" | "navy")
    {
        return true;
    }
    if let Some(rest) = key.strip_prefix("custom_") {
        return !rest.is_empty()
            && rest.len() <= 24
            && rest
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    }
    false
}

/// Validates and merges custom hex colors onto the 16-hue 1P* palette.
pub fn merge_palette_colors(
    base: &std::collections::HashMap<String, String>,
    updates: &std::collections::HashMap<String, String>,
) -> Result<std::collections::HashMap<String, String>, String> {
    let mut merged = base.clone();
    for (slot, hex) in updates {
        let key = slot.trim().to_ascii_lowercase();
        if !is_valid_palette_key(&key) {
            return Err(format!("Unsupported 1P* palette color '{slot}'"));
        }
        let trimmed = hex.trim();
        let valid_hex = trimmed.len() == 7
            && trimmed.starts_with('#')
            && trimmed[1..].chars().all(|c| c.is_ascii_hexdigit());
        if !valid_hex {
            return Err(format!(
                "Invalid hex color '{trimmed}' for color '{slot}' (expected #RRGGBB)"
            ));
        }
        merged.insert(key, trimmed.to_ascii_uppercase());
    }
    Ok(merged)
}

/// Validates a user-chosen one-time 1P* color-to-direction legend (4 distinct hues mapped bijectively to U/D/L/R).
/// Stored exclusively inside the enclave and never transmitted back out after onboarding.
pub fn validate_user_legend(
    legend: &std::collections::HashMap<String, String>,
) -> Result<std::collections::HashMap<String, String>, String> {
    let mut normalized = std::collections::HashMap::with_capacity(5);
    let mut seen_dirs = std::collections::HashSet::with_capacity(4);
    for (raw_color, raw_dir) in legend {
        let color = raw_color.trim().to_ascii_lowercase();
        let dir = raw_dir.trim().to_ascii_uppercase();
        if color == "skip" {
            if dir != "S" {
                return Err("Legend 'skip' entry must map to 'S'".to_string());
            }
            continue;
        }
        if !is_valid_palette_key(&color) {
            return Err(format!("Unsupported 1P* legend color '{raw_color}'"));
        }
        if !matches!(dir.as_str(), "U" | "D" | "L" | "R") {
            return Err(format!(
                "Legend color '{raw_color}' must map to U, D, L, or R (got '{raw_dir}')"
            ));
        }
        if !seen_dirs.insert(dir.clone()) {
            return Err(format!(
                "Duplicate direction '{dir}' in 1P* legend (each of U/D/L/R must be assigned once)"
            ));
        }
        normalized.insert(color, dir);
    }
    if normalized.len() != 4 || seen_dirs.len() != 4 {
        return Err(
            "1P* legend must map exactly 4 distinct colors bijectively to U, D, L, and R"
                .to_string(),
        );
    }
    normalized.insert("skip".to_string(), "S".to_string());
    Ok(normalized)
}

// ---------------------------------------------------------------------------
// SSH Key Manager Types (Multi-Key On-Chip Keystore)
// ---------------------------------------------------------------------------

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct KeyEntry {
    pub algorithm: String,
    pub fingerprint: String,
    pub comment: String,
    pub authorized_keys_line: String,
    pub public_key_raw: Vec<u8>,
    pub ssh_wire_blob: Vec<u8>,
    pub is_active: bool,
    pub is_hardcoded: bool,
    pub created_at: u64,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct ListKeysPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ListKeysResponse {
    pub keys: Vec<KeyEntry>,
    pub active_fingerprint: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct GenerateKeyPayload {
    pub comment: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct GenerateKeyResponse {
    pub key: KeyEntry,
    pub message: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SetActiveKeyPayload {
    pub fingerprint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SetActiveKeyResponse {
    pub success: bool,
    pub active_fingerprint: String,
    pub message: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct DeleteKeyPayload {
    pub fingerprint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct DeleteKeyResponse {
    pub success: bool,
    pub message: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct DabaoSiliconTelemetry {
    pub hardware_enclave_active: bool,
    pub silicon_target: String,
    pub trng_health_status: String,
    pub trng_reseed_count: u64,
    pub trng_bytes_drawn: u64,
    pub dpa_chaff_passes: u64,
    pub owc_monotonic_counter: u64,
    pub tamper_mesh_status: String,
    pub tamper_event_count: u64,
    pub active_rram_slots: usize,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct TriggerTamperPayload {
    pub reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct TriggerTamperResponse {
    pub tampered: bool,
    pub message: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ResetEnclavePayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ResetEnclaveResponse {
    pub success: bool,
    pub message: String,
    pub active_key_fingerprint: String,
    #[serde(default)]
    pub owc_counter: u64,
    #[serde(default)]
    pub tampered: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SimulateRollbackPayload {
    pub target_counter: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SimulateRollbackResponse {
    pub rejected: bool,
    pub current_counter: u64,
    pub attempted_counter: u64,
    pub message: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct EventRecord {
    pub id: u64,
    pub timestamp: u64,
    pub correlation_id: String,
    /// Provenance label per PRD 10.2: "application_event" | "simulated_hardware_event" | "derived_visualization"
    pub provenance: String,
    /// Category: "agent" | "session" | "signing" | "trng" | "rram" | "owc" | "tamper" | "admin"
    pub category: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct GetEventLogPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct GetEventLogResponse {
    pub events: Vec<EventRecord>,
    pub total_count: usize,
}

fn default_auth_mode() -> String {
    "visual-plus-totp".to_string()
}

fn default_totp_provider() -> String {
    "plaintext-development".to_string()
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct HumbledAuthConfig {
    #[serde(default = "default_auth_mode")]
    pub mode: String,
    #[serde(default = "default_totp_provider")]
    pub totp_provider: String,
    #[serde(default)]
    pub totp_seed: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct HumbledConfigFile {
    pub authentication: HumbledAuthConfig,
}

impl HumbledConfigFile {
    pub fn parse(content: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(content)
    }

    pub fn to_toml_string(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

    pub fn redacted_summary(&self) -> String {
        let seed_masked = if let Some(s) = &self.authentication.totp_seed {
            if s.len() > 6 {
                format!("{}... ({} chars)", &s[..4], s.len())
            } else {
                "[SET: REDACTED]".to_string()
            }
        } else {
            "[NOT CONFIGURED]".to_string()
        };
        format!(
            "mode: {}, provider: {}, seed: {}",
            self.authentication.mode, self.authentication.totp_provider, seed_masked
        )
    }
}

pub const DEFAULT_SECRET_CHAR: char = '1';

/// 64-character standard alphanumeric domain (ASCII letters + digits + #$)
pub const DOMAIN_ALPHANUMERIC: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789#$";

/// 64 distinct emoji visual glyphs (adapted from ideo-mind/auth.money 1P domain)
pub const DOMAIN_EMOJI: &str =
    "🚀💎🔥⭐🎯🎨🎉🤖👀✨❤👍🙏😍😎🏆👑⚡🌟🌈🐱🐶🦊🐼🦁🐯🐸🍎🍕☕🎲🎸🎮🕹🔑🔒💡📡🛸🚁🚗🚴⛵⚓⏰⏳📦🎁🔔📣💬💭⚙🔧🛡🗡🔮🧿🪐☀🌙🌊🌲🌸";

/// 64 distinct technical, mathematical, and cryptographic symbols
pub const DOMAIN_SYMBOLS: &str =
    "!@#$%^&*()_+-=[]{}|;:,.<>?~/\\§±×÷≠≤≥∞∑∏√∫≈≡°µπ€£¥¢₹₿•¶†‡¬↵αβγδεζ";

/// 64 distinct high-frequency CJK characters (Hanzi / Kanji / Han)
pub const DOMAIN_CJK: &str =
    "日月星辰天地玄黄山水木火金石田土风雨雷电海川江河龙虎鸟兽鱼虫花草树竹春夏秋冬东西南北内外上下高低长短大小多女人父母兄弟福寿安康喜";

/// 64 distinct Cyrillic alphabet letters (uppercase + lowercase)
pub const DOMAIN_CYRILLIC: &str =
    "АБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдежзийклмнопрстуфхцчшщъыьэюя";

/// 64 distinct European accented / Latin Extended letters (French, German, Spanish, Portuguese, Nordic)
pub const DOMAIN_LATIN_EXTENDED: &str =
    "ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖØÙÚÛÜÝÞßàáâãäåæçèéêëìíîïðñòóôõöøùúûüýþÿŒœ";

/// 64 distinct Greek alphabet letters and symbols
pub const DOMAIN_GREEK: &str = "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩαβγδεζηθικλμνξοπρστυφχψωΆΈΉΊΌΎΏάέήίόύώΪΫ";

/// 64 distinct Japanese Kana characters (Hiragana and Katakana)
pub const DOMAIN_JAPANESE_KANA: &str =
    "あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをんアイウエオカキクケコサシスセソタチツ";

/// 64 distinct Arabic alphabet letters and symbols
pub const DOMAIN_ARABIC: &str = "ابتثجحخدذرزسشصضطظعغفقكلمنهويءآأؤإئىة٠١٢٣٤٥٦٧٨٩ـ،؛؟٪٫٭۩۞۝؎؏ؐؑؒؓؔگچپژ";

/// 64 distinct Hebrew alphabet letters and diacritics
pub const DOMAIN_HEBREW: &str = "אבגדהוזחטיכךלמםנןסעפףצץקרשתװױײ׳״ֱֲֳִֵֶַָֹֻּֽ֑֖֛֢֣֤֦֧֪֚֭֮֒֓֔֕֗֘֙֜֝֞֟֠֡֨֩֫֬֯";

/// 64 distinct Devanagari script characters (Hindi / Sanskrit / Marathi)
pub const DOMAIN_DEVANAGARI: &str =
    "अआइईउऊऋएऐओऔकखगघङचछजझञटठडढणतथदधनपफबभमयरलवशषसह०१२३४५६७८९ॐऽ।॥ािीुूृेैोौ्ंः";

/// Extensible domain preset for 1P/Multi-P visual challenge grids.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum DomainPreset {
    #[default]
    Alphanumeric,
    Emoji,
    Symbols,
    Cjk,
    Cyrillic,
    LatinExtended,
    Greek,
    JapaneseKana,
    Arabic,
    Hebrew,
    Devanagari,
}

impl DomainPreset {
    pub fn characters(&self) -> Vec<char> {
        match self {
            DomainPreset::Alphanumeric => DOMAIN_ALPHANUMERIC.chars().collect(),
            DomainPreset::Emoji => DOMAIN_EMOJI.chars().collect(),
            DomainPreset::Symbols => DOMAIN_SYMBOLS.chars().collect(),
            DomainPreset::Cjk => DOMAIN_CJK.chars().collect(),
            DomainPreset::Cyrillic => DOMAIN_CYRILLIC.chars().collect(),
            DomainPreset::LatinExtended => DOMAIN_LATIN_EXTENDED.chars().collect(),
            DomainPreset::Greek => DOMAIN_GREEK.chars().collect(),
            DomainPreset::JapaneseKana => DOMAIN_JAPANESE_KANA.chars().collect(),
            DomainPreset::Arabic => DOMAIN_ARABIC.chars().collect(),
            DomainPreset::Hebrew => DOMAIN_HEBREW.chars().collect(),
            DomainPreset::Devanagari => DOMAIN_DEVANAGARI.chars().collect(),
        }
    }
}

/// Returns true if a character belongs to Unicode Emoji / Pictograph blocks.
pub fn is_emoji(c: char) -> bool {
    let cp = c as u32;
    (0x1F300..=0x1F5FF).contains(&cp)
        || (0x1F600..=0x1F64F).contains(&cp)
        || (0x1F680..=0x1F6FF).contains(&cp)
        || (0x1F700..=0x1F77F).contains(&cp)
        || (0x1F780..=0x1F7FF).contains(&cp)
        || (0x1F800..=0x1F8FF).contains(&cp)
        || (0x1F900..=0x1F9FF).contains(&cp)
        || (0x1FA00..=0x1FA6F).contains(&cp)
        || (0x1FA70..=0x1FAFF).contains(&cp)
        || (0x2600..=0x26FF).contains(&cp)
        || (0x2700..=0x27BF).contains(&cp)
}

/// Dynamically resolves or generates a 64-character uniform visual script domain for ANY valid Unicode / UTF-8 character.
pub fn resolve_domain_for_char(target_char: char) -> Vec<char> {
    if DOMAIN_ALPHANUMERIC.contains(target_char) {
        return DomainPreset::Alphanumeric.characters();
    }
    if DOMAIN_EMOJI.contains(target_char) || is_emoji(target_char) {
        let mut chars = DomainPreset::Emoji.characters();
        if !chars.contains(&target_char) {
            chars[0] = target_char;
        }
        return chars;
    }
    if DOMAIN_SYMBOLS.contains(target_char) {
        return DomainPreset::Symbols.characters();
    }
    if DOMAIN_CJK.contains(target_char)
        || (0x4E00..=0x9FFF).contains(&(target_char as u32))
        || (0x3400..=0x4DBF).contains(&(target_char as u32))
    {
        let mut chars = DomainPreset::Cjk.characters();
        if !chars.contains(&target_char) {
            chars[0] = target_char;
        }
        return chars;
    }
    if DOMAIN_CYRILLIC.contains(target_char) || (0x0400..=0x04FF).contains(&(target_char as u32)) {
        let mut chars = DomainPreset::Cyrillic.characters();
        if !chars.contains(&target_char) {
            chars[0] = target_char;
        }
        return chars;
    }
    if DOMAIN_LATIN_EXTENDED.contains(target_char)
        || (0x00C0..=0x024F).contains(&(target_char as u32))
    {
        let mut chars = DomainPreset::LatinExtended.characters();
        if !chars.contains(&target_char) {
            chars[0] = target_char;
        }
        return chars;
    }
    if DOMAIN_GREEK.contains(target_char) || (0x0370..=0x03FF).contains(&(target_char as u32)) {
        let mut chars = DomainPreset::Greek.characters();
        if !chars.contains(&target_char) {
            chars[0] = target_char;
        }
        return chars;
    }
    if DOMAIN_JAPANESE_KANA.contains(target_char)
        || (0x3040..=0x30FF).contains(&(target_char as u32))
    {
        let mut chars = DomainPreset::JapaneseKana.characters();
        if !chars.contains(&target_char) {
            chars[0] = target_char;
        }
        return chars;
    }
    if DOMAIN_ARABIC.contains(target_char) || (0x0600..=0x06FF).contains(&(target_char as u32)) {
        let mut chars = DomainPreset::Arabic.characters();
        if !chars.contains(&target_char) {
            chars[0] = target_char;
        }
        return chars;
    }
    if DOMAIN_HEBREW.contains(target_char) || (0x0590..=0x05FF).contains(&(target_char as u32)) {
        let mut chars = DomainPreset::Hebrew.characters();
        if !chars.contains(&target_char) {
            chars[0] = target_char;
        }
        return chars;
    }
    if DOMAIN_DEVANAGARI.contains(target_char) || (0x0900..=0x097F).contains(&(target_char as u32))
    {
        let mut chars = DomainPreset::Devanagari.characters();
        if !chars.contains(&target_char) {
            chars[0] = target_char;
        }
        return chars;
    }

    // Dynamic Unicode script block generator for ANY other UTF-8 codepoint (e.g. Hangul, Thai, Runes)
    generate_dynamic_unicode_domain(target_char)
}

/// Fallback generator creating 64 coherent characters in the target codepoint's Unicode neighborhood.
fn generate_dynamic_unicode_domain(target_char: char) -> Vec<char> {
    let mut chars = Vec::with_capacity(64);
    chars.push(target_char);

    let cp = target_char as u32;
    let base = cp & !0x3F;

    for offset in -64i32..128i32 {
        let candidate = (base as i32 + offset) as u32;
        if (0x20..=0x10FFFF).contains(&candidate) && !(0xD800..=0xDFFF).contains(&candidate) {
            if let Some(ch) = char::from_u32(candidate) {
                if !ch.is_control() && !chars.contains(&ch) {
                    chars.push(ch);
                    if chars.len() == 64 {
                        break;
                    }
                }
            }
        }
    }

    // Pad if needed from alphanumeric so exactly 64 unique chars are always returned
    for p in DOMAIN_ALPHANUMERIC.chars() {
        if chars.len() >= 64 {
            break;
        }
        if !chars.contains(&p) {
            chars.push(p);
        }
    }

    chars.truncate(64);
    chars
}

/// Full 16-color visual palette used by hardened 1P* challenges (4 active legend colors + 12 unmapped distractor hues).
pub const ALL_1P_STAR_COLORS: [(&str, &str); 16] = [
    ("yellow", "#F59E0B"),
    ("green", "#10B981"),
    ("blue", "#3B82F6"),
    ("red", "#EF4444"),
    ("purple", "#A855F7"),
    ("orange", "#F97316"),
    ("cyan", "#06B6D4"),
    ("pink", "#EC4899"),
    ("lime", "#84CC16"),
    ("indigo", "#818CF8"),
    ("teal", "#14B8A6"),
    ("coral", "#FB7185"),
    ("slate", "#475569"),
    ("sky", "#0284C7"),
    ("magenta", "#C026D3"),
    ("brown", "#92400E"),
];

pub fn default_color_hex_map() -> std::collections::HashMap<String, String> {
    ALL_1P_STAR_COLORS
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
}

/// Returns true if two named 1P* palette colors are perceptually confusable under common
/// color-vision deficiencies (protanopia, deuteranopia, tritanopia).
pub fn is_cvd_confusable(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let pair = if a < b { (a, b) } else { (b, a) };
    matches!(
        pair,
        ("brown", "red")
            | ("brown", "green")
            | ("brown", "orange")
            | ("coral", "orange")
            | ("coral", "pink")
            | ("coral", "red")
            | ("green", "orange")
            | ("green", "red")
            | ("green", "teal")
            | ("indigo", "navy")
            | ("indigo", "purple")
            | ("blue", "indigo")
            | ("blue", "navy")
            | ("blue", "purple")
            | ("lime", "yellow")
            | ("lime", "green")
            | ("magenta", "pink")
            | ("magenta", "purple")
            | ("orange", "red")
            | ("orange", "yellow")
            | ("sky", "teal")
            | ("black", "slate")
            | ("navy", "slate")
    )
}

pub fn default_direction_legend() -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    map.insert("yellow".to_string(), "U".to_string());
    map.insert("green".to_string(), "D".to_string());
    map.insert("blue".to_string(), "R".to_string());
    map.insert("red".to_string(), "L".to_string());
    map.insert("skip".to_string(), "S".to_string());
    map
}

/// 1P* legacy 4-color legend rotation (bijection over RGBY -> U/D/L/R).
pub fn generate_rotated_legend<R: rand::Rng>(
    rng: &mut R,
) -> std::collections::HashMap<String, String> {
    use rand::seq::SliceRandom;
    let colors = ["yellow", "green", "blue", "red"];
    let mut directions = ["U", "D", "L", "R"];
    directions.shuffle(rng);

    let mut legend = std::collections::HashMap::with_capacity(5);
    for (color, dir) in colors.iter().zip(directions.iter()) {
        legend.insert((*color).to_string(), (*dir).to_string());
    }
    legend.insert("skip".to_string(), "S".to_string());
    legend
}

/// 1P* multi-hue legend rotation: selects 4 distinct active colors out of 12 visual colors using
/// hardware TRNG and maps them bijectively onto `U/D/L/R` (`P(12,4) = 11,880` round legends).
/// Characters falling into any of the remaining 8 unmapped colors (or omitted) require `Skip ("S")`.
pub fn generate_1p_star_legend<R: rand::Rng>(
    rng: &mut R,
) -> std::collections::HashMap<String, String> {
    use rand::seq::SliceRandom;
    let mut colors: Vec<&str> = ALL_1P_STAR_COLORS.iter().map(|(c, _)| *c).collect();
    let mut directions = ["U", "D", "L", "R"];
    colors.shuffle(rng);
    directions.shuffle(rng);

    let mut legend = std::collections::HashMap::with_capacity(5);
    for (color, dir) in colors.into_iter().take(4).zip(directions) {
        legend.insert(color.to_string(), dir.to_string());
    }
    legend.insert("skip".to_string(), "S".to_string());
    legend
}

/// 1P* per-purpose difficulty profile governing minimum rounds, failure escalation, and lockout thresholds.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DifficultyProfile {
    pub min_rounds: u32,
    pub round_multiplier: u32,
    pub throttle_base_secs: u64,
    pub lockout_threshold: u32,
    pub lockout_duration_secs: u64,
    pub max_rounds: u32,
}

impl DifficultyProfile {
    pub const SSH_SIGNING: Self = Self {
        min_rounds: 2,
        round_multiplier: 1,
        throttle_base_secs: 2,
        lockout_threshold: 10,
        lockout_duration_secs: 900,
        max_rounds: 30,
    };

    pub const ADMIN_CONFIG: Self = Self {
        min_rounds: 6,
        round_multiplier: 2,
        throttle_base_secs: 4,
        lockout_threshold: 5,
        lockout_duration_secs: 1800,
        max_rounds: 30,
    };

    pub const KEY_MANAGEMENT: Self = Self {
        min_rounds: 8,
        round_multiplier: 3,
        throttle_base_secs: 4,
        lockout_threshold: 3,
        lockout_duration_secs: 3600,
        max_rounds: 30,
    };

    /// Computes effective round count strictly from policy `min_rounds` and recent failures
    /// within the sliding window (never scales with `password_len` so length is never leaked).
    pub fn compute_rounds(&self, _password_len: usize, recent_failures: u32) -> u32 {
        self.min_rounds
            .saturating_add(recent_failures)
            .clamp(1, self.max_rounds.clamp(1, 30))
    }
}

/// A single scheduled round in a 1P* authentication session.
/// Cyclic indexing ensures round `r` always targets `password[(r - 1) % password.len()]`.
/// When `is_decoy` is true, the target character is omitted from the grid and Skip (`"S"`) is expected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundSpec {
    pub target_char: char,
    pub is_decoy: bool,
}

/// Generates a 1P* round schedule with cyclic password indexing and optional decoy Skip rounds.
pub fn generate_round_schedule<R: rand::Rng>(
    password: &[char],
    total_rounds: u32,
    max_decoys: u32,
    rng: &mut R,
) -> Vec<RoundSpec> {
    assert!(!password.is_empty(), "Password cannot be empty");
    let count = total_rounds.max(1) as usize;
    let mut specs: Vec<RoundSpec> = (1..=count)
        .map(|r| RoundSpec {
            target_char: get_cyclic_target_char(password, r as u32),
            is_decoy: false,
        })
        .collect();

    if max_decoys > 0 && count >= 3 {
        use rand::seq::SliceRandom;
        let decoy_cap = (max_decoys as usize).min(count / 3);
        let mut indices: Vec<usize> = (0..count).collect();
        indices.shuffle(rng);
        for idx in indices.into_iter().take(decoy_cap) {
            specs[idx].is_decoy = true;
        }
    }

    specs
}

/// Returns the target character for round `round` (1-indexed) given a multi-character password,
/// using cyclic / modular indexing so password length is never leaked or deducible from round count.
pub fn get_cyclic_target_char(password: &[char], round: u32) -> char {
    assert!(!password.is_empty(), "Password cannot be empty");
    let idx = (round.saturating_sub(1) as usize) % password.len();
    password[idx]
}

/// Helper: builds a ChallengeData struct and expected direction from a 64-character pool.
#[allow(clippy::too_many_arguments)]
fn generate_multip_challenge_from_pool<R: rand::Rng>(
    session_id: &str,
    challenge_id: &str,
    payload_digest: &str,
    key_fingerprint: &str,
    timeout_remaining_secs: u64,
    target_char: char,
    is_decoy: bool,
    round: u32,
    total_rounds: u32,
    use_multi_hue: bool,
    grid_chars: Vec<char>,
    legend: &std::collections::HashMap<String, String>,
    rng: &mut R,
) -> (ChallengeData, String) {
    generate_multip_challenge_from_pool_with_cvd(
        session_id,
        challenge_id,
        payload_digest,
        key_fingerprint,
        timeout_remaining_secs,
        target_char,
        is_decoy,
        round,
        total_rounds,
        use_multi_hue,
        grid_chars,
        legend,
        false,
        rng,
    )
}

#[allow(clippy::too_many_arguments)]
fn generate_multip_challenge_from_pool_with_cvd<R: rand::Rng>(
    session_id: &str,
    challenge_id: &str,
    payload_digest: &str,
    key_fingerprint: &str,
    timeout_remaining_secs: u64,
    target_char: char,
    is_decoy: bool,
    round: u32,
    total_rounds: u32,
    use_multi_hue: bool,
    mut grid_chars: Vec<char>,
    legend: &std::collections::HashMap<String, String>,
    cvd_safe: bool,
    rng: &mut R,
) -> (ChallengeData, String) {
    assert_eq!(
        grid_chars.len(),
        64,
        "Challenge grid requires exactly 64 unique characters"
    );

    use rand::seq::SliceRandom;
    grid_chars.shuffle(rng);

    if is_decoy {
        // Ensure target_char is strictly absent from the grid so Skip ("S") is the unique valid answer
        if let Some(pos) = grid_chars.iter().position(|&c| c == target_char) {
            let replacement = DOMAIN_ALPHANUMERIC
                .chars()
                .chain(DOMAIN_SYMBOLS.chars())
                .chain(DOMAIN_GREEK.chars())
                .find(|&c| c != target_char && !grid_chars.contains(&c))
                .unwrap_or('?');
            grid_chars[pos] = replacement;
        }
    } else if !grid_chars.contains(&target_char) {
        let idx = rng.gen_range(0..grid_chars.len());
        grid_chars[idx] = target_char;
    }

    let mut color_groups = ChallengeColorGroups::default();
    let mut color_buckets: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();
    let mut secret_color = "skip".to_string();

    let mut color_slots: Vec<&str> = Vec::with_capacity(64);
    if !use_multi_hue {
        for i in 0..64 {
            color_slots.push(match i % 4 {
                0 => "red",
                1 => "green",
                2 => "blue",
                _ => "yellow",
            });
        }
    } else {
        // Multi-hue 1P* (16 visual hues + any user-defined custom_* colors across 64 characters):
        // Distribute tiles uniformly across all colors so bucket counts never leak active hues.
        let mut all_names: Vec<&str> = ALL_1P_STAR_COLORS.iter().map(|(c, _)| *c).collect();
        for k in legend.keys() {
            if k != "skip" && !all_names.contains(&k.as_str()) {
                all_names.push(k.as_str());
            }
        }
        all_names.shuffle(rng);
        let n_colors = all_names.len().max(1);
        let base_count = grid_chars.len() / n_colors;
        let extra = grid_chars.len() % n_colors;
        for (idx, color_name) in all_names.into_iter().enumerate() {
            let count = base_count + if idx < extra { 1 } else { 0 };
            for _ in 0..count {
                color_slots.push(color_name);
            }
        }
        color_slots.shuffle(rng);

        // When CVD-safe mode is enabled, never shrink the palette (all 16+ colors remain
        // uniformly distributed to prevent attacker clues). Instead, ensure `target_char`
        // never lands on a Skip color that is CVD-confusable with any active legend color.
        if cvd_safe && !is_decoy {
            if let Some(t_idx) = grid_chars.iter().position(|&c| c == target_char) {
                let assigned = color_slots[t_idx];
                let is_active = legend.contains_key(assigned) && assigned != "skip";
                let confusable_with_active = !is_active
                    && legend
                        .keys()
                        .filter(|k| k.as_str() != "skip")
                        .any(|active| is_cvd_confusable(assigned, active));
                if confusable_with_active {
                    let safe_indices: Vec<usize> = color_slots
                        .iter()
                        .enumerate()
                        .filter(|&(j, &c)| {
                            j != t_idx
                                && ((legend.contains_key(c) && c != "skip")
                                    || !legend
                                        .keys()
                                        .filter(|k| k.as_str() != "skip")
                                        .any(|active| is_cvd_confusable(c, active)))
                        })
                        .map(|(j, _)| j)
                        .collect();
                    if !safe_indices.is_empty() {
                        let swap_j = safe_indices[rng.gen_range(0..safe_indices.len())];
                        color_slots.swap(t_idx, swap_j);
                    }
                }
            }
        }
    }

    for (&ch, &color) in grid_chars.iter().zip(color_slots.iter()) {
        color_buckets
            .entry(color.to_string())
            .or_default()
            .push(ch.to_string());
        match color {
            "red" => color_groups.red.push(ch.to_string()),
            "green" => color_groups.green.push(ch.to_string()),
            "blue" => color_groups.blue.push(ch.to_string()),
            "yellow" => color_groups.yellow.push(ch.to_string()),
            _ => {}
        }
        if !is_decoy && ch == target_char {
            secret_color = color.to_string();
        }
    }

    let expected = if is_decoy {
        "S".to_string()
    } else {
        legend
            .get(&secret_color)
            .cloned()
            .unwrap_or_else(|| "S".to_string())
    };
    let grid_str: String = grid_chars.into_iter().collect();

    let data = ChallengeData {
        session_id: session_id.to_string(),
        challenge_id: challenge_id.to_string(),
        round,
        total_rounds,
        grid: grid_str,
        color_groups,
        color_buckets,
        colors: default_color_hex_map(),
        legend: legend.clone(),
        directions: vec![
            "U".to_string(),
            "D".to_string(),
            "L".to_string(),
            "R".to_string(),
            "S".to_string(),
        ],
        timeout_remaining_secs,
        payload_digest: payload_digest.to_string(),
        key_fingerprint: key_fingerprint.to_string(),
        correlation_id: None,
    };

    (data, expected)
}

/// Generates a visual Multi-P challenge for a given round and total rounds using an explicit domain preset.
#[allow(clippy::too_many_arguments)]
pub fn generate_multip_challenge_with_preset<R: rand::Rng>(
    session_id: &str,
    challenge_id: &str,
    payload_digest: &str,
    key_fingerprint: &str,
    timeout_remaining_secs: u64,
    target_char: char,
    round: u32,
    total_rounds: u32,
    preset: DomainPreset,
    legend: &std::collections::HashMap<String, String>,
    rng: &mut R,
) -> (ChallengeData, String) {
    let mut grid_chars = preset.characters();
    if !grid_chars.contains(&target_char) {
        let idx = rng.gen_range(0..grid_chars.len());
        grid_chars[idx] = target_char;
    }
    generate_multip_challenge_from_pool(
        session_id,
        challenge_id,
        payload_digest,
        key_fingerprint,
        timeout_remaining_secs,
        target_char,
        false,
        round,
        total_rounds,
        true,
        grid_chars,
        legend,
        rng,
    )
}

/// Generates a visual Multi-P / 1P* challenge with optional decoy round (target omitted -> Skip expected).
#[allow(clippy::too_many_arguments)]
pub fn generate_multip_challenge_with_decoy<R: rand::Rng>(
    session_id: &str,
    challenge_id: &str,
    payload_digest: &str,
    key_fingerprint: &str,
    timeout_remaining_secs: u64,
    target_char: char,
    is_decoy: bool,
    round: u32,
    total_rounds: u32,
    legend: &std::collections::HashMap<String, String>,
    rng: &mut R,
) -> (ChallengeData, String) {
    generate_multip_challenge_with_decoy_and_cvd(
        session_id,
        challenge_id,
        payload_digest,
        key_fingerprint,
        timeout_remaining_secs,
        target_char,
        is_decoy,
        round,
        total_rounds,
        legend,
        false,
        rng,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn generate_multip_challenge_with_decoy_and_cvd<R: rand::Rng>(
    session_id: &str,
    challenge_id: &str,
    payload_digest: &str,
    key_fingerprint: &str,
    timeout_remaining_secs: u64,
    target_char: char,
    is_decoy: bool,
    round: u32,
    total_rounds: u32,
    legend: &std::collections::HashMap<String, String>,
    cvd_safe: bool,
    rng: &mut R,
) -> (ChallengeData, String) {
    let grid_chars = resolve_domain_for_char(target_char);
    generate_multip_challenge_from_pool_with_cvd(
        session_id,
        challenge_id,
        payload_digest,
        key_fingerprint,
        timeout_remaining_secs,
        target_char,
        is_decoy,
        round,
        total_rounds,
        true,
        grid_chars,
        legend,
        cvd_safe,
        rng,
    )
}

/// Generates a visual Multi-P challenge, automatically selecting the matching domain preset
/// for any arbitrary UTF-8 character.
#[allow(clippy::too_many_arguments)]
pub fn generate_multip_challenge<R: rand::Rng>(
    session_id: &str,
    challenge_id: &str,
    payload_digest: &str,
    key_fingerprint: &str,
    timeout_remaining_secs: u64,
    target_char: char,
    round: u32,
    total_rounds: u32,
    legend: &std::collections::HashMap<String, String>,
    rng: &mut R,
) -> (ChallengeData, String) {
    generate_multip_challenge_with_decoy(
        session_id,
        challenge_id,
        payload_digest,
        key_fingerprint,
        timeout_remaining_secs,
        target_char,
        false,
        round,
        total_rounds,
        legend,
        rng,
    )
}

/// Generates a visual 1P challenge using an explicit domain preset (round 1 of 1).
#[allow(clippy::too_many_arguments)]
pub fn generate_1p_challenge_with_preset<R: rand::Rng>(
    session_id: &str,
    challenge_id: &str,
    payload_digest: &str,
    key_fingerprint: &str,
    timeout_remaining_secs: u64,
    secret_char: char,
    preset: DomainPreset,
    legend: &std::collections::HashMap<String, String>,
    rng: &mut R,
) -> (ChallengeData, String) {
    let mut grid_chars = preset.characters();
    if !grid_chars.contains(&secret_char) {
        let idx = rng.gen_range(0..grid_chars.len());
        grid_chars[idx] = secret_char;
    }
    generate_multip_challenge_from_pool(
        session_id,
        challenge_id,
        payload_digest,
        key_fingerprint,
        timeout_remaining_secs,
        secret_char,
        false,
        1,
        1,
        false,
        grid_chars,
        legend,
        rng,
    )
}

/// Generates a visual 1P challenge, automatically selecting the matching domain preset (round 1 of 1).
#[allow(clippy::too_many_arguments)]
pub fn generate_1p_challenge<R: rand::Rng>(
    session_id: &str,
    challenge_id: &str,
    payload_digest: &str,
    key_fingerprint: &str,
    timeout_remaining_secs: u64,
    secret_char: char,
    legend: &std::collections::HashMap<String, String>,
    rng: &mut R,
) -> (ChallengeData, String) {
    let grid_chars = resolve_domain_for_char(secret_char);
    generate_multip_challenge_from_pool(
        session_id,
        challenge_id,
        payload_digest,
        key_fingerprint,
        timeout_remaining_secs,
        secret_char,
        false,
        1,
        1,
        false,
        grid_chars,
        legend,
        rng,
    )
}

pub fn verify_1p_response(expected: &str, user_input: &str) -> bool {
    let clean_input = user_input.trim().to_uppercase();
    clean_input == expected.to_uppercase()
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

pub const DABAO_STATIC_SEED: [u8; 32] = *b"humbled-dabao-chip-static-seed26";

/// Parses an unencrypted OpenSSH Ed25519 private key ("-----BEGIN OPENSSH PRIVATE KEY-----")
/// and extracts the 32-byte private seed and optional comment.
pub fn parse_openssh_ed25519_private_key(pem: &str) -> Result<([u8; 32], String), ProtocolError> {
    let mut b64_lines = String::new();
    let mut in_block = false;
    for line in pem.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("-----BEGIN OPENSSH PRIVATE KEY-----") {
            in_block = true;
            continue;
        }
        if trimmed.starts_with("-----END OPENSSH PRIVATE KEY-----") {
            break;
        }
        if in_block {
            b64_lines.push_str(trimmed);
        }
    }

    if !in_block {
        return Err(ProtocolError::Serialization(
            "Not an OpenSSH private key PEM block".into(),
        ));
    }

    let raw = base64_decode(&b64_lines).map_err(ProtocolError::Serialization)?;
    if raw.len() < 15 || !raw.starts_with(b"openssh-key-v1\0") {
        return Err(ProtocolError::Serialization(
            "Invalid openssh-key-v1 magic header".into(),
        ));
    }

    let needle = b"ssh-ed25519";
    let first_idx = raw
        .windows(needle.len())
        .position(|w| w == needle)
        .ok_or_else(|| ProtocolError::Serialization("Key algorithm is not ssh-ed25519".into()))?;

    let second_idx = raw[first_idx + needle.len()..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|idx| first_idx + needle.len() + idx)
        .ok_or_else(|| {
            ProtocolError::Serialization("Missing private key section in OpenSSH key".into())
        })?;

    let pos = second_idx + needle.len();
    if raw.len() < pos + 4 {
        return Err(ProtocolError::Serialization("Truncated key blob".into()));
    }

    let pub_len = u32::from_be_bytes([raw[pos], raw[pos + 1], raw[pos + 2], raw[pos + 3]]) as usize;
    let pos = pos + 4 + pub_len;
    if raw.len() < pos + 4 {
        return Err(ProtocolError::Serialization(
            "Truncated private key blob".into(),
        ));
    }

    let priv_len =
        u32::from_be_bytes([raw[pos], raw[pos + 1], raw[pos + 2], raw[pos + 3]]) as usize;
    let pos = pos + 4;
    if raw.len() < pos + priv_len || priv_len < 32 {
        return Err(ProtocolError::Serialization(
            "Truncated private seed bytes".into(),
        ));
    }

    let mut seed = [0u8; 32];
    seed.copy_from_slice(&raw[pos..pos + 32]);

    let pos_comment = pos + priv_len;
    let comment = if raw.len() >= pos_comment + 4 {
        let comment_len = u32::from_be_bytes([
            raw[pos_comment],
            raw[pos_comment + 1],
            raw[pos_comment + 2],
            raw[pos_comment + 3],
        ]) as usize;
        if raw.len() >= pos_comment + 4 + comment_len {
            let s = String::from_utf8_lossy(&raw[pos_comment + 4..pos_comment + 4 + comment_len]);
            s.trim_matches(|c: char| c.is_control() || c.is_whitespace())
                .to_string()
        } else {
            "humbled-imported@xous".to_string()
        }
    } else {
        "humbled-imported@xous".to_string()
    };

    Ok((seed, comment))
}

/// Parses a 64-character hex string into a 32-byte Ed25519 seed.
pub fn parse_seed_hex(hex_str: &str) -> Result<[u8; 32], ProtocolError> {
    let s = hex_str.trim().trim_matches(|c| c == '"' || c == '\'');
    if s.len() != 64 {
        return Err(ProtocolError::Serialization(format!(
            "Seed hex string must be exactly 64 characters (got {})",
            s.len()
        )));
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        let byte_str = &s[i * 2..i * 2 + 2];
        out[i] = u8::from_str_radix(byte_str, 16)
            .map_err(|e| ProtocolError::Serialization(format!("Invalid hex byte in seed: {e}")))?;
    }
    Ok(out)
}

/// Loads a private seed and comment from a specified .env file.
pub fn load_seed_from_env_file<P: AsRef<std::path::Path>>(path: P) -> Option<([u8; 32], String)> {
    let content = std::fs::read_to_string(path).ok()?;
    let mut seed = None;
    let mut comment = None;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.is_empty() {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim();
            let val = v.trim().trim_matches(|c| c == '"' || c == '\'');
            if key == "HUMBLED_PRIMARY_KEY_SEED" && !val.is_empty() {
                if let Ok(s) = parse_seed_hex(val) {
                    seed = Some(s);
                }
            } else if key == "HUMBLED_PRIMARY_KEY_COMMENT" && !val.is_empty() {
                comment = Some(val.to_string());
            }
        }
    }

    seed.map(|s| {
        (
            s,
            comment.unwrap_or_else(|| "humbled-primary@chip".to_string()),
        )
    })
}

/// Resolves the primary Ed25519 seed and comment:
/// 1. Compile-time embedded environment variable (if passed during compilation)
/// 2. Runtime environment variable (`HUMBLED_PRIMARY_KEY_SEED`)
/// 3. Local `.env` in current directory or parent directories (up to 5 levels)
/// 4. User profile `~/.humbled/.env`
/// 5. Deterministic fallback to Dabao static key for test suites and CI.
pub fn resolve_primary_seed() -> ([u8; 32], String) {
    if let Some(compile_seed) = option_env!("HUMBLED_PRIMARY_KEY_SEED") {
        if let Ok(s) = parse_seed_hex(compile_seed) {
            let comment = option_env!("HUMBLED_PRIMARY_KEY_COMMENT")
                .unwrap_or("humbled-primary@chip")
                .to_string();
            return (s, comment);
        }
    }

    if let Ok(env_seed) = std::env::var("HUMBLED_PRIMARY_KEY_SEED") {
        if let Ok(s) = parse_seed_hex(&env_seed) {
            let comment = std::env::var("HUMBLED_PRIMARY_KEY_COMMENT")
                .unwrap_or_else(|_| "humbled-primary@chip".to_string());
            return (s, comment);
        }
    }

    if let Ok(mut current_dir) = std::env::current_dir() {
        for _ in 0..5 {
            let env_path = current_dir.join(".env");
            if env_path.is_file() {
                if let Some(res) = load_seed_from_env_file(&env_path) {
                    return res;
                }
            }
            if !current_dir.pop() {
                break;
            }
        }
    }

    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        let home_env = std::path::PathBuf::from(home).join(".humbled").join(".env");
        if home_env.is_file() {
            if let Some(res) = load_seed_from_env_file(&home_env) {
                return res;
            }
        }
    }

    (DABAO_STATIC_SEED, "dabao@humbled-chip".to_string())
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

    #[test]
    fn test_parse_openssh_key() {
        let test_pem = "-----BEGIN OPENSSH PRIVATE KEY-----\n\
b3BlbnNzaC1rZXktdjEAAAAABG5vbmUAAAAEbm9uZQAAAAAAAAABAAAAMwAAAAtzc2gtZW\n\
QyNTUxOQAAACByRYRoPD9dt4Dke2UXdSSi1jpCh/8atUWcTY16GUX7hgAAAKDVLz0o1S89\n\
KAAAAAtzc2gtZWQyNTUxOQAAACByRYRoPD9dt4Dke2UXdSSi1jpCh/8atUWcTY16GUX7hg\n\
AAAEBVwo0Z2ip3Kq4j3b0MEHI8RyGjznA+gOk76xNXhmLaEXJFhGg8P123gOR7ZRd1JKLW\n\
OkKH/xq1RZxNjXoZRfuGAAAAHGh1bWJsZWQtdGVzdC1lZDI1NTE5QGZpeHR1cmUB\n\
-----END OPENSSH PRIVATE KEY-----";

        let (seed, comment) = parse_openssh_ed25519_private_key(test_pem).unwrap();
        assert_eq!(seed.len(), 32);
        assert_eq!(comment, "humbled-test-ed25519@fixture");
    }

    #[test]
    fn test_parse_openssh_rsa_rejected() {
        let rsa_pem = "-----BEGIN OPENSSH PRIVATE KEY-----\n\
b3BlbnNzaC1rZXktdjEAAAAABG5vbmUAAAAEbm9uZQAAAAAAAAABAAABFwAAAAdzc2gtcn\n\
NhAAAAAwEAAQAAAQEA1XN6eq/P9+lZExiF+zlshrIO4PiOM+e3Y9H9V7sVeaXvlQnt1qqs\n\
VswyZutO55Cd1knfI9z7MzlmxSRs56FehhVCMOt3Smxjyxk4x/PlTZ5EXCgZsYye4CZ1C8\n\
yZ5tQVKKvsEBwGP2Kx3nit5C+HcWqzDhublBGojFSddeJ+ofvE3G8oQFCPBV1VRVe2sCdB\n\
LUA3imanmsvXcbyFk42lje5Z/XaehVApTZTG4H3bIs6FP4IHHolI5Z0cVSUEe+XU8IpPcP\n\
NqBn2/N8E9SdACRDZ92eoZZAiP6lNNGjXzl8rJRRylR85ghcyKNxcxZ/N6Czlj1TgnF0C9\n\
uv7N6zH1TwAAA9AWJIPFFiSDxQAAAAdzc2gtcnNhAAABAQDVc3p6r8/36VkTGIX7OWyGsg\n\
7g+I4z57dj0f1XuxV5pe+VCe3WqqxWzDJm607nkJ3WSd8j3PszOWbFJGznoV6GFUIw63dK\n\
bGPLGTjH8+VNnkRcKBmxjJ7gJnULzJnm1BUoq+wQHAY/YrHeeK3kL4dxarMOG5uUEaiMVJ\n\
114n6h+8TcbyhAUI8FXVVFV7awJ0EtQDeKZqeay9dxvIWTjaWN7ln9dp6FUClNlMbgfdsi\n\
zoU/ggceiUjlnRxVJQR75dTwik9w82oGfb83wT1J0AJENn3Z6hlkCI/qU00aNfOXyslFHK\n\
VHzmCFzIo3FzFn83oLOWPVOCcXQL26/s3rMfVPAAAAAwEAAQAAAQEAnVcbQJaacX8z5syb\n\
7pzcr8lPCGyPvhkfaNhgrCu+38X+fdks1aFHmk+5E35+0lkaz9vyPShmjtLQO5/nGzMrTy\n\
Eagp7/dv/A6/Qyk8noDDgO4fO5RNSIRGh0vPbbt3g8BJf+Ub2mqVCiFoDUhbC3YVYqmMqm\n\
-----END OPENSSH PRIVATE KEY-----";

        let result = parse_openssh_ed25519_private_key(rsa_pem);
        assert!(matches!(
            result,
            Err(ProtocolError::Serialization(msg)) if msg.contains("not ssh-ed25519")
        ));
    }

    #[test]
    fn test_v02_opcodes_roundtrip() {
        let opcodes = [
            Opcode::BeginSigningRequest,
            Opcode::GetChallenge,
            Opcode::SubmitResponse,
            Opcode::GetSessionStatus,
            Opcode::CancelRequest,
        ];
        for op in opcodes {
            let req = Request::new(op, 99, b"test-payload".to_vec()).unwrap();
            let bytes = req.to_bytes();
            let parsed = Request::from_bytes(&bytes).unwrap();
            assert_eq!(parsed.op, op);
            assert_eq!(parsed.req_id, 99);
            assert_eq!(parsed.payload, b"test-payload");
        }
    }

    #[test]
    fn test_1p_challenge_generation_and_verification() {
        let mut rng = rand::thread_rng();
        let legend = default_direction_legend();
        let secret = 'K';

        let (challenge, expected) = generate_1p_challenge(
            "sess-123",
            "chal-456",
            "deadbeef",
            "SHA256:fingerprint",
            60,
            secret,
            &legend,
            &mut rng,
        );

        assert_eq!(challenge.session_id, "sess-123");
        assert_eq!(challenge.challenge_id, "chal-456");
        assert_eq!(challenge.round, 1);
        assert_eq!(challenge.grid.len(), 64);
        assert!(challenge.grid.contains('K'));

        // Positive test: correct expected answer passes
        assert!(verify_1p_response(&expected, &expected));
        assert!(verify_1p_response(&expected, &expected.to_lowercase()));

        // Negative test: wrong answers fail
        let wrong_answers = ["U", "D", "L", "R", "S"]
            .iter()
            .filter(|&&a| a != expected)
            .copied()
            .collect::<Vec<_>>();

        for wrong in wrong_answers {
            assert!(!verify_1p_response(&expected, wrong));
        }
    }

    #[test]
    fn test_1p_challenge_emoji_domain() {
        let mut rng = rand::thread_rng();
        let legend = default_direction_legend();
        let secret = '🚀';

        let (challenge, expected) = generate_1p_challenge(
            "sess-emoji",
            "chal-emoji",
            "deadbeef",
            "SHA256:fingerprint",
            60,
            secret,
            &legend,
            &mut rng,
        );

        assert_eq!(challenge.grid.chars().count(), 64);
        assert!(challenge.grid.contains('🚀'));
        assert_eq!(challenge.color_groups.red.len(), 16);
        assert_eq!(challenge.color_groups.green.len(), 16);
        assert_eq!(challenge.color_groups.blue.len(), 16);
        assert_eq!(challenge.color_groups.yellow.len(), 16);

        // Verification passes with expected direction
        assert!(verify_1p_response(&expected, &expected));
    }

    #[test]
    fn test_1p_challenge_symbols_domain() {
        let mut rng = rand::thread_rng();
        let legend = default_direction_legend();
        let secret = 'Ω';

        let (challenge, expected) = generate_1p_challenge(
            "sess-sym",
            "chal-sym",
            "deadbeef",
            "SHA256:fingerprint",
            60,
            secret,
            &legend,
            &mut rng,
        );

        assert_eq!(challenge.grid.chars().count(), 64);
        assert!(challenge.grid.contains('Ω'));
        assert_eq!(challenge.color_groups.red.len(), 16);
        assert_eq!(challenge.color_groups.green.len(), 16);
        assert_eq!(challenge.color_groups.blue.len(), 16);
        assert_eq!(challenge.color_groups.yellow.len(), 16);

        assert!(verify_1p_response(&expected, &expected));
    }

    #[test]
    fn test_1p_challenge_cjk_domain() {
        let mut rng = rand::thread_rng();
        let legend = default_direction_legend();
        let secret = '龙';

        let (challenge, expected) = generate_1p_challenge(
            "sess-cjk",
            "chal-cjk",
            "deadbeef",
            "SHA256:fingerprint",
            60,
            secret,
            &legend,
            &mut rng,
        );

        assert_eq!(challenge.grid.chars().count(), 64);
        assert!(challenge.grid.contains('龙'));
        assert_eq!(challenge.color_groups.red.len(), 16);
        assert_eq!(challenge.color_groups.green.len(), 16);
        assert_eq!(challenge.color_groups.blue.len(), 16);
        assert_eq!(challenge.color_groups.yellow.len(), 16);
        assert!(verify_1p_response(&expected, &expected));
    }

    #[test]
    fn test_1p_challenge_cyrillic_domain() {
        let mut rng = rand::thread_rng();
        let legend = default_direction_legend();
        let secret = 'Ж';

        let (challenge, expected) = generate_1p_challenge(
            "sess-cyrillic",
            "chal-cyrillic",
            "deadbeef",
            "SHA256:fingerprint",
            60,
            secret,
            &legend,
            &mut rng,
        );

        assert_eq!(challenge.grid.chars().count(), 64);
        assert!(challenge.grid.contains('Ж'));
        assert!(verify_1p_response(&expected, &expected));
    }

    #[test]
    fn test_1p_challenge_latin_extended_domain() {
        let mut rng = rand::thread_rng();
        let legend = default_direction_legend();
        let secret = 'é';

        let (challenge, expected) = generate_1p_challenge(
            "sess-latinext",
            "chal-latinext",
            "deadbeef",
            "SHA256:fingerprint",
            60,
            secret,
            &legend,
            &mut rng,
        );

        assert_eq!(challenge.grid.chars().count(), 64);
        assert!(challenge.grid.contains('é'));
        assert!(verify_1p_response(&expected, &expected));
    }

    #[test]
    fn test_1p_challenge_greek_domain() {
        let mut rng = rand::thread_rng();
        let legend = default_direction_legend();
        let secret = 'Ψ';

        let (challenge, expected) = generate_1p_challenge(
            "sess-greek",
            "chal-greek",
            "deadbeef",
            "SHA256:fingerprint",
            60,
            secret,
            &legend,
            &mut rng,
        );

        assert_eq!(challenge.grid.chars().count(), 64);
        assert!(challenge.grid.contains('Ψ'));
        assert!(verify_1p_response(&expected, &expected));
    }

    #[test]
    fn test_1p_challenge_universal_dynamic_unicode() {
        let mut rng = rand::thread_rng();
        let legend = default_direction_legend();
        // Test Hangul (Korean), Thai, and Runes
        for &secret in &['한', 'ก', 'ᚠ'] {
            let (challenge, expected) = generate_1p_challenge(
                "sess-dyn",
                "chal-dyn",
                "deadbeef",
                "SHA256:fingerprint",
                60,
                secret,
                &legend,
                &mut rng,
            );

            assert_eq!(challenge.grid.chars().count(), 64);
            assert!(challenge.grid.contains(secret));
            assert_eq!(challenge.color_groups.red.len(), 16);
            assert_eq!(challenge.color_groups.green.len(), 16);
            assert_eq!(challenge.color_groups.blue.len(), 16);
            assert_eq!(challenge.color_groups.yellow.len(), 16);
            assert!(verify_1p_response(&expected, &expected));
        }
    }

    #[test]
    fn test_multip_cyclic_target_indexing() {
        let password_long: Vec<char> = "SECRET".chars().collect();
        // 2 rounds when password length is 6:
        assert_eq!(get_cyclic_target_char(&password_long, 1), 'S');
        assert_eq!(get_cyclic_target_char(&password_long, 2), 'E');

        let password_short: Vec<char> = "K9".chars().collect();
        // 3 rounds when password length is 2 (cycles!):
        assert_eq!(get_cyclic_target_char(&password_short, 1), 'K');
        assert_eq!(get_cyclic_target_char(&password_short, 2), '9');
        assert_eq!(get_cyclic_target_char(&password_short, 3), 'K');
        assert_eq!(get_cyclic_target_char(&password_short, 4), '9');

        let password_single: Vec<char> = vec!['X'];
        assert_eq!(get_cyclic_target_char(&password_single, 1), 'X');
        assert_eq!(get_cyclic_target_char(&password_single, 2), 'X');
    }

    #[test]
    fn test_multip_challenge_generation() {
        let mut rng = rand::thread_rng();
        let legend = default_direction_legend();
        let password: Vec<char> = "K9".chars().collect();

        // Round 1 of 2:
        let char1 = get_cyclic_target_char(&password, 1);
        let (chal1, exp1) = generate_multip_challenge(
            "sess-multi",
            "chal-1",
            "digest123",
            "fp123",
            60,
            char1,
            1,
            2,
            &legend,
            &mut rng,
        );
        assert_eq!(chal1.round, 1);
        assert_eq!(chal1.total_rounds, 2);
        assert!(chal1.grid.contains('K'));
        assert!(verify_1p_response(&exp1, &exp1));

        // Round 2 of 2:
        let char2 = get_cyclic_target_char(&password, 2);
        let (chal2, exp2) = generate_multip_challenge(
            "sess-multi",
            "chal-2",
            "digest123",
            "fp123",
            60,
            char2,
            2,
            2,
            &legend,
            &mut rng,
        );
        assert_eq!(chal2.round, 2);
        assert_eq!(chal2.total_rounds, 2);
        assert!(chal2.grid.contains('9'));
        assert!(verify_1p_response(&exp2, &exp2));
    }

    #[test]
    fn test_parse_seed_hex() {
        let valid = "85d6300bc4e34c9deb8eec7c796bd9753adefd1929bf159cd83be9b47c321d15";
        let parsed = parse_seed_hex(valid).expect("should parse valid 64-char hex");
        assert_eq!(parsed[0], 0x85);
        assert_eq!(parsed[31], 0x15);

        // Invalid length
        assert!(parse_seed_hex("1234").is_err());

        // Invalid characters
        assert!(
            parse_seed_hex("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz")
                .is_err()
        );
    }

    #[test]
    fn test_resolve_primary_seed_finds_local_env() {
        let (seed, comment) = resolve_primary_seed();
        // If local .env is present (e.g. dev workstation), it loads the configured key.
        // If running in CI or clean environment without .env, it deterministically falls back to dabao.
        if comment == "humbled-primary@chip" {
            assert_eq!(seed[0], 0x85);
        } else {
            assert_eq!(comment, "dabao@humbled-chip");
            assert_eq!(seed, DABAO_STATIC_SEED);
        }
    }

    #[test]
    fn test_v07_protocol_types_and_opcodes() {
        assert_eq!(Opcode::try_from(20).unwrap(), Opcode::ResetEnclave);
        assert_eq!(Opcode::try_from(21).unwrap(), Opcode::GetEventLog);
        assert_eq!(Opcode::try_from(22).unwrap(), Opcode::SimulateRollback);
        assert_eq!(Opcode::try_from(23).unwrap(), Opcode::ClaimDeviceCode);

        let claim = ClaimDeviceCodePayload {
            code: "482910".to_string(),
        };
        let ser_claim = serde_json::to_string(&claim).unwrap();
        let de_claim: ClaimDeviceCodePayload = serde_json::from_str(&ser_claim).unwrap();
        assert_eq!(de_claim.code, "482910");

        let evt = EventRecord {
            id: 1,
            timestamp: 1700000000,
            correlation_id: "corr-12345".to_string(),
            provenance: "simulated_hardware_event".to_string(),
            category: "rram".to_string(),
            summary: "DPA chaff pass executed".to_string(),
            details: Some("Slot shuffle verified".to_string()),
        };
        let ser = serde_json::to_string(&evt).unwrap();
        let de: EventRecord = serde_json::from_str(&ser).unwrap();
        assert_eq!(de.correlation_id, "corr-12345");
        assert_eq!(de.provenance, "simulated_hardware_event");

        let rb = SimulateRollbackPayload {
            target_counter: 999,
            token: None,
        };
        let ser_rb = serde_json::to_string(&rb).unwrap();
        let de_rb: SimulateRollbackPayload = serde_json::from_str(&ser_rb).unwrap();
        assert_eq!(de_rb.target_counter, 999);

        assert_eq!(Opcode::try_from(24).unwrap(), Opcode::GetAuthPolicy);
        assert_eq!(Opcode::try_from(25).unwrap(), Opcode::UpdateAuthPolicy);
    }

    #[test]
    fn test_1p_star_rotated_legend_is_bijection() {
        let mut rng = rand::thread_rng();
        let mut seen_yellow_dirs = std::collections::HashSet::new();

        for _ in 0..32 {
            let legend = generate_rotated_legend(&mut rng);
            assert_eq!(legend.get("skip").map(String::as_str), Some("S"));

            let dirs: std::collections::HashSet<&str> = ["yellow", "green", "blue", "red"]
                .iter()
                .map(|c| legend.get(*c).expect("color present").as_str())
                .collect();
            assert_eq!(dirs, ["U", "D", "L", "R"].into_iter().collect());
            seen_yellow_dirs.insert(legend["yellow"].clone());
        }

        // Over 32 random permutations, yellow must take more than 1 direction
        assert!(seen_yellow_dirs.len() > 1);
    }

    #[test]
    fn test_1p_star_difficulty_profiles_and_escalation() {
        // SSH signing starts at min 2 rounds and never leaks password_len (only scales with recent_failures)
        assert_eq!(DifficultyProfile::SSH_SIGNING.compute_rounds(1, 0), 2);
        assert_eq!(DifficultyProfile::SSH_SIGNING.compute_rounds(2, 0), 2);
        assert_eq!(DifficultyProfile::SSH_SIGNING.compute_rounds(6, 0), 2);
        assert_eq!(DifficultyProfile::SSH_SIGNING.compute_rounds(20, 0), 2);
        assert_eq!(DifficultyProfile::SSH_SIGNING.compute_rounds(1, 3), 5);
        assert_eq!(DifficultyProfile::SSH_SIGNING.compute_rounds(1, 50), 30);

        // Admin/Config is strictly stronger and also independent of password_len
        assert_eq!(DifficultyProfile::ADMIN_CONFIG.compute_rounds(1, 0), 6);
        assert_eq!(DifficultyProfile::ADMIN_CONFIG.compute_rounds(2, 0), 6);
        assert_eq!(DifficultyProfile::ADMIN_CONFIG.compute_rounds(4, 0), 6);
        assert_eq!(DifficultyProfile::ADMIN_CONFIG.compute_rounds(2, 2), 8);
    }

    #[test]
    fn test_1p_star_round_schedule_and_decoy_omission() {
        let mut rng = rand::thread_rng();
        let password: Vec<char> = "ha".chars().collect();

        // Cyclic without decoys: round 1='h', 2='a', 3='h'
        let sched = generate_round_schedule(&password, 3, 0, &mut rng);
        assert_eq!(sched.len(), 3);
        assert_eq!(sched[0].target_char, 'h');
        assert_eq!(sched[1].target_char, 'a');
        assert_eq!(sched[2].target_char, 'h');
        assert!(sched.iter().all(|s| !s.is_decoy));

        // With decoys on 6-round admin schedule
        let sched_decoy = generate_round_schedule(&password, 6, 2, &mut rng);
        assert_eq!(sched_decoy.len(), 6);
        assert_eq!(sched_decoy.iter().filter(|s| s.is_decoy).count(), 2);

        // Decoy challenge strictly omits target_char and expects Skip ("S")
        let legend = generate_rotated_legend(&mut rng);
        let (chal, exp) = generate_multip_challenge_with_decoy(
            "sess-decoy",
            "chal-decoy",
            "digest",
            "fp",
            60,
            'h',
            true,
            1,
            6,
            &legend,
            &mut rng,
        );
        assert!(!chal.grid.contains('h'));
        assert_eq!(exp, "S");
        assert_eq!(chal.legend, legend);
    }

    #[test]
    fn test_1p_star_multi_hue_skip_and_legend_hardening() {
        let mut rng = rand::thread_rng();
        let mut seen_active_colors = std::collections::HashSet::new();
        let mut saw_unmapped_skip = false;

        for r in 1..=48u32 {
            let legend = generate_1p_star_legend(&mut rng);
            assert_eq!(legend.get("skip").map(String::as_str), Some("S"));
            let active_keys: Vec<&String> =
                legend.keys().filter(|k| k.as_str() != "skip").collect();
            assert_eq!(
                active_keys.len(),
                4,
                "Expected 4 active legend colors out of 12 hues"
            );
            for k in &active_keys {
                seen_active_colors.insert((*k).clone());
            }

            let (chal, expected) = generate_multip_challenge_with_decoy(
                "sess-multihue",
                "chal-mh",
                "digest",
                "fp",
                60,
                'K',
                false,
                r,
                48,
                &legend,
                &mut rng,
            );
            assert_eq!(chal.grid.chars().count(), 64);
            assert_eq!(chal.color_buckets.len(), 16);
            let total_chars: usize = chal.color_buckets.values().map(Vec::len).sum();
            assert_eq!(total_chars, 64);
            for (color_name, chars) in &chal.color_buckets {
                assert_eq!(
                    chars.len(),
                    4,
                    "Color {color_name} must have exact uniform 4 tiles (64 / 16 = 4) so active hues never leak via bucket count (got {})",
                    chars.len()
                );
            }
            assert_eq!(chal.resolve_expected_direction('K'), expected);
            if expected == "S" {
                saw_unmapped_skip = true;
            }
        }

        assert!(
            seen_active_colors.len() >= 8,
            "Expected wide rotation across 12 visual hues, saw {:?}",
            seen_active_colors
        );
        assert!(
            saw_unmapped_skip,
            "Expected unmapped non-legend colors to trigger Skip ('S') even when target char is present"
        );
    }

    #[test]
    fn test_cvd_safe_keeps_full_palette_and_avoids_confusable_target_skip() {
        let mut rng = rand::thread_rng();
        let mut legend = std::collections::HashMap::new();
        legend.insert("yellow".to_string(), "U".to_string());
        legend.insert("blue".to_string(), "D".to_string());
        legend.insert("orange".to_string(), "L".to_string());
        legend.insert("black".to_string(), "R".to_string());
        legend.insert("skip".to_string(), "S".to_string());

        for _ in 0..40 {
            let (chal, _exp) = generate_multip_challenge_with_decoy_and_cvd(
                "sess-cvd", "chal-cvd", "deadbeef", "fp", 30, 'r', false, 1, 2, &legend, true,
                &mut rng,
            );
            assert!(chal.color_buckets.len() >= ALL_1P_STAR_COLORS.len());
            let target_bucket = chal
                .color_buckets
                .iter()
                .find(|(_, chars)| chars.iter().any(|c| c == "r"))
                .map(|(k, _)| k.as_str())
                .unwrap();
            let is_active = legend.contains_key(target_bucket) && target_bucket != "skip";
            if !is_active {
                for active in ["yellow", "blue", "orange", "black"] {
                    assert!(
                        !is_cvd_confusable(target_bucket, active),
                        "Target 'r' landed on Skip color {target_bucket}, which is CVD-confusable with active color {active}"
                    );
                }
            }
        }
    }
}
