//! Humbled Signer Service
//!
//! Provides the core signing, key management, and visual challenge authorization
//! logic for Humbled.
//! In accordance with the security policy:
//! - Ephemeral identities can be generated on demand.
//! - Public keys can be exported in OpenSSH wire format and authorized_keys format.
//! - Signatures are generated over arbitrary challenge payloads using pure-Rust constant-time Ed25519.
//! - Private key export is PERMANENTLY PROHIBITED.
//! - In v0.2, signatures require prior single-use backend visual challenge authorization.

use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use thiserror::Error;
#[cfg(target_arch = "wasm32")]
use web_time::{Duration, SystemTime, UNIX_EPOCH};

use humbled_protocol::*;

pub mod authorization;
pub use authorization::*;

pub mod dabao_enclave;
pub use dabao_enclave::*;

pub mod xous_enclave;
pub use xous_enclave::*;

pub mod kdf_vault;
pub use kdf_vault::*;

#[cfg(all(not(target_arch = "wasm32"), not(target_os = "xous")))]
pub mod dabao_serial;
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "xous")))]
pub use dabao_serial::*;

#[cfg(all(
    feature = "host-hid",
    not(target_arch = "wasm32"),
    not(target_os = "xous")
))]
pub mod dabao_hid;
#[cfg(all(
    feature = "host-hid",
    not(target_arch = "wasm32"),
    not(target_os = "xous")
))]
pub use dabao_hid::*;

pub const SIGNER_NAME: &str = "humbled-signer";

/// Git-describe version (e.g., "v1.4.0-9-g4f083b3") embedded at compile time.
#[cfg(not(target_os = "xous"))]
pub const SIGNER_VERSION: &str = git_version::git_version!(
    args = ["--tags", "--always", "--dirty"],
    fallback = "unknown"
);
#[cfg(target_os = "xous")]
pub const SIGNER_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Error, Debug, PartialEq, Eq)]
pub enum SignerError {
    #[error("No identity currently loaded; generate one first")]
    NoIdentity,
    #[error("Private key export is strictly forbidden by policy")]
    NotPermitted,
    #[error("Invalid payload: {0}")]
    InvalidPayload(String),
    #[error("Authorization required: visual challenge must be completed before signing")]
    AuthorizationRequired,
    #[error("Authorization already consumed; each approval is strictly single-use")]
    AuthorizationConsumed,
    #[error("Signing session expired")]
    SessionExpired,
    #[error("Signing session cancelled")]
    SessionCancelled,
    #[error("Signing session failed: incorrect challenge response")]
    SessionFailed,
    #[error("Signing session busy: another signing request is currently active")]
    Busy,
    #[error(
        "Payload digest mismatch: signature requested for a different payload than authorized"
    )]
    PayloadMismatch,
    #[error("Unknown or invalid session: {0}")]
    InvalidSession(String),
    #[error("Invalid or unrecognized 6-digit device code")]
    InvalidDeviceCode,
    #[error("This one-time device code has already been used or invalidated")]
    DeviceCodeConsumed,
    #[error("Verification throttled: must wait before next attempt (1P* exponential backoff)")]
    RateLimited,
    #[error("{0}")]
    LockedOut(String),
    #[error("Session purpose mismatch: operation not permitted for this session type")]
    SessionPurposeMismatch,
    #[error("Administrative token invalid or expired")]
    InvalidAdminToken,
    #[error("Cannot delete hardcoded primary key")]
    CannotDeleteHardcodedKey,
    #[error("Key not found with fingerprint: {0}")]
    KeyNotFound(String),
    #[error("Hardware tamper detected: enclave locked and private keys zeroized ({0})")]
    HardwareTamperDetected(String),
    #[error("Internal signer error: {0}")]
    Internal(String),
}

#[derive(Clone)]
pub struct ManagedKey {
    pub signing_key: SigningKey,
    pub verifying_key: VerifyingKey,
    pub comment: String,
    pub pubkey_info: PublicKeyInfo,
    pub is_hardcoded: bool,
    pub created_at: u64,
}

impl ManagedKey {
    pub fn to_key_entry(&self, is_active: bool) -> KeyEntry {
        KeyEntry {
            algorithm: self.pubkey_info.algorithm.clone(),
            fingerprint: self.pubkey_info.fingerprint.clone(),
            comment: self.comment.clone(),
            authorized_keys_line: self.pubkey_info.authorized_keys_line.clone(),
            public_key_raw: self.pubkey_info.public_key_raw.clone(),
            ssh_wire_blob: self.pubkey_info.ssh_wire_blob.clone(),
            is_active,
            is_hardcoded: self.is_hardcoded,
            created_at: self.created_at,
        }
    }
}

pub type KeyState = ManagedKey;

/// Decoy constant-shape session served for non-matching 6-digit device PIN claims (HMB-2026-010)
/// so an attacker cannot distinguish a wrong PIN from a wrong visual response before all rounds run.
#[derive(Clone)]
pub struct ShadowSession {
    pub session_id: String,
    pub current_round: u32,
    pub total_rounds: u32,
    pub payload_digest: String,
    pub created_at: u64,
    pub expires_at: u64,
    pub challenge_data: ChallengeData,
    pub state: SessionState,
}

#[derive(Clone)]
pub struct ActiveSession {
    pub session_id: String,
    pub challenge_id: String,
    pub device_code: String,
    pub device_code_claimed: bool,
    pub payload_digest: String,
    pub payload_len: usize,
    pub created_at: u64,
    pub expires_at: u64,
    pub state: SessionState,
    pub current_round: u32,
    pub total_rounds: u32,
    pub password: Vec<char>,
    pub round_schedule: Vec<RoundSpec>,
    pub expected_answer: String,
    pub challenge_data: ChallengeData,
    pub purpose: SessionPurpose,
    pub correlation_id: String,
    pub skip_rounds_count: u32,
    /// Accumulated constant-time validity across intermediate rounds (`1..total_rounds`).
    /// Never disclosed early ("superposition"): only collapsed on the final round.
    pub all_rounds_valid: bool,
}

fn normalize_device_code(raw: &str) -> Option<String> {
    let digits: String = raw
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    if digits.len() == 6 && digits.chars().all(|c| c.is_ascii_digit()) {
        Some(digits)
    } else {
        None
    }
}

fn generate_unique_device_code(trng: &DabaoTrng, owc: &DabaoOwc) -> String {
    for _ in 0..64 {
        let candidate = format!("{:06}", trng.next_u32_hardware() % 1_000_000);
        if !owc.is_token_consumed(&format!("devcode:{candidate}")) {
            return candidate;
        }
    }
    format!("{:06}", trng.next_u32_hardware() % 1_000_000)
}

const CHALLENGE_REQUEST_WINDOW_SECS: u64 = 60;
const MAX_CHALLENGE_REQUESTS_PER_WINDOW: usize = 6;
const MAX_CHALLENGING_CANCELS_BEFORE_ESCALATION: usize = 2;

struct SignerInner {
    keys: Vec<ManagedKey>,
    active_key_index: usize,
    active_session: Option<ActiveSession>,
    shadow_sessions: std::collections::VecDeque<ShadowSession>,
    require_authorization: bool,
    password: Vec<char>,
    ssh_profile: DifficultyProfile,
    admin_profile: DifficultyProfile,
    custom_rounds: Option<u32>,
    round_timeout_secs: u64,
    decoy_rounds_enabled: bool,
    cvd_safe: bool,
    direction_legend: HashMap<String, String>,
    onboarded: bool,
    palette_colors: HashMap<String, String>,
    totp_seed: Option<Vec<u8>>,
    replay_state: ReplayState,
    throttle_ssh: ExponentialThrottle,
    throttle_admin: ExponentialThrottle,
    challenge_request_timestamps: std::collections::VecDeque<u64>,
    challenging_cancel_timestamps: std::collections::VecDeque<u64>,
    admin_manager: AdminSessionManager,
    enclave: DabaoEnclave,
    #[cfg(all(
        feature = "host-hid",
        not(target_arch = "wasm32"),
        not(target_os = "xous")
    ))]
    hardware: Option<Arc<DabaoHardwareTransport>>,
    #[cfg(all(
        not(feature = "host-hid"),
        not(target_arch = "wasm32"),
        not(target_os = "xous")
    ))]
    hardware: Option<Arc<DabaoSerialHardware>>,
    hardware_pubkey_raw: Option<[u8; 32]>,
    events: std::collections::VecDeque<EventRecord>,
    next_event_id: u64,
}

impl SignerInner {
    fn record_event(
        &mut self,
        correlation_id: &str,
        provenance: &str,
        category: &str,
        summary: &str,
        details: Option<&str>,
    ) {
        let event = EventRecord {
            id: self.next_event_id,
            timestamp: current_timestamp_secs(),
            correlation_id: correlation_id.to_string(),
            provenance: provenance.to_string(),
            category: category.to_string(),
            summary: summary.to_string(),
            details: details.map(|s| s.to_string()),
        };
        self.next_event_id += 1;
        if self.events.len() >= 256 {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }

    fn check_challenge_request_admission(
        &mut self,
        purpose: SessionPurpose,
        now: u64,
    ) -> Result<(), SignerError> {
        let (lockout_secs, tamper_alert, bypass_window) = match purpose {
            SessionPurpose::AdminAccess => (
                self.throttle_admin.lockout_remaining_secs(),
                self.throttle_admin.is_tamper_lockout(),
                self.throttle_admin.is_zero_interval(),
            ),
            SessionPurpose::SshSigning => (
                self.throttle_ssh.lockout_remaining_secs(),
                self.throttle_ssh.is_tamper_lockout(),
                self.throttle_ssh.is_zero_interval(),
            ),
        };
        if lockout_secs > 0 {
            return Err(SignerError::LockedOut(if tamper_alert {
                format!(
                    "High-abuse lockout active ({lockout_secs}s remaining): repeated failed attempts triggered security alert"
                )
            } else {
                format!(
                    "Authentication locked out ({lockout_secs}s remaining) after repeated failures"
                )
            }));
        }
        if !bypass_window {
            while self
                .challenge_request_timestamps
                .front()
                .is_some_and(|&ts| now.saturating_sub(ts) >= CHALLENGE_REQUEST_WINDOW_SECS)
            {
                self.challenge_request_timestamps.pop_front();
            }
            if self.challenge_request_timestamps.len() >= MAX_CHALLENGE_REQUESTS_PER_WINDOW {
                self.record_event(
                    "challenge-rate-limit",
                    "[SECURITY ALERT]",
                    "CHALLENGE_REQUEST_RATE_LIMITED",
                    "Challenge request burst limit exceeded (max 6 requests per 60s window)",
                    None,
                );
                return Err(SignerError::RateLimited);
            }
            self.challenge_request_timestamps.push_back(now);
        }
        Ok(())
    }

    fn max_ssh_escalation(&self) -> u32 {
        let base = if let Some(custom) = self.custom_rounds {
            custom.clamp(1, 30)
        } else {
            self.ssh_profile.compute_rounds(self.password.len(), 0)
        };
        self.ssh_profile
            .max_rounds
            .clamp(1, 30)
            .saturating_sub(base)
    }

    fn max_admin_escalation(&self) -> u32 {
        let base = self.admin_profile.compute_rounds(self.password.len(), 0);
        self.admin_profile
            .max_rounds
            .clamp(1, 30)
            .saturating_sub(base)
    }

    fn record_bruteforce_failure(
        &mut self,
        correlation_id: &str,
        purpose: SessionPurpose,
        summary: &str,
    ) {
        let (tamper_alert, recent_failures, lockout_remaining, next_rounds) = match purpose {
            SessionPurpose::AdminAccess => {
                let max_esc = self.max_admin_escalation();
                let tamper = self.throttle_admin.record_failure_with_cap(max_esc);
                let recent = self.throttle_admin.recent_failures();
                let lockout = self.throttle_admin.lockout_remaining_secs();
                let next_r = self
                    .admin_profile
                    .compute_rounds(self.password.len(), recent);
                (tamper, recent, lockout, next_r)
            }
            SessionPurpose::SshSigning => {
                let max_esc = self.max_ssh_escalation();
                let tamper = self.throttle_ssh.record_failure_with_cap(max_esc);
                let recent = self.throttle_ssh.recent_failures();
                let lockout = self.throttle_ssh.lockout_remaining_secs();
                let next_r = if let Some(custom) = self.custom_rounds {
                    custom.saturating_add(recent).clamp(1, 30)
                } else {
                    self.ssh_profile.compute_rounds(self.password.len(), recent)
                };
                (tamper, recent, lockout, next_r)
            }
        };

        if tamper_alert {
            self.record_event(
                correlation_id,
                "[SIMULATED HARDWARE EVENT]",
                "TAMPER_LOCKOUT",
                "High-abuse threshold (20 consecutive failures) triggered 1P* security lockout",
                None,
            );
        } else if lockout_remaining > 0 {
            let lockout_details = format!(
                "recent_failures={}, next_rounds={}, lockout_remaining_secs={}",
                recent_failures, next_rounds, lockout_remaining
            );
            self.record_event(
                correlation_id,
                "[SECURITY ALERT]",
                "BRUTEFORCE_LOCKOUT",
                "Repeated verification failures triggered hardware cooldown lockout",
                Some(&lockout_details),
            );
        }

        let _ = self.replay_state.record_auth_attempt(
            current_timestamp_secs(),
            false,
            next_rounds,
            lockout_remaining > 0,
        );

        let alert_details = format!(
            "recent_failures={}, escalated_rounds={}, purpose={:?}",
            recent_failures, next_rounds, purpose
        );
        self.record_event(
            correlation_id,
            "[SECURITY ALERT]",
            "BRUTEFORCE_ATTEMPT",
            &format!(
                "Brute-force alert: {} persistent escalation penalty round(s) latched (auto-escalated to {} rounds)",
                recent_failures, next_rounds
            ),
            Some(&alert_details),
        );
        self.record_event(
            correlation_id,
            "[APPLICATION EVENT]",
            "AUTH_FAILED",
            summary,
            None,
        );
    }

    /// Generates a hardware-TRNG 1P* challenge round while enforcing a strict
    /// per-session Skip (`"S"`) quota (`max_skips = total_rounds / 2`).
    /// If `skip_rounds_used >= max_skips` and the random layout would evaluate to
    /// `"S"`, the enclave re-iterates TRNG draws (`<= 32` attempts, with a
    /// deterministic active-bucket fallback) so blind Skip-spamming across all
    /// rounds has strictly 0% probability of authorizing any session.
    #[allow(clippy::too_many_arguments)]
    fn generate_guarded_1p_star_round(
        &mut self,
        session_id: &str,
        challenge_id: &str,
        payload_digest: &str,
        fingerprint: &str,
        timeout_remaining: u64,
        spec: RoundSpec,
        round: u32,
        total_rounds: u32,
        skip_rounds_used: u32,
    ) -> (ChallengeData, String) {
        let max_skips = total_rounds / 2;
        let allow_skip = skip_rounds_used < max_skips;
        let candidate_is_decoy = spec.is_decoy && allow_skip;

        let mut chosen: Option<(ChallengeData, String)> = None;
        for _ in 0..32 {
            let legend = if self.onboarded {
                self.direction_legend.clone()
            } else {
                generate_1p_star_legend(&mut self.enclave.trng)
            };
            let (data, expected) = generate_multip_challenge_with_decoy_and_cvd(
                session_id,
                challenge_id,
                payload_digest,
                fingerprint,
                timeout_remaining,
                spec.target_char,
                candidate_is_decoy,
                round,
                total_rounds,
                &legend,
                self.cvd_safe,
                &mut self.enclave.trng,
            );
            if candidate_is_decoy {
                chosen = Some((data, expected));
                break;
            }
            if expected != "S" {
                chosen = Some((data, expected));
                break;
            }
            if allow_skip && self.enclave.trng.next_u32_hardware().is_multiple_of(5) {
                chosen = Some((data, expected));
                break;
            }
            chosen = Some((data, expected));
        }

        let (mut data, mut expected) = chosen.expect("at least one 1P* round draw must run");

        if !allow_skip && expected == "S" {
            let target_s = spec.target_char.to_string();
            let old_bucket = data.color_buckets.iter().find_map(|(c, chars)| {
                if chars.contains(&target_s) {
                    Some(c.clone())
                } else {
                    None
                }
            });
            let active_color = data
                .legend
                .keys()
                .find(|k| {
                    k.as_str() != "skip"
                        && data.color_buckets.get(*k).is_some_and(|v| !v.is_empty())
                })
                .cloned();

            if let Some(active_c) = active_color {
                let mut swapped_donor: Option<String> = None;
                if let Some(active_chars) = data.color_buckets.get_mut(&active_c) {
                    if !active_chars.is_empty() {
                        let donor = std::mem::replace(&mut active_chars[0], target_s.clone());
                        swapped_donor = Some(donor);
                    }
                }
                if let (Some(old_c), Some(donor)) = (old_bucket, swapped_donor) {
                    if let Some(old_chars) = data.color_buckets.get_mut(&old_c) {
                        if let Some(pos) = old_chars.iter().position(|c| c == &target_s) {
                            old_chars[pos] = donor;
                        }
                    }
                }
                data.color_groups.red = data.color_buckets.get("red").cloned().unwrap_or_default();
                data.color_groups.green =
                    data.color_buckets.get("green").cloned().unwrap_or_default();
                data.color_groups.blue =
                    data.color_buckets.get("blue").cloned().unwrap_or_default();
                data.color_groups.yellow = data
                    .color_buckets
                    .get("yellow")
                    .cloned()
                    .unwrap_or_default();
                expected = data.resolve_expected_direction(spec.target_char);
            }
        }

        if self.onboarded {
            // Once sealed in Baochip, NEVER expose the user's legend mapping outside the enclave.
            data.legend.clear();
            data.colors = if self.palette_colors.is_empty() {
                default_color_hex_map()
            } else {
                self.palette_colors.clone()
            };
        } else {
            data.colors.extend(self.palette_colors.clone());
        }
        (data, expected)
    }
}

#[derive(Clone)]
pub struct SignerService {
    inner: Arc<Mutex<SignerInner>>,
}

impl Default for SignerService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "xous")]
fn current_timestamp_secs() -> u64 {
    static XOUS_BOOT_ANCHOR: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let anchor = XOUS_BOOT_ANCHOR.get_or_init(std::time::Instant::now);
    // Anchor monotonic uptime onto a non-zero epoch baseline when no wall-clock RTC is synced.
    1_700_000_000u64.saturating_add(anchor.elapsed().as_secs())
}

#[cfg(not(target_os = "xous"))]
fn current_timestamp_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl SignerService {
    fn create_managed_key(
        signing_key: SigningKey,
        comment: &str,
        is_hardcoded: bool,
    ) -> ManagedKey {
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

        ManagedKey {
            signing_key,
            verifying_key,
            comment: comment.to_string(),
            pubkey_info,
            is_hardcoded,
            created_at: current_timestamp_secs(),
        }
    }

    /// Creates a signer service initialized with a specified seed as primary key #0.
    pub fn with_seed(seed: [u8; 32], comment: &str) -> Self {
        let hardcoded = Self::create_managed_key(SigningKey::from_bytes(&seed), comment, true);
        let ssh_profile = DifficultyProfile::SSH_SIGNING;
        let admin_profile = DifficultyProfile::ADMIN_CONFIG;
        Self {
            inner: Arc::new(Mutex::new(SignerInner {
                keys: vec![hardcoded],
                active_key_index: 0,
                active_session: None,
                shadow_sessions: std::collections::VecDeque::new(),
                require_authorization: true,
                password: vec![DEFAULT_SECRET_CHAR],
                ssh_profile,
                admin_profile,
                custom_rounds: None,
                round_timeout_secs: 30,
                decoy_rounds_enabled: true,
                cvd_safe: false,
                direction_legend: default_direction_legend(),
                onboarded: false,
                palette_colors: default_color_hex_map(),
                totp_seed: None,
                replay_state: ReplayState::memory_only(),
                throttle_ssh: ExponentialThrottle::with_policy(
                    Duration::from_secs(ssh_profile.throttle_base_secs),
                    ssh_profile.lockout_threshold,
                    Duration::from_secs(ssh_profile.lockout_duration_secs),
                ),
                throttle_admin: ExponentialThrottle::with_policy(
                    Duration::from_secs(admin_profile.throttle_base_secs),
                    admin_profile.lockout_threshold,
                    Duration::from_secs(admin_profile.lockout_duration_secs),
                ),
                challenge_request_timestamps: std::collections::VecDeque::new(),
                challenging_cancel_timestamps: std::collections::VecDeque::new(),
                admin_manager: AdminSessionManager::new(),
                enclave: DabaoEnclave::new(),
                #[cfg(all(not(target_arch = "wasm32"), not(target_os = "xous")))]
                hardware: None,
                hardware_pubkey_raw: None,
                events: std::collections::VecDeque::new(),
                next_event_id: 1,
            })),
        }
    }

    #[cfg(not(feature = "hardware"))]
    /// Creates a signer service initialized with the hardcoded Dabao static identity as key #0.
    pub fn new() -> Self {
        Self::with_seed(DABAO_STATIC_SEED, "dabao@humbled-chip")
    }

    #[cfg(feature = "hardware")]
    /// In physical hardware builds (HMB-2026-013), static test seeds are strictly compiled out.
    /// The signer starts empty and requires an attached physical silicon enclave or on-chip TRNG key generation.
    pub fn new() -> Self {
        Self::empty()
    }

    /// Creates a signer service initialized with the resolved primary key (.env, environment, or fallback).
    pub fn primary() -> Self {
        let (seed, comment) = resolve_primary_seed();
        Self::with_seed(seed, &comment)
    }

    /// Creates an empty signer service without any identities (for tests testing uninitialized state).
    pub fn empty() -> Self {
        let ssh_profile = DifficultyProfile::SSH_SIGNING;
        let admin_profile = DifficultyProfile::ADMIN_CONFIG;
        Self {
            inner: Arc::new(Mutex::new(SignerInner {
                keys: Vec::new(),
                active_key_index: 0,
                active_session: None,
                shadow_sessions: std::collections::VecDeque::new(),
                require_authorization: true,
                password: vec![DEFAULT_SECRET_CHAR],
                ssh_profile,
                admin_profile,
                custom_rounds: None,
                round_timeout_secs: 30,
                decoy_rounds_enabled: true,
                cvd_safe: false,
                direction_legend: default_direction_legend(),
                onboarded: false,
                palette_colors: default_color_hex_map(),
                totp_seed: None,
                replay_state: ReplayState::memory_only(),
                throttle_ssh: ExponentialThrottle::with_policy(
                    Duration::from_secs(ssh_profile.throttle_base_secs),
                    ssh_profile.lockout_threshold,
                    Duration::from_secs(ssh_profile.lockout_duration_secs),
                ),
                throttle_admin: ExponentialThrottle::with_policy(
                    Duration::from_secs(admin_profile.throttle_base_secs),
                    admin_profile.lockout_threshold,
                    Duration::from_secs(admin_profile.lockout_duration_secs),
                ),
                challenge_request_timestamps: std::collections::VecDeque::new(),
                challenging_cancel_timestamps: std::collections::VecDeque::new(),
                admin_manager: AdminSessionManager::new(),
                enclave: DabaoEnclave::new(),
                #[cfg(all(not(target_arch = "wasm32"), not(target_os = "xous")))]
                hardware: None,
                hardware_pubkey_raw: None,
                events: std::collections::VecDeque::new(),
                next_event_id: 1,
            })),
        }
    }

    /// Configures the TOTP verification seed for owner authentication (v0.5).
    pub fn set_totp_seed(&self, seed: Option<Vec<u8>>) {
        if let Ok(mut lock) = self.inner.lock() {
            lock.totp_seed = seed;
        }
    }

    /// Sets the file path for durable replay state persistence (FR-08).
    pub fn set_replay_state_path(&self, path: &Path) {
        if let Ok(mut lock) = self.inner.lock() {
            lock.replay_state = ReplayState::load_or_create(path);
        }
    }

    /// Configures minimum interval between verification attempts (FR-12 / 1P*).
    pub fn set_throttle_min_interval(&self, min_interval: Duration) {
        if let Ok(mut lock) = self.inner.lock() {
            lock.throttle_ssh = ExponentialThrottle::with_policy(
                min_interval,
                lock.ssh_profile.lockout_threshold,
                Duration::from_secs(lock.ssh_profile.lockout_duration_secs),
            );
            lock.throttle_admin = ExponentialThrottle::with_policy(
                min_interval,
                lock.admin_profile.lockout_threshold,
                Duration::from_secs(lock.admin_profile.lockout_duration_secs),
            );
        }
    }

    /// Resets the attempt throttle (for test harnesses).
    pub fn reset_throttle_for_test(&self) {
        if let Ok(mut lock) = self.inner.lock() {
            lock.throttle_ssh.reset_for_test();
            lock.throttle_admin.reset_for_test();
            lock.challenge_request_timestamps.clear();
            lock.challenging_cancel_timestamps.clear();
        }
    }

    /// Rotates the development seed: updates seed, invalidates active sessions,
    /// and safely clears replay state (FR-14).
    pub fn rotate_totp_seed(&self, new_seed: Vec<u8>) -> Result<(), std::io::Error> {
        if let Ok(mut lock) = self.inner.lock() {
            lock.totp_seed = Some(new_seed);
            lock.active_session = None;
            lock.replay_state.clear()?;
        }
        Ok(())
    }

    /// Creates a signer service pre-seeded with a new ephemeral identity.
    pub fn with_ephemeral_identity(comment: &str) -> Self {
        let service = Self::empty();
        service
            .generate_identity(comment)
            .expect("failed to generate initial identity");
        service
    }

    /// Creates a signer service pre-seeded with a specific 32-byte Ed25519 seed.
    pub fn from_seed(seed: [u8; 32], comment: &str) -> Self {
        let service = Self::empty();
        service.load_from_seed(seed, comment).expect("valid seed");
        service
    }

    /// Creates a signer service initialized with the hardcoded Dabao static identity.
    pub fn dabao_static() -> Self {
        Self::new()
    }

    /// Loads an identity from an OpenSSH private key file (e.g. ~/.ssh/id_ed25519).
    pub fn from_openssh_key_file<P: AsRef<std::path::Path>>(path: P) -> Result<Self, SignerError> {
        let content =
            std::fs::read_to_string(path).map_err(|e| SignerError::Internal(e.to_string()))?;
        let (seed, comment) = parse_openssh_ed25519_private_key(&content)
            .map_err(|e| SignerError::InvalidPayload(e.to_string()))?;
        let service = Self::empty();
        service.load_from_seed(seed, &comment)?;
        Ok(service)
    }

    /// Sets whether challenge-gated authorization is strictly enforced before signing.
    pub fn set_require_authorization(&self, required: bool) {
        if let Ok(mut lock) = self.inner.lock() {
            lock.require_authorization = required;
        }
    }

    /// Configures the user's secret visual credentials using 1P* adaptive defaults.
    pub fn set_credentials(&self, secret_char: char, legend: HashMap<String, String>) {
        if let Ok(mut lock) = self.inner.lock() {
            lock.password = vec![secret_char];
            lock.custom_rounds = None;
            lock.decoy_rounds_enabled = true;
            lock.direction_legend = legend;
        }
    }

    /// Configures 1P* multi-character password, optional explicit SSH/Admin minimum rounds, and decoy policy.
    pub fn set_1p_star_credentials(
        &self,
        password: &str,
        ssh_min_rounds: Option<u32>,
        admin_min_rounds: Option<u32>,
        decoy_rounds: bool,
    ) {
        if let Ok(mut lock) = self.inner.lock() {
            let chars: Vec<char> = password.chars().collect();
            lock.password = if chars.is_empty() {
                vec![DEFAULT_SECRET_CHAR]
            } else {
                chars
            };
            if let Some(sr) = ssh_min_rounds {
                lock.ssh_profile.min_rounds = sr.clamp(1, 30);
            }
            if let Some(ar) = admin_min_rounds {
                lock.admin_profile.min_rounds = ar.clamp(1, 30);
            }
            lock.custom_rounds = None;
            lock.decoy_rounds_enabled = decoy_rounds;
        }
    }

    /// Configures the user's multi-character secret password and explicit challenge rounds (disables decoys for deterministic cyclic tests).
    pub fn set_password_credentials(
        &self,
        password: &str,
        rounds: u32,
        legend: HashMap<String, String>,
    ) {
        if let Ok(mut lock) = self.inner.lock() {
            let chars: Vec<char> = password.chars().collect();
            lock.password = if chars.is_empty() {
                vec![DEFAULT_SECRET_CHAR]
            } else {
                chars
            };
            lock.custom_rounds = Some(rounds.clamp(1, 30));
            lock.decoy_rounds_enabled = false;
            lock.direction_legend = legend;
        }
    }

    /// Loads a private key from a 32-byte seed.
    pub fn load_from_seed(
        &self,
        seed: [u8; 32],
        comment: &str,
    ) -> Result<PublicKeyInfo, SignerError> {
        let signing_key = SigningKey::from_bytes(&seed);
        let managed = Self::create_managed_key(signing_key, comment, false);
        let pubkey_info = managed.pubkey_info.clone();

        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;
        lock.keys.push(managed);
        lock.active_key_index = lock.keys.len() - 1;

        Ok(pubkey_info)
    }

    /// Generates a fresh ephemeral Ed25519 identity inside the service.
    /// The private key is retained in memory and never exported.
    pub fn generate_identity(&self, comment: &str) -> Result<PublicKeyInfo, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        if lock.enclave.tamper.is_tampered() {
            return Err(SignerError::HardwareTamperDetected(
                "hardware tamper active: key generation forbidden".to_string(),
            ));
        }

        lock.enclave.rram.execute_dpa_chaff_pass(&lock.enclave.trng);
        let signing_key = SigningKey::generate(&mut lock.enclave.trng);
        let managed = Self::create_managed_key(signing_key, comment, false);
        let pubkey_info = managed.pubkey_info.clone();

        lock.keys.push(managed);
        lock.active_key_index = lock.keys.len() - 1;

        Ok(pubkey_info)
    }

    fn build_external_pubkey_entry(
        raw_pub: [u8; 32],
        comment: &str,
    ) -> Result<(PublicKeyInfo, ManagedKey), SignerError> {
        let verifying_key = VerifyingKey::from_bytes(&raw_pub)
            .map_err(|e| SignerError::Internal(format!("Invalid hardware public key: {e}")))?;
        let raw_bytes = verifying_key.to_bytes();
        let ssh_wire_blob = encode_ed25519_public_wire(&raw_bytes);
        let fingerprint = calculate_fingerprint(&ssh_wire_blob);
        let authorized_keys_line = format!(
            "{} {} {}",
            SSH_KEY_TYPE,
            base64_encode(&ssh_wire_blob),
            comment
        );
        let pubkey_info = PublicKeyInfo {
            algorithm: SSH_KEY_TYPE.to_string(),
            public_key_raw: raw_bytes.to_vec(),
            ssh_wire_blob,
            authorized_keys_line,
            fingerprint,
        };

        // Placeholder SigningKey (never used for hardware / BLE-only identities)
        let dummy_sk = SigningKey::from_bytes(&[0u8; 32]);
        let hw_managed = ManagedKey {
            signing_key: dummy_sk,
            verifying_key,
            comment: comment.to_string(),
            pubkey_info: pubkey_info.clone(),
            is_hardcoded: true,
            created_at: current_timestamp_secs(),
        };
        Ok((pubkey_info, hw_managed))
    }

    /// Registers a public-key-only OpenSSH `ssh-ed25519` line (no private key, for BLE-only signing).
    pub fn load_public_key_only(
        &self,
        authorized_key_line: &str,
    ) -> Result<PublicKeyInfo, SignerError> {
        let mut parts = authorized_key_line.trim().splitn(3, char::is_whitespace);
        let alg = parts.next().unwrap_or("");
        let b64 = parts.next().unwrap_or("");
        let comment = parts
            .next()
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .unwrap_or("dabao@humbled-chip");
        if alg != SSH_KEY_TYPE || b64.is_empty() {
            return Err(SignerError::Internal(format!(
                "Expected `{SSH_KEY_TYPE} <base64> [comment]` public key line"
            )));
        }
        let wire = base64_decode(b64)
            .map_err(|e| SignerError::Internal(format!("Invalid base64 public key: {e}")))?;
        if wire.len() != 51 || &wire[..15] != b"\x00\x00\x00\x0bssh-ed25519" {
            return Err(SignerError::Internal(
                "Invalid OpenSSH ssh-ed25519 wire public key blob".to_string(),
            ));
        }
        let mut raw_pub = [0u8; 32];
        raw_pub.copy_from_slice(&wire[19..51]);
        let (pubkey_info, hw_managed) = Self::build_external_pubkey_entry(raw_pub, comment)?;

        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "xous")))]
        {
            lock.hardware = None;
        }
        lock.hardware_pubkey_raw = Some(raw_pub);
        lock.keys.clear();
        lock.keys.push(hw_managed);
        lock.active_key_index = 0;
        Ok(pubkey_info)
    }

    /// Attaches a physical Baochip Dabao hardware enclave over USB HID (`RailBao` architecture).
    #[cfg(all(
        feature = "host-hid",
        not(target_arch = "wasm32"),
        not(target_os = "xous")
    ))]
    pub fn attach_hardware_hid(
        &self,
        hw: DabaoHidHardware,
        info: &DabaoHardwareInfo,
    ) -> Result<PublicKeyInfo, SignerError> {
        self.attach_hardware_transport(DabaoHardwareTransport::Hid(hw), info)
    }

    /// Attaches a physical Baochip Dabao hardware enclave over USB CDC-ACM serial.
    #[cfg(all(
        feature = "host-hid",
        not(target_arch = "wasm32"),
        not(target_os = "xous")
    ))]
    pub fn attach_hardware_serial(
        &self,
        hw: DabaoSerialHardware,
        info: &DabaoHardwareInfo,
    ) -> Result<PublicKeyInfo, SignerError> {
        self.attach_hardware_transport(DabaoHardwareTransport::Serial(hw), info)
    }

    /// Attaches a physical Baochip Dabao hardware enclave over USB CDC-ACM serial (no-HID build).
    #[cfg(all(
        not(feature = "host-hid"),
        not(target_arch = "wasm32"),
        not(target_os = "xous")
    ))]
    pub fn attach_hardware_serial(
        &self,
        hw: DabaoSerialHardware,
        info: &DabaoHardwareInfo,
    ) -> Result<PublicKeyInfo, SignerError> {
        let (pubkey_info, hw_managed) =
            Self::build_external_pubkey_entry(info.public_key, "dabao@humbled-chip")?;

        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;
        let port = hw.port_path().to_string();
        lock.hardware = Some(Arc::new(hw));
        lock.hardware_pubkey_raw = Some(info.public_key);
        lock.keys.clear();
        lock.keys.push(hw_managed);
        lock.active_key_index = 0;
        lock.enclave.owc.reset(info.owc);
        lock.record_event(
            "hw-init",
            "[REAL HARDWARE EVENT]",
            "DABAO_SILICON_ATTACHED",
            &format!(
                "Attached physical Baochip Dabao ({}, {}) on {}",
                info.chip, info.os, port
            ),
            Some(&format!(
                "owc={}, trng_sample=0x{}, fp={}",
                info.owc, info.trng_hex, pubkey_info.fingerprint
            )),
        );
        Ok(pubkey_info)
    }

    #[cfg(all(
        feature = "host-hid",
        not(target_arch = "wasm32"),
        not(target_os = "xous")
    ))]
    fn attach_hardware_transport(
        &self,
        hw: DabaoHardwareTransport,
        info: &DabaoHardwareInfo,
    ) -> Result<PublicKeyInfo, SignerError> {
        let (pubkey_info, hw_managed) =
            Self::build_external_pubkey_entry(info.public_key, "dabao@humbled-chip")?;

        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;
        let port = hw.port_path().to_string();
        lock.hardware = Some(Arc::new(hw));
        lock.hardware_pubkey_raw = Some(info.public_key);
        lock.keys.clear();
        lock.keys.push(hw_managed);
        lock.active_key_index = 0;
        lock.enclave.owc.reset(info.owc);
        lock.record_event(
            "hw-init",
            "[REAL HARDWARE EVENT]",
            "DABAO_SILICON_ATTACHED",
            &format!(
                "Attached physical Baochip Dabao ({}, {}) on {}",
                info.chip, info.os, port
            ),
            Some(&format!(
                "owc={}, trng_sample=0x{}, fp={}",
                info.owc, info.trng_hex, pubkey_info.fingerprint
            )),
        );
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
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "xous")))]
        let hw_active = self
            .inner
            .lock()
            .map(|l| l.hardware.is_some())
            .unwrap_or(false);
        #[cfg(target_os = "xous")]
        let hw_active = true;
        #[cfg(target_arch = "wasm32")]
        let hw_active = false;
        CapabilitiesInfo {
            algorithms: vec![SSH_KEY_TYPE.to_string()],
            max_payload_len: MAX_PAYLOAD_LEN,
            hardware_key_protection: hw_active,
        }
    }

    /// Returns public key representation (wire format, authorized_keys line, SHA256 fingerprint).
    pub fn get_public_key(&self) -> Result<PublicKeyInfo, SignerError> {
        let lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;
        let key = lock
            .keys
            .get(lock.active_key_index)
            .ok_or(SignerError::NoIdentity)?;
        Ok(key.pubkey_info.clone())
    }

    // -----------------------------------------------------------------------
    // SSH Key Manager Operations (Multi-Key On-Chip Keystore)
    // -----------------------------------------------------------------------

    /// Lists all identities currently managed on-chip.
    pub fn list_keys(&self) -> Result<ListKeysResponse, SignerError> {
        let lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        if lock.keys.is_empty() {
            return Ok(ListKeysResponse {
                keys: Vec::new(),
                active_fingerprint: String::new(),
            });
        }

        let active_fp = lock
            .keys
            .get(lock.active_key_index)
            .map(|k| k.pubkey_info.fingerprint.clone())
            .unwrap_or_default();

        let key_entries = lock
            .keys
            .iter()
            .enumerate()
            .map(|(idx, k)| k.to_key_entry(idx == lock.active_key_index))
            .collect();

        Ok(ListKeysResponse {
            keys: key_entries,
            active_fingerprint: active_fp,
        })
    }

    /// Generates a new Ed25519 identity on-chip with a specified comment/label.
    pub fn generate_key(&self, comment: &str) -> Result<GenerateKeyResponse, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        if lock.enclave.tamper.is_tampered() {
            return Err(SignerError::HardwareTamperDetected(
                "hardware tamper active: key generation forbidden".to_string(),
            ));
        }

        lock.enclave.rram.execute_dpa_chaff_pass(&lock.enclave.trng);
        let signing_key = SigningKey::generate(&mut lock.enclave.trng);
        let managed = Self::create_managed_key(signing_key, comment, false);
        let entry = managed.to_key_entry(false);

        lock.keys.push(managed);

        Ok(GenerateKeyResponse {
            key: entry,
            message: "New Ed25519 SSH key generated on-chip".to_string(),
        })
    }

    /// Sets the active identity by fingerprint.
    pub fn set_active_key(&self, fingerprint: &str) -> Result<SetActiveKeyResponse, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        let found_idx = lock
            .keys
            .iter()
            .position(|k| k.pubkey_info.fingerprint == fingerprint);

        match found_idx {
            Some(idx) => {
                lock.active_key_index = idx;
                Ok(SetActiveKeyResponse {
                    success: true,
                    active_fingerprint: fingerprint.to_string(),
                    message: format!("Active signing key set to {}", fingerprint),
                })
            }
            None => Err(SignerError::KeyNotFound(fingerprint.to_string())),
        }
    }

    /// Deletes a secondary identity by fingerprint.
    /// The hardcoded primary key (index 0 / `is_hardcoded`) CANNOT be deleted.
    pub fn delete_key(&self, fingerprint: &str) -> Result<DeleteKeyResponse, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        let found_idx = lock
            .keys
            .iter()
            .position(|k| k.pubkey_info.fingerprint == fingerprint);

        let idx = match found_idx {
            Some(i) => i,
            None => return Err(SignerError::KeyNotFound(fingerprint.to_string())),
        };

        if lock.keys[idx].is_hardcoded {
            return Err(SignerError::CannotDeleteHardcodedKey);
        }

        lock.keys.remove(idx);

        // Adjust active_key_index if needed
        if lock.active_key_index == idx {
            lock.active_key_index = 0;
        } else if lock.active_key_index > idx {
            lock.active_key_index = lock.active_key_index.saturating_sub(1);
        }

        if !lock.keys.is_empty() && lock.active_key_index >= lock.keys.len() {
            lock.active_key_index = lock.keys.len() - 1;
        }

        Ok(DeleteKeyResponse {
            success: true,
            message: format!("Key {} deleted from on-chip keystore", fingerprint),
        })
    }

    // -----------------------------------------------------------------------
    // Visual Challenge Authorization Lifecycle (PRD v0.2)
    // -----------------------------------------------------------------------

    /// Creates a pending signing request and initializes a visual challenge session.
    pub fn begin_signing_request(
        &self,
        req: &BeginSigningRequestPayload,
    ) -> Result<BeginSigningResponsePayload, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        if lock.keys.is_empty() {
            return Err(SignerError::NoIdentity);
        }

        let now = current_timestamp_secs();

        if lock.enclave.tamper.is_tampered() {
            return Err(SignerError::HardwareTamperDetected(
                "hardware tamper active: signing request rejected".to_string(),
            ));
        }

        // Enforce single active pending request rule
        let mut expired_code_to_burn: Option<String> = None;
        let mut expired_challenge_timeout: Option<(String, SessionPurpose)> = None;
        if let Some(ref mut session) = lock.active_session {
            let is_terminal = matches!(
                session.state,
                SessionState::Completed
                    | SessionState::Failed
                    | SessionState::Expired
                    | SessionState::Cancelled
            );
            if !is_terminal {
                if now >= session.expires_at {
                    if session.state == SessionState::Challenging {
                        expired_challenge_timeout =
                            Some((session.correlation_id.clone(), session.purpose));
                    }
                    session.state = SessionState::Expired;
                    expired_code_to_burn = Some(session.device_code.clone());
                } else {
                    return Err(SignerError::Busy);
                }
            }
        }
        if let Some(old_code) = expired_code_to_burn {
            lock.enclave
                .owc
                .consume_token(&format!("devcode:{old_code}"));
        }
        if let Some((cid, purpose)) = expired_challenge_timeout {
            lock.record_bruteforce_failure(
                &cid,
                purpose,
                "Challenge request timed out before completion",
            );
        }

        lock.check_challenge_request_admission(SessionPurpose::SshSigning, now)?;

        let correlation_id = req.correlation_id.clone().unwrap_or_else(|| {
            let cid_num = lock.enclave.trng.next_u32_hardware();
            format!("req-{cid_num:08x}")
        });

        let session_num = lock.enclave.trng.next_u32_hardware();
        let challenge_num = lock.enclave.trng.next_u32_hardware();
        let session_id = format!("sess-{session_num:08x}");
        let challenge_id = format!("chal-{challenge_num:08x}");
        let device_code = generate_unique_device_code(&lock.enclave.trng, &lock.enclave.owc);

        let password = lock.password.clone();
        let recent_failures = lock.throttle_ssh.recent_failures();
        let total_rounds = if let Some(custom) = lock.custom_rounds {
            custom.saturating_add(recent_failures).clamp(1, 30)
        } else {
            lock.ssh_profile
                .compute_rounds(password.len(), recent_failures)
        };
        let max_decoys = if lock.decoy_rounds_enabled && total_rounds >= 3 {
            total_rounds / 4
        } else {
            0
        };
        let round_schedule =
            generate_round_schedule(&password, total_rounds, max_decoys, &mut lock.enclave.trng);

        // Configurable round timeout (10s–60s per round, default 60s), scaled across total_rounds
        let per_round = if req.timeout_secs > 0 && req.timeout_secs != 60 {
            req.timeout_secs
        } else {
            lock.round_timeout_secs
        };
        let timeout = (total_rounds as u64).saturating_mul(per_round.max(10));
        let expires_at = now + timeout;

        let fingerprint = if let Some(ref fp) = req.key_fingerprint {
            let exists = lock.keys.iter().any(|k| &k.pubkey_info.fingerprint == fp);
            if !exists {
                return Err(SignerError::KeyNotFound(fp.clone()));
            }
            fp.clone()
        } else {
            lock.keys
                .get(lock.active_key_index)
                .map(|k| k.pubkey_info.fingerprint.clone())
                .unwrap_or_default()
        };

        let first_round = round_schedule[0];
        let (mut challenge_data, expected_answer) = lock.generate_guarded_1p_star_round(
            &session_id,
            &challenge_id,
            &req.payload_digest,
            &fingerprint,
            timeout,
            first_round,
            1,
            total_rounds,
            0,
        );
        challenge_data.correlation_id = Some(correlation_id.clone());

        lock.record_event(
            &correlation_id,
            "[APPLICATION EVENT]",
            "SIGNING_REQUEST",
            &format!("Signing request initiated for key {}", fingerprint),
            Some(&format!(
                "payload_digest={}, protocol=1P*, rounds={}",
                req.payload_digest, total_rounds
            )),
        );
        lock.record_event(
            &correlation_id,
            "[APPLICATION EVENT]",
            "DEVICE_CODE_ISSUED",
            "One-time 6-digit device authorization PIN issued",
            None,
        );
        lock.record_event(
            &correlation_id,
            "[SIMULATED HARDWARE EVENT]",
            "TRNG_ENTROPY",
            "Hardware TRNG seeded 1P* rotating-legend session parameters",
            Some("TRNG ring oscillator health: NOMINAL"),
        );

        let session = ActiveSession {
            session_id: session_id.clone(),
            challenge_id: challenge_id.clone(),
            device_code: device_code.clone(),
            device_code_claimed: false,
            payload_digest: req.payload_digest.clone(),
            payload_len: req.payload_len,
            created_at: now,
            expires_at,
            state: SessionState::Pending,
            current_round: 1,
            total_rounds,
            password,
            round_schedule,
            expected_answer,
            challenge_data,
            purpose: SessionPurpose::SshSigning,
            correlation_id: correlation_id.clone(),
            skip_rounds_count: 0,
            all_rounds_valid: true,
        };

        lock.active_session = Some(session);

        Ok(BeginSigningResponsePayload {
            session_id,
            challenge_id,
            expires_at,
            timeout_secs: timeout,
            correlation_id: Some(correlation_id),
            device_code,
        })
    }

    /// Initiates an administrative login visual challenge session (FR-06, FR-07, FR-13).
    pub fn begin_admin_session(
        &self,
        timeout_secs: u64,
    ) -> Result<BeginAdminSessionResponse, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        if lock.keys.is_empty() {
            return Err(SignerError::NoIdentity);
        }

        let now = current_timestamp_secs();

        if lock.enclave.tamper.is_tampered() {
            return Err(SignerError::HardwareTamperDetected(
                "hardware tamper active: admin session rejected".to_string(),
            ));
        }

        // Enforce max 1 pending session across clients and purposes (FR-12)
        let mut expired_code_to_burn: Option<String> = None;
        if let Some(ref sess) = lock.active_session {
            if now < sess.expires_at
                && (sess.state == SessionState::Pending
                    || sess.state == SessionState::Challenging
                    || sess.state == SessionState::Authorized)
            {
                return Err(SignerError::Busy);
            }
            if now >= sess.expires_at {
                expired_code_to_burn = Some(sess.device_code.clone());
            }
        }
        if let Some(old_code) = expired_code_to_burn {
            lock.enclave
                .owc
                .consume_token(&format!("devcode:{old_code}"));
        }

        lock.check_challenge_request_admission(SessionPurpose::AdminAccess, now)?;

        let session_num = lock.enclave.trng.next_u32_hardware();
        let challenge_num = lock.enclave.trng.next_u32_hardware();
        let session_id = format!("sess-adm-{session_num:08x}");
        let challenge_id = format!("chal-{challenge_num:08x}");
        let correlation_id = format!("admin-{session_num:08x}");
        let device_code = generate_unique_device_code(&lock.enclave.trng, &lock.enclave.owc);

        let timeout = if timeout_secs == 0 { 60 } else { timeout_secs };
        let expires_at = now + timeout;

        let fingerprint = lock
            .keys
            .get(lock.active_key_index)
            .map(|k| k.pubkey_info.fingerprint.clone())
            .unwrap_or_default();

        let password = lock.password.clone();
        let recent_failures = lock.throttle_admin.recent_failures();
        let total_rounds = lock
            .admin_profile
            .compute_rounds(password.len(), recent_failures);
        let max_decoys = if lock.decoy_rounds_enabled && total_rounds >= 3 {
            (total_rounds / 3).max(1)
        } else {
            0
        };
        let round_schedule =
            generate_round_schedule(&password, total_rounds, max_decoys, &mut lock.enclave.trng);

        let first_round = round_schedule[0];
        let (mut challenge_data, expected_answer) = lock.generate_guarded_1p_star_round(
            &session_id,
            &challenge_id,
            "ADMIN_SESSION_LOGIN",
            &fingerprint,
            timeout,
            first_round,
            1,
            total_rounds,
            0,
        );
        challenge_data.correlation_id = Some(correlation_id.clone());

        lock.record_event(
            &correlation_id,
            "[APPLICATION EVENT]",
            "ADMIN_SESSION",
            "1P* administrative login challenge initiated (hardened difficulty)",
            Some(&format!("protocol=1P*, rounds={total_rounds}")),
        );
        lock.record_event(
            &correlation_id,
            "[SIMULATED HARDWARE EVENT]",
            "TRNG_ENTROPY",
            "Hardware TRNG seeded 1P* admin rotating-legend parameters",
            Some("TRNG ring oscillator health: NOMINAL"),
        );

        let session = ActiveSession {
            session_id: session_id.clone(),
            challenge_id: challenge_id.clone(),
            device_code: device_code.clone(),
            device_code_claimed: false,
            payload_digest: "ADMIN_SESSION_LOGIN".to_string(),
            payload_len: 0,
            created_at: now,
            expires_at,
            state: SessionState::Challenging,
            current_round: 1,
            total_rounds,
            password,
            round_schedule,
            expected_answer,
            challenge_data,
            purpose: SessionPurpose::AdminAccess,
            correlation_id,
            skip_rounds_count: 0,
            all_rounds_valid: true,
        };

        lock.active_session = Some(session);

        Ok(BeginAdminSessionResponse {
            session_id,
            challenge_id,
            expires_at,
            timeout_secs: timeout,
            device_code,
        })
    }

    fn spawn_shadow_session(lock: &mut SignerInner, now: u64) -> ChallengeData {
        let sess_num = lock.enclave.trng.next_u32_hardware();
        let chal_num = lock.enclave.trng.next_u32_hardware();
        let session_id = format!("sess-{sess_num:08x}");
        let challenge_id = format!("chal-{chal_num:08x}");
        let mut digest_bytes = [0u8; 32];
        for chunk in digest_bytes.chunks_mut(4) {
            let v = lock.enclave.trng.next_u32_hardware().to_le_bytes();
            chunk.copy_from_slice(&v);
        }
        let payload_digest = hex::encode(digest_bytes);
        let fingerprint = lock
            .keys
            .get(lock.active_key_index)
            .map(|k| k.pubkey_info.fingerprint.clone())
            .unwrap_or_default();

        let pw_len = lock.password.len().max(1);
        let ssh_recent = lock.throttle_ssh.recent_failures();
        let total_rounds = if let Some(custom) = lock.custom_rounds {
            custom.saturating_add(ssh_recent).clamp(1, 30)
        } else {
            lock.ssh_profile.compute_rounds(pw_len, ssh_recent)
        };
        let per_round = lock.round_timeout_secs.clamp(10, 60);
        let timeout = (total_rounds as u64).saturating_mul(per_round);
        let expires_at = now + timeout;

        let legend = generate_1p_star_legend(&mut lock.enclave.trng);
        let dummy_target = *lock.password.first().unwrap_or(&DEFAULT_SECRET_CHAR);
        let (mut challenge_data, _) = generate_multip_challenge_with_decoy(
            &session_id,
            &challenge_id,
            &payload_digest,
            &fingerprint,
            timeout,
            dummy_target,
            false,
            1,
            total_rounds,
            &legend,
            &mut lock.enclave.trng,
        );
        if lock.onboarded {
            challenge_data.legend.clear();
            challenge_data.colors = default_color_hex_map();
        } else {
            challenge_data.colors.extend(lock.palette_colors.clone());
        }

        if lock.shadow_sessions.len() >= 16 {
            lock.shadow_sessions.pop_front();
        }
        lock.shadow_sessions.push_back(ShadowSession {
            session_id,
            current_round: 1,
            total_rounds,
            payload_digest,
            created_at: now,
            expires_at,
            challenge_data: challenge_data.clone(),
            state: SessionState::Challenging,
        });

        lock.record_event(
            "shadow-pin",
            "[APPLICATION EVENT]",
            "SHADOW_PIN_SESSION",
            "Non-matching 6-digit PIN diverted to constant-shape anti-oracle challenge",
            None,
        );

        challenge_data
    }

    /// Atomically claims and permanently burns a one-time 6-digit device PIN in Dabao OWC.
    /// Wrong, expired, cancelled, or consumed 6-digit PINs receive an indistinguishable
    /// constant-shape shadow challenge (HMB-2026-010) and reject uniformly on the final round.
    pub fn claim_device_code(&self, raw_code: &str) -> Result<ChallengeData, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        if lock.enclave.tamper.is_tampered() {
            return Err(SignerError::HardwareTamperDetected(
                "hardware tamper active: device code claim rejected".to_string(),
            ));
        }

        if lock.keys.is_empty() {
            return Err(SignerError::NoIdentity);
        }

        let normalized = normalize_device_code(raw_code).ok_or(SignerError::InvalidDeviceCode)?;
        let token_key = format!("devcode:{normalized}");
        let now = current_timestamp_secs();

        if lock.enclave.owc.is_token_consumed(&token_key) {
            return Ok(Self::spawn_shadow_session(&mut lock, now));
        }

        let real_match = {
            if let Some(session) = lock.active_session.as_mut() {
                if session.device_code == normalized
                    && now < session.expires_at
                    && !session.device_code_claimed
                    && matches!(
                        session.state,
                        SessionState::Pending | SessionState::Challenging
                    )
                {
                    session.device_code_claimed = true;
                    if session.state == SessionState::Pending {
                        session.state = SessionState::Challenging;
                    }
                    let mut data = session.challenge_data.clone();
                    data.timeout_remaining_secs = session.expires_at.saturating_sub(now);
                    Some((data, session.correlation_id.clone()))
                } else {
                    if session.device_code == normalized && now >= session.expires_at {
                        session.state = SessionState::Expired;
                    }
                    None
                }
            } else {
                None
            }
        };

        let Some((challenge_data, correlation_id)) = real_match else {
            return Ok(Self::spawn_shadow_session(&mut lock, now));
        };

        if !lock.enclave.owc.consume_token(&token_key) {
            return Ok(Self::spawn_shadow_session(&mut lock, now));
        }

        lock.record_event(
            &correlation_id,
            "[SIMULATED HARDWARE EVENT]",
            "DEVICE_CODE_CLAIMED",
            "One-time 6-digit device code claimed and burned in Dabao OWC",
            None,
        );

        Ok(challenge_data)
    }

    /// Validates an active administrative session token.
    pub fn validate_admin_session(&self, token: &str) -> ValidateAdminSessionResponse {
        let now = current_timestamp_secs();
        if let Ok(mut lock) = self.inner.lock() {
            if let Some(record) = lock.admin_manager.validate_token(token, now) {
                return ValidateAdminSessionResponse {
                    valid: true,
                    expires_at: record.expires_at,
                    message: "Administrative session is valid and active.".to_string(),
                };
            }
        }
        ValidateAdminSessionResponse {
            valid: false,
            expires_at: 0,
            message: "Administrative token is invalid or expired.".to_string(),
        }
    }

    /// Logs out an administrative session token.
    pub fn admin_logout(&self, token: &str) -> AdminLogoutResponse {
        if let Ok(mut lock) = self.inner.lock() {
            let success = lock.admin_manager.revoke_token(token);
            AdminLogoutResponse {
                success,
                message: if success {
                    "Administrative session logged out successfully.".to_string()
                } else {
                    "Administrative session not found or already expired.".to_string()
                },
            }
        } else {
            AdminLogoutResponse {
                success: false,
                message: "Internal lock error".to_string(),
            }
        }
    }

    /// Retrieves renderable challenge data for the browser.
    /// Does NOT reveal the expected answer or secret credentials.
    pub fn get_challenge(&self, session_id: &str) -> Result<ChallengeData, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        if lock.keys.is_empty() {
            return Err(SignerError::NoIdentity);
        }

        let now = current_timestamp_secs();
        if let Some(shadow) = lock
            .shadow_sessions
            .iter_mut()
            .find(|s| s.session_id == session_id)
        {
            if now >= shadow.expires_at {
                shadow.state = SessionState::Expired;
                return Err(SignerError::SessionExpired);
            }
            return match shadow.state {
                SessionState::Pending | SessionState::Challenging => {
                    shadow.state = SessionState::Challenging;
                    let mut data = shadow.challenge_data.clone();
                    data.timeout_remaining_secs = shadow.expires_at.saturating_sub(now);
                    Ok(data)
                }
                SessionState::Failed => Err(SignerError::SessionFailed),
                SessionState::Expired => Err(SignerError::SessionExpired),
                SessionState::Cancelled => Err(SignerError::SessionCancelled),
                _ => Err(SignerError::SessionFailed),
            };
        }

        let session = lock
            .active_session
            .as_mut()
            .ok_or_else(|| SignerError::InvalidSession(session_id.to_string()))?;

        if !session_id.is_empty() && session.session_id != session_id {
            return Err(SignerError::InvalidSession(session_id.to_string()));
        }

        if now >= session.expires_at {
            let was_challenging = session.state == SessionState::Challenging;
            let cid = session.correlation_id.clone();
            let purpose = session.purpose;
            session.state = SessionState::Expired;
            let expired_code = session.device_code.clone();
            lock.enclave
                .owc
                .consume_token(&format!("devcode:{expired_code}"));
            if was_challenging {
                lock.record_bruteforce_failure(
                    &cid,
                    purpose,
                    "Challenge request timed out before completion",
                );
            }
            return Err(SignerError::SessionExpired);
        }

        match session.state {
            SessionState::Pending => {
                session.state = SessionState::Challenging;
            }
            SessionState::Challenging | SessionState::Authorized => {}
            SessionState::Failed => return Err(SignerError::SessionFailed),
            SessionState::Expired => return Err(SignerError::SessionExpired),
            SessionState::Cancelled => return Err(SignerError::SessionCancelled),
            SessionState::Completed => {
                return Err(SignerError::InvalidSession(
                    "Session already completed".into(),
                ))
            }
            SessionState::Signing => {
                return Err(SignerError::InvalidSession(
                    "Session signing in progress".into(),
                ))
            }
        }

        let mut data = session.challenge_data.clone();
        data.timeout_remaining_secs = session.expires_at.saturating_sub(now);
        Ok(data)
    }

    /// Verifies the user's submitted challenge response.
    pub fn submit_response(
        &self,
        payload: &SubmitResponsePayload,
    ) -> Result<SubmitResponseResult, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        if lock.keys.is_empty() {
            return Err(SignerError::NoIdentity);
        }

        // Determine session purpose for per-purpose exponential throttling
        let purpose_for_throttle = lock
            .active_session
            .as_ref()
            .filter(|s| s.session_id == payload.session_id)
            .map(|s| s.purpose)
            .unwrap_or(SessionPurpose::SshSigning);

        // 1. Backend 1P* exponential throttling & lockout admission check
        let admission_res = match purpose_for_throttle {
            SessionPurpose::AdminAccess => lock
                .throttle_admin
                .check_admission_for_round(&payload.session_id, payload.round),
            SessionPurpose::SshSigning => lock
                .throttle_ssh
                .check_admission_for_round(&payload.session_id, payload.round),
        };
        if let Err(err) = admission_res {
            return Err(match err {
                ThrottleError::RateLimited => SignerError::RateLimited,
                ThrottleError::LockedOut {
                    remaining_secs,
                    tamper_alert,
                } => SignerError::LockedOut(if tamper_alert {
                    format!(
                        "High-abuse lockout active ({remaining_secs}s remaining): repeated failed attempts triggered security alert"
                    )
                } else {
                    format!(
                        "Authentication locked out ({remaining_secs}s remaining) after repeated failures"
                    )
                }),
            });
        }

        let fingerprint = lock
            .keys
            .get(lock.active_key_index)
            .map(|k| k.pubkey_info.fingerprint.clone())
            .unwrap_or_default();
        let totp_seed = lock.totp_seed.clone();
        let now = current_timestamp_secs();

        // Check anti-oracle shadow session (wrong / consumed / cancelled 6-digit device PIN)
        let shadow_meta = lock
            .shadow_sessions
            .iter()
            .position(|s| s.session_id == payload.session_id);
        if let Some(idx) = shadow_meta {
            let (current_round, total_rounds, expires_at, state, payload_digest) = {
                let s = &mut lock.shadow_sessions[idx];
                if now >= s.expires_at {
                    s.state = SessionState::Expired;
                }
                (
                    s.current_round,
                    s.total_rounds,
                    s.expires_at,
                    s.state,
                    s.payload_digest.clone(),
                )
            };
            if now >= expires_at || state == SessionState::Expired {
                return Err(SignerError::SessionExpired);
            }
            if state != SessionState::Challenging && state != SessionState::Pending {
                return Err(SignerError::SessionFailed);
            }
            if payload.round != current_round {
                return Err(SignerError::InvalidPayload(format!(
                    "Out of order round response: expected {}, got {}",
                    current_round, payload.round
                )));
            }
            if current_round < total_rounds {
                lock.throttle_ssh
                    .record_round_advance(&payload.session_id, current_round);
                let next_round = current_round + 1;
                let next_legend = generate_1p_star_legend(&mut lock.enclave.trng);
                let next_chal_num = lock.enclave.trng.next_u32_hardware();
                let next_chal_id = format!("chal-{next_chal_num:08x}");
                let remaining = expires_at.saturating_sub(now);
                let dummy_target = *lock.password.first().unwrap_or(&DEFAULT_SECRET_CHAR);
                let (mut next_data, _) = generate_multip_challenge_with_decoy(
                    &payload.session_id,
                    &next_chal_id,
                    &payload_digest,
                    &fingerprint,
                    remaining,
                    dummy_target,
                    false,
                    next_round,
                    total_rounds,
                    &next_legend,
                    &mut lock.enclave.trng,
                );
                if lock.onboarded {
                    next_data.legend.clear();
                    next_data.colors = default_color_hex_map();
                } else {
                    next_data.colors.extend(lock.palette_colors.clone());
                }
                if let Some(s) = lock.shadow_sessions.get_mut(idx) {
                    s.current_round = next_round;
                    s.challenge_data = next_data;
                    s.state = SessionState::Challenging;
                }
                return Ok(SubmitResponseResult {
                    session_id: payload.session_id.clone(),
                    status: SessionState::Challenging,
                    message: format!(
                        "Round {} recorded. Proceeding to round {} of {}.",
                        current_round, next_round, total_rounds
                    ),
                    code: None,
                    admin_token: None,
                });
            } else {
                // Final round of shadow session: fail uniformly without disclosing whether PIN or visual move failed
                let max_esc = lock.max_ssh_escalation();
                let _ = lock.throttle_ssh.record_failure_with_cap(max_esc);
                if let Some(s) = lock.shadow_sessions.get_mut(idx) {
                    s.state = SessionState::Failed;
                }
                lock.record_event(
                    "shadow-pin",
                    "[APPLICATION EVENT]",
                    "AUTH_FAILED",
                    "Authentication failed after constant-shape shadow challenge",
                    None,
                );
                return Ok(SubmitResponseResult {
                    session_id: payload.session_id.clone(),
                    status: SessionState::Failed,
                    message: "Authentication failed.".to_string(),
                    code: Some(AUTH_FAILED_CODE.to_string()),
                    admin_token: None,
                });
            }
        }

        // 2. Validate real session existence and non-terminal state
        let (
            expected_answer,
            sess_id,
            purpose,
            current_round,
            total_rounds,
            correlation_id,
            all_rounds_valid,
        ) = {
            let session = lock
                .active_session
                .as_mut()
                .ok_or_else(|| SignerError::InvalidSession(payload.session_id.clone()))?;

            if session.session_id != payload.session_id {
                return Err(SignerError::InvalidSession(payload.session_id.clone()));
            }

            if now >= session.expires_at {
                let was_challenging = session.state == SessionState::Challenging;
                let cid = session.correlation_id.clone();
                let purpose = session.purpose;
                session.state = SessionState::Expired;
                if was_challenging {
                    lock.record_bruteforce_failure(
                        &cid,
                        purpose,
                        "Challenge request timed out during round submission",
                    );
                }
                return Err(SignerError::SessionExpired);
            }

            if session.state == SessionState::Authorized {
                return Ok(SubmitResponseResult {
                    session_id: session.session_id.clone(),
                    status: SessionState::Authorized,
                    message: "Session is already authorized".to_string(),
                    code: None,
                    admin_token: None,
                });
            }

            if session.state != SessionState::Pending && session.state != SessionState::Challenging
            {
                return Err(SignerError::InvalidSession(format!(
                    "Session is in terminal state {:?}",
                    session.state
                )));
            }

            if payload.round != session.current_round {
                return Err(SignerError::InvalidPayload(format!(
                    "Out of order round response: expected {}, got {}",
                    session.current_round, payload.round
                )));
            }

            (
                session.expected_answer.clone(),
                session.session_id.clone(),
                session.purpose,
                session.current_round,
                session.total_rounds,
                session.correlation_id.clone(),
                session.all_rounds_valid,
            )
        };

        if current_round < total_rounds {
            // Superposition / entangled rounds: evaluate in constant time without
            // disclosing whether this round succeeded or failed until the final round.
            let round_valid = verify_1p_response(&expected_answer, &payload.response);
            match purpose {
                SessionPurpose::AdminAccess => {
                    lock.throttle_admin
                        .record_round_advance(&sess_id, current_round);
                }
                SessionPurpose::SshSigning => {
                    lock.throttle_ssh
                        .record_round_advance(&sess_id, current_round);
                }
            }
            let next_round = current_round + 1;
            let (next_spec, updated_skips, remaining_timeout, payload_digest) = {
                let s = lock.active_session.as_mut().unwrap();
                s.all_rounds_valid &= round_valid;
                if expected_answer == "S" {
                    s.skip_rounds_count = s.skip_rounds_count.saturating_add(1);
                }
                let spec = s
                    .round_schedule
                    .get((next_round - 1) as usize)
                    .copied()
                    .unwrap_or(RoundSpec {
                        target_char: get_cyclic_target_char(&s.password, next_round),
                        is_decoy: false,
                    });
                (
                    spec,
                    s.skip_rounds_count,
                    s.expires_at.saturating_sub(now),
                    s.payload_digest.clone(),
                )
            };
            let next_chal_num = lock.enclave.trng.next_u32_hardware();
            let next_chal_id = format!("chal-{next_chal_num:08x}");

            let (mut next_data, next_answer) = lock.generate_guarded_1p_star_round(
                &sess_id,
                &next_chal_id,
                &payload_digest,
                &fingerprint,
                remaining_timeout,
                next_spec,
                next_round,
                total_rounds,
                updated_skips,
            );
            next_data.correlation_id = Some(correlation_id.clone());

            lock.record_event(
                &correlation_id,
                "[APPLICATION EVENT]",
                "CHALLENGE_ROUND",
                &format!(
                    "Round {} response recorded. Advancing to round {} of {} (legend rotated).",
                    current_round, next_round, total_rounds
                ),
                None,
            );

            let session = lock.active_session.as_mut().unwrap();
            session.current_round = next_round;
            session.challenge_id = next_chal_id;
            session.expected_answer = next_answer;
            session.challenge_data = next_data;
            session.state = SessionState::Challenging;

            Ok(SubmitResponseResult {
                session_id: sess_id,
                status: SessionState::Challenging,
                message: format!(
                    "Round {} recorded. Proceeding to round {} of {}.",
                    current_round, next_round, total_rounds
                ),
                code: None,
                admin_token: None,
            })
        } else {
            // Final round: collapse entangled superposition + combined dual-factor verification (FR-06..FR-11)
            let outcome = verify_combined_factors(
                &expected_answer,
                &payload.response,
                totp_seed.as_deref(),
                payload.totp.as_deref(),
                now,
                &lock.replay_state,
            );

            match (all_rounds_valid, outcome) {
                (true, CombinedVerificationOutcome::Success { step }) => {
                    if let Some(s) = step {
                        let _ = lock.replay_state.record_consumed(s);
                    }
                    match purpose {
                        SessionPurpose::AdminAccess => lock.throttle_admin.record_success(),
                        SessionPurpose::SshSigning => lock.throttle_ssh.record_success(),
                    }
                    let ssh_recent_after = lock.throttle_ssh.recent_failures();
                    let eff_rounds = if let Some(custom) = lock.custom_rounds {
                        custom.saturating_add(ssh_recent_after).clamp(1, 30)
                    } else {
                        lock.ssh_profile
                            .compute_rounds(lock.password.len(), ssh_recent_after)
                    };
                    let _ = lock
                        .replay_state
                        .record_auth_attempt(now, true, eff_rounds, false);
                    if let Some(session) = lock.active_session.as_mut() {
                        session.state = SessionState::Authorized;
                    }

                    lock.record_event(
                        &correlation_id,
                        "[APPLICATION EVENT]",
                        "CHALLENGE_VERIFY",
                        "All 1P* challenge rounds verified. Signing authorized.",
                        None,
                    );
                    lock.record_event(
                        &correlation_id,
                        "[SIMULATED HARDWARE EVENT]",
                        "DUAL_FACTOR_CHECK",
                        "Dual-factor verification succeeded on-chip",
                        None,
                    );

                    match purpose {
                        SessionPurpose::SshSigning => Ok(SubmitResponseResult {
                            session_id: sess_id,
                            status: SessionState::Authorized,
                            message: "All challenge rounds verified. Signing authorized."
                                .to_string(),
                            code: None,
                            admin_token: None,
                        }),
                        SessionPurpose::AdminAccess => {
                            let admin_rec = lock.admin_manager.create_session(now, 900);
                            Ok(SubmitResponseResult {
                                session_id: sess_id,
                                status: SessionState::Authorized,
                                message: "Admin authentication succeeded.".to_string(),
                                code: None,
                                admin_token: Some(admin_rec.token),
                            })
                        }
                    }
                }
                _ => {
                    lock.record_bruteforce_failure(
                        &correlation_id,
                        purpose,
                        "Authentication failed: incorrect challenge response or TOTP token",
                    );
                    if let Some(session) = lock.active_session.as_mut() {
                        session.state = SessionState::Failed;
                    }
                    Ok(SubmitResponseResult {
                        session_id: sess_id,
                        status: SessionState::Failed,
                        message: "Authentication failed.".to_string(),
                        code: Some(AUTH_FAILED_CODE.to_string()),
                        admin_token: None,
                    })
                }
            }
        }
    }

    /// Checks the status of an ongoing session.
    pub fn get_session_status(
        &self,
        session_id: &str,
    ) -> Result<SessionStatusResponse, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        if lock.keys.is_empty() {
            return Err(SignerError::NoIdentity);
        }

        let now = current_timestamp_secs();
        let shadow_snap = if let Some(shadow) = lock
            .shadow_sessions
            .iter_mut()
            .find(|s| s.session_id == session_id)
        {
            if now >= shadow.expires_at && shadow.state != SessionState::Failed {
                shadow.state = SessionState::Expired;
            }
            Some((
                shadow.session_id.clone(),
                shadow.state,
                shadow.payload_digest.clone(),
                shadow.created_at,
                shadow.expires_at,
            ))
        } else {
            None
        };
        if let Some((sess_id, state, payload_digest, created_at, expires_at)) = shadow_snap {
            let key_fp = lock
                .keys
                .get(lock.active_key_index)
                .map(|k| k.pubkey_info.fingerprint.clone());
            return Ok(SessionStatusResponse {
                session_id: sess_id,
                state,
                payload_digest,
                created_at,
                expires_at,
                message: format!("Session status: {:?}", state),
                purpose: SessionPurpose::SshSigning,
                key_fingerprint: key_fp,
                correlation_id: None,
            });
        }

        let (sess_id, state, payload_digest, created_at, expires_at, purpose, correlation_id) = {
            let session = lock
                .active_session
                .as_mut()
                .ok_or_else(|| SignerError::InvalidSession(session_id.to_string()))?;

            if !session_id.is_empty() && session.session_id != session_id {
                return Err(SignerError::InvalidSession(session_id.to_string()));
            }

            if now >= session.expires_at
                && session.state != SessionState::Completed
                && session.state != SessionState::Failed
                && session.state != SessionState::Cancelled
            {
                session.state = SessionState::Expired;
            }

            (
                session.session_id.clone(),
                session.state,
                session.payload_digest.clone(),
                session.created_at,
                session.expires_at,
                session.purpose,
                session.correlation_id.clone(),
            )
        };

        let key_fp = lock
            .keys
            .get(lock.active_key_index)
            .map(|k| k.pubkey_info.fingerprint.clone());

        Ok(SessionStatusResponse {
            session_id: sess_id,
            state,
            payload_digest,
            created_at,
            expires_at,
            message: format!("Session status: {:?}", state),
            purpose,
            key_fingerprint: key_fp,
            correlation_id: Some(correlation_id),
        })
    }

    /// Cancels a pending or active session.
    pub fn cancel_request(&self, session_id: &str) -> Result<SessionStatusResponse, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        let (
            sess_id,
            state,
            payload_digest,
            created_at,
            expires_at,
            purpose,
            correlation_id,
            device_code,
            was_challenging,
        ) = {
            let session = lock
                .active_session
                .as_mut()
                .ok_or_else(|| SignerError::InvalidSession(session_id.to_string()))?;

            if !session_id.is_empty() && session.session_id != session_id {
                return Err(SignerError::InvalidSession(session_id.to_string()));
            }

            let was_challenging = session.state == SessionState::Challenging;
            if session.state != SessionState::Completed {
                session.state = SessionState::Cancelled;
            }

            (
                session.session_id.clone(),
                session.state,
                session.payload_digest.clone(),
                session.created_at,
                session.expires_at,
                session.purpose,
                session.correlation_id.clone(),
                session.device_code.clone(),
                was_challenging,
            )
        };

        lock.enclave
            .owc
            .consume_token(&format!("devcode:{device_code}"));

        if was_challenging && !lock.throttle_ssh.is_zero_interval() {
            let now = current_timestamp_secs();
            while lock
                .challenging_cancel_timestamps
                .front()
                .is_some_and(|&ts| now.saturating_sub(ts) >= CHALLENGE_REQUEST_WINDOW_SECS)
            {
                lock.challenging_cancel_timestamps.pop_front();
            }
            lock.challenging_cancel_timestamps.push_back(now);
            if lock.challenging_cancel_timestamps.len() > MAX_CHALLENGING_CANCELS_BEFORE_ESCALATION
            {
                lock.record_bruteforce_failure(
                    &correlation_id,
                    purpose,
                    "Repeated cancellation of active 1P* challenge",
                );
            }
        }

        let key_fp = lock
            .keys
            .get(lock.active_key_index)
            .map(|k| k.pubkey_info.fingerprint.clone());

        lock.record_event(
            &correlation_id,
            "[APPLICATION EVENT]",
            "SESSION_CANCELLED",
            "Session has been cancelled by caller",
            None,
        );

        Ok(SessionStatusResponse {
            session_id: sess_id,
            state,
            payload_digest,
            created_at,
            expires_at,
            message: "Session has been cancelled by caller".to_string(),
            purpose,
            key_fingerprint: key_fp,
            correlation_id: Some(correlation_id),
        })
    }

    /// Signs an arbitrary challenge/payload using the active identity.
    /// In v0.2:
    /// - If `require_authorization == true`, requires an `Authorized` session matching `sha256(payload)`.
    /// - Consumes authorization atomically upon signing (`Authorized` -> `Signing` -> `Completed`).
    /// - Single-use only! Replay returns `AuthorizationConsumed`.
    pub fn sign(&self, payload: &[u8]) -> Result<SignResponsePayload, SignerError> {
        self.sign_with_key(payload, None)
    }

    /// Signs an arbitrary challenge/payload using a specified identity (or active key if None).
    pub fn sign_with_key(
        &self,
        payload: &[u8],
        key_fingerprint: Option<&str>,
    ) -> Result<SignResponsePayload, SignerError> {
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

        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        if lock.enclave.tamper.is_tampered() {
            return Err(SignerError::HardwareTamperDetected(
                "hardware tamper active: signing rejected and keys zeroized".to_string(),
            ));
        }

        if lock.keys.is_empty() {
            return Err(SignerError::NoIdentity);
        }

        let now = current_timestamp_secs();

        // Enforce challenge authorization unless explicit bypass is active
        if lock.require_authorization {
            let digest = hex::encode(Sha256::digest(payload));

            let session = lock
                .active_session
                .as_mut()
                .ok_or(SignerError::AuthorizationRequired)?;

            if now >= session.expires_at {
                let was_challenging = session.state == SessionState::Challenging;
                let cid = session.correlation_id.clone();
                let purpose = session.purpose;
                session.state = SessionState::Expired;
                if was_challenging {
                    lock.record_bruteforce_failure(
                        &cid,
                        purpose,
                        "Challenge request timed out during round submission",
                    );
                }
                return Err(SignerError::SessionExpired);
            }

            match session.state {
                SessionState::Authorized => {
                    if session.purpose != SessionPurpose::SshSigning {
                        return Err(SignerError::SessionPurposeMismatch);
                    }
                    if session.payload_digest != digest {
                        return Err(SignerError::PayloadMismatch);
                    }
                    // Transition atomically to Completed to prevent replay
                    session.state = SessionState::Completed;
                }
                SessionState::Completed => return Err(SignerError::AuthorizationConsumed),
                SessionState::Failed => return Err(SignerError::SessionFailed),
                SessionState::Expired => return Err(SignerError::SessionExpired),
                SessionState::Cancelled => return Err(SignerError::SessionCancelled),
                _ => return Err(SignerError::AuthorizationRequired),
            }
        }

        let corr_id = lock
            .active_session
            .as_ref()
            .map(|s| s.correlation_id.clone())
            .unwrap_or_else(|| "req-direct".to_string());

        // Execute Dabao silicon DPA power side-channel mitigation
        lock.enclave.rram.execute_dpa_chaff_pass(&lock.enclave.trng);
        lock.record_event(
            &corr_id,
            "[SIMULATED HARDWARE EVENT]",
            "DPA_CHAFF",
            "Executed RRAM chaff noise pass to prevent DPA side-channel leakage",
            None,
        );
        // Burn step in Dabao hardware monotonic one-way counter
        let owc_val = lock.enclave.owc.inc();
        lock.record_event(
            &corr_id,
            "[SIMULATED HARDWARE EVENT]",
            "OWC_INCREMENT",
            &format!("Hardware monotonic counter incremented to {owc_val}"),
            None,
        );

        let key_pub_raw = {
            let key = if let Some(fp) = key_fingerprint {
                lock.keys
                    .iter()
                    .find(|k| k.pubkey_info.fingerprint == fp)
                    .ok_or_else(|| SignerError::KeyNotFound(fp.to_string()))?
            } else {
                lock.keys
                    .get(lock.active_key_index)
                    .ok_or(SignerError::NoIdentity)?
            };
            key.pubkey_info.public_key_raw.clone()
        };

        let sig_bytes: [u8; 64] = if lock
            .hardware_pubkey_raw
            .map(|pk| pk.as_slice() == key_pub_raw.as_slice())
            .unwrap_or(false)
        {
            return Err(SignerError::Internal(
                "Physical Baochip / BLE hardware identity signs exclusively via on-chip 1P* HMBL dispatch"
                    .to_string(),
            ));
        } else {
            let key = if let Some(fp) = key_fingerprint {
                lock.keys
                    .iter()
                    .find(|k| k.pubkey_info.fingerprint == fp)
                    .ok_or_else(|| SignerError::KeyNotFound(fp.to_string()))?
            } else {
                lock.keys
                    .get(lock.active_key_index)
                    .ok_or(SignerError::NoIdentity)?
            };
            let sig = key.signing_key.sign(payload);
            lock.record_event(
                &corr_id,
                "[APPLICATION EVENT]",
                "SIGNATURE_GENERATED",
                "Ed25519 signature generated in Dabao secure enclave",
                Some(&format!("algorithm={}", SSH_KEY_TYPE)),
            );
            sig.to_bytes()
        };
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
    /// When physical Baochip Dabao USB-C hardware is attached, forwards the HMBL request
    /// directly onto silicon so 1P* challenge generation, superposition, and signing all
    /// execute inside Baochip Xous OS.
    pub fn dispatch(&self, request: &Request) -> Response {
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "xous")))]
        {
            let hw_opt = self.inner.lock().ok().and_then(|l| l.hardware.clone());
            if let Some(hw) = hw_opt {
                return match hw.dispatch_hmbl(request) {
                    Ok(resp) => resp,
                    Err(e) => Response::error(request.req_id, &e),
                };
            }
        }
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
                    Ok(req) => {
                        match self.sign_with_key(&req.data, req.key_fingerprint.as_deref()) {
                            Ok(resp) => {
                                let payload = serde_json::to_vec(&resp).unwrap_or_default();
                                Response::ok(request.req_id, payload).unwrap_or_else(|e| {
                                    Response::error(request.req_id, &e.to_string())
                                })
                            }
                            Err(e) => Response::error(request.req_id, &e.to_string()),
                        }
                    }
                    Err(e) => {
                        Response::error(request.req_id, &format!("Invalid sign request json: {e}"))
                    }
                }
            }
            Opcode::BeginSigningRequest => {
                let req_payload: Result<BeginSigningRequestPayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(req) => match self.begin_signing_request(&req) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid begin signing request json: {e}"),
                    ),
                }
            }
            Opcode::GetChallenge => {
                let req_payload: Result<GetChallengePayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(req) => match self.get_challenge(&req.session_id) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid get challenge request json: {e}"),
                    ),
                }
            }
            Opcode::SubmitResponse => {
                let req_payload: Result<SubmitResponsePayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(req) => match self.submit_response(&req) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid submit response request json: {e}"),
                    ),
                }
            }
            Opcode::GetSessionStatus => {
                let req_payload: Result<SessionStatusPayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(req) => match self.get_session_status(&req.session_id) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid get session status request json: {e}"),
                    ),
                }
            }
            Opcode::CancelRequest => {
                let req_payload: Result<CancelRequestPayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(req) => match self.cancel_request(&req.session_id) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid cancel request json: {e}"),
                    ),
                }
            }
            Opcode::BeginAdminSession => {
                let req_payload: Result<BeginAdminSessionPayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(req) => match self.begin_admin_session(req.timeout_secs) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid begin admin session json: {e}"),
                    ),
                }
            }
            Opcode::ValidateAdminSession => {
                let req_payload: Result<ValidateAdminSessionPayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(req) => {
                        let resp = self.validate_admin_session(&req.token);
                        let payload = serde_json::to_vec(&resp).unwrap_or_default();
                        Response::ok(request.req_id, payload)
                            .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                    }
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid validate admin session json: {e}"),
                    ),
                }
            }
            Opcode::AdminLogout => {
                let req_payload: Result<AdminLogoutPayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(req) => {
                        let resp = self.admin_logout(&req.token);
                        let payload = serde_json::to_vec(&resp).unwrap_or_default();
                        Response::ok(request.req_id, payload)
                            .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                    }
                    Err(e) => {
                        Response::error(request.req_id, &format!("Invalid admin logout json: {e}"))
                    }
                }
            }
            Opcode::ListKeys => match self.list_keys() {
                Ok(resp) => {
                    let payload = serde_json::to_vec(&resp).unwrap_or_default();
                    Response::ok(request.req_id, payload)
                        .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                }
                Err(e) => Response::error(request.req_id, &e.to_string()),
            },
            Opcode::GenerateKey => {
                let req_payload: Result<GenerateKeyPayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(req) => match self.generate_key(&req.comment) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid generate key request json: {e}"),
                    ),
                }
            }
            Opcode::SetActiveKey => {
                let req_payload: Result<SetActiveKeyPayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(req) => match self.set_active_key(&req.fingerprint) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid set active key request json: {e}"),
                    ),
                }
            }
            Opcode::DeleteKey => {
                let req_payload: Result<DeleteKeyPayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(req) => match self.delete_key(&req.fingerprint) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid delete key request json: {e}"),
                    ),
                }
            }
            Opcode::GetDabaoTelemetry => {
                let telem = self.dabao_telemetry();
                let payload = serde_json::to_vec(&telem).unwrap_or_default();
                Response::ok(request.req_id, payload)
                    .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
            }
            Opcode::TriggerTamper => {
                let req_payload: Result<TriggerTamperPayload, _> =
                    serde_json::from_slice(&request.payload);
                let reason = req_payload
                    .map(|r| r.reason)
                    .unwrap_or_else(|_| "manual tamper simulation".to_string());
                self.trigger_hardware_tamper(&reason);
                let resp = TriggerTamperResponse {
                    tampered: true,
                    message: format!(
                        "Hardware tamper simulated: {reason}. Enclave zeroized and locked down."
                    ),
                };
                let payload = serde_json::to_vec(&resp).unwrap_or_default();
                Response::ok(request.req_id, payload)
                    .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
            }
            Opcode::ResetEnclave => match self.reset_enclave() {
                Ok(resp) => {
                    let payload = serde_json::to_vec(&resp).unwrap_or_default();
                    Response::ok(request.req_id, payload)
                        .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                }
                Err(e) => Response::error(request.req_id, &e.to_string()),
            },
            Opcode::GetEventLog => {
                let req_payload: Result<GetEventLogPayload, _> =
                    serde_json::from_slice(&request.payload);
                let (cid, limit) = match req_payload {
                    Ok(p) => (p.correlation_id, p.limit),
                    Err(_) => (None, None),
                };
                let resp = self.get_event_log(cid.as_deref(), limit);
                let payload = serde_json::to_vec(&resp).unwrap_or_default();
                Response::ok(request.req_id, payload)
                    .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
            }
            Opcode::SimulateRollback => {
                let req_payload: Result<SimulateRollbackPayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(p) => match self.simulate_rollback(p.target_counter) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid simulate rollback json: {e}"),
                    ),
                }
            }
            Opcode::ClaimDeviceCode => {
                let req_payload: Result<ClaimDeviceCodePayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(p) => match self.claim_device_code(&p.code) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid claim device code json: {e}"),
                    ),
                }
            }
            Opcode::GetAuthPolicy => {
                let info = self.get_auth_policy();
                let payload = serde_json::to_vec(&info).unwrap_or_default();
                Response::ok(request.req_id, payload)
                    .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
            }
            Opcode::UpdateAuthPolicy => {
                let req_payload: Result<UpdateAuthPolicyPayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(p) => match self.update_auth_policy(&p) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid update auth policy json: {e}"),
                    ),
                }
            }
            Opcode::CompleteOnboarding => {
                let req_payload: Result<CompleteOnboardingPayload, _> =
                    serde_json::from_slice(&request.payload);
                match req_payload {
                    Ok(p) => match self.complete_onboarding(&p) {
                        Ok(resp) => {
                            let payload = serde_json::to_vec(&resp).unwrap_or_default();
                            Response::ok(request.req_id, payload)
                                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
                        }
                        Err(e) => Response::error(request.req_id, &e.to_string()),
                    },
                    Err(e) => Response::error(
                        request.req_id,
                        &format!("Invalid onboarding request json: {e}"),
                    ),
                }
            }
            Opcode::GetActivityStats => {
                let resp = self.get_activity_stats();
                let payload = serde_json::to_vec(&resp).unwrap_or_default();
                Response::ok(request.req_id, payload)
                    .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string()))
            }
            Opcode::UnlockVault => Response::ok(request.req_id, br#"{"unlocked":true}"#.to_vec())
                .unwrap_or_else(|e| Response::error(request.req_id, &e.to_string())),
        }
    }

    fn build_auth_policy_info(lock: &mut SignerInner) -> AuthPolicyInfo {
        let pw_len = lock.password.len();
        let ssh_recent = lock.throttle_ssh.recent_failures();
        let admin_recent = lock.throttle_admin.recent_failures();
        let ssh_lockout = lock.throttle_ssh.lockout_remaining_secs();
        let admin_lockout = lock.throttle_admin.lockout_remaining_secs();
        let ssh_effective = if let Some(custom) = lock.custom_rounds {
            custom.saturating_add(ssh_recent).clamp(1, 30)
        } else {
            lock.ssh_profile.compute_rounds(pw_len, ssh_recent)
        };
        let admin_effective = lock.admin_profile.compute_rounds(pw_len, admin_recent);
        AuthPolicyInfo {
            protocol: "1P*".to_string(),
            legend_rotation: if lock.onboarded {
                "enclave-sealed".to_string()
            } else {
                "per-round-trng".to_string()
            },
            ssh_min_rounds: lock.ssh_profile.min_rounds,
            admin_min_rounds: lock.admin_profile.min_rounds,
            ssh_recent_failures: ssh_recent,
            admin_recent_failures: admin_recent,
            ssh_effective_rounds: ssh_effective,
            admin_effective_rounds: admin_effective,
            ssh_lockout_remaining_secs: ssh_lockout,
            admin_lockout_remaining_secs: admin_lockout,
            decoy_rounds_enabled: lock.decoy_rounds_enabled,
            password_configured: !lock.password.is_empty(),
            onboarded: lock.onboarded,
            palette_colors: None,
            round_timeout_secs: lock.round_timeout_secs,
            cvd_safe: lock.cvd_safe,
        }
    }

    /// Returns the non-secret 1P* adaptive difficulty and throttle posture.
    pub fn get_auth_policy(&self) -> AuthPolicyInfo {
        if let Ok(mut lock) = self.inner.lock() {
            Self::build_auth_policy_info(&mut lock)
        } else {
            AuthPolicyInfo {
                protocol: "1P*".to_string(),
                legend_rotation: "per-round-trng".to_string(),
                ssh_min_rounds: DifficultyProfile::SSH_SIGNING.min_rounds,
                admin_min_rounds: DifficultyProfile::ADMIN_CONFIG.min_rounds,
                ssh_recent_failures: 0,
                admin_recent_failures: 0,
                ssh_effective_rounds: DifficultyProfile::SSH_SIGNING.min_rounds,
                admin_effective_rounds: DifficultyProfile::ADMIN_CONFIG.min_rounds,
                ssh_lockout_remaining_secs: 0,
                admin_lockout_remaining_secs: 0,
                decoy_rounds_enabled: true,
                password_configured: false,
                onboarded: false,
                palette_colors: None,
                round_timeout_secs: 60,
                cvd_safe: false,
            }
        }
    }

    /// Updates 1P* difficulty and password configuration; strictly requires a valid admin token.
    pub fn update_auth_policy(
        &self,
        req: &UpdateAuthPolicyPayload,
    ) -> Result<AuthPolicyInfo, SignerError> {
        let now = current_timestamp_secs();
        {
            let mut lock = self
                .inner
                .lock()
                .map_err(|e| SignerError::Internal(e.to_string()))?;

            if lock.enclave.tamper.is_tampered() {
                return Err(SignerError::HardwareTamperDetected(
                    "hardware tamper active: policy update rejected".to_string(),
                ));
            }

            if lock.admin_manager.validate_token(&req.token, now).is_none() {
                return Err(SignerError::InvalidAdminToken);
            }

            if let Some(ssh_min) = req.ssh_min_rounds {
                lock.ssh_profile.min_rounds = ssh_min.clamp(1, 30);
                lock.custom_rounds = None;
            }
            if let Some(admin_min) = req.admin_min_rounds {
                lock.admin_profile.min_rounds = admin_min.clamp(3, 30);
            }
            if let Some(timeout_s) = req.round_timeout_secs {
                lock.round_timeout_secs = timeout_s.clamp(10, 60);
            }
            if let Some(cvd) = req.cvd_safe {
                lock.cvd_safe = cvd;
            }
            if let Some(decoys) = req.decoy_rounds_enabled {
                lock.decoy_rounds_enabled = decoys;
            }
            if let Some(ref pw) = req.new_password {
                let chars: Vec<char> = pw.chars().collect();
                if chars.is_empty() || chars.len() > 64 {
                    return Err(SignerError::InvalidPayload(
                        "1P* password length must be between 1 and 64 characters".to_string(),
                    ));
                }
                lock.password = chars;
            }

            if let Some(ref palette) = req.palette_colors {
                let merged = merge_palette_colors(&lock.palette_colors, palette)
                    .map_err(SignerError::InvalidPayload)?;
                lock.palette_colors = merged;
            }

            let details = format!(
                "ssh_min_rounds={}, admin_min_rounds={}, decoys={}",
                lock.ssh_profile.min_rounds,
                lock.admin_profile.min_rounds,
                lock.decoy_rounds_enabled
            );
            lock.record_event(
                "admin-policy",
                "[APPLICATION EVENT]",
                "AUTH_POLICY_UPDATED",
                "1P* protocol difficulty / credential configuration updated by authorized admin",
                Some(&details),
            );
        }

        Ok(self.get_auth_policy())
    }

    /// Executes one-time enterprise hardware onboarding: binds the 1P* secret password,
    /// accessible color palette, round policy, and a single immutable on-chip Ed25519 SSH key,
    /// then seals onboarding fail-closed until a factory `ResetEnclave`.
    pub fn complete_onboarding(
        &self,
        req: &CompleteOnboardingPayload,
    ) -> Result<CompleteOnboardingResponse, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;

        if lock.enclave.tamper.is_tampered() {
            return Err(SignerError::HardwareTamperDetected(
                "hardware tamper active: onboarding rejected".to_string(),
            ));
        }

        if lock.onboarded {
            return Err(SignerError::NotPermitted);
        }

        let chars: Vec<char> = req.password.chars().collect();
        if chars.is_empty() || chars.len() > 64 {
            return Err(SignerError::InvalidPayload(
                "1P* password length must be between 1 and 64 characters".to_string(),
            ));
        }

        if let Some(ref palette) = req.palette_colors {
            let merged = merge_palette_colors(&lock.palette_colors, palette)
                .map_err(SignerError::InvalidPayload)?;
            lock.palette_colors = merged;
        }

        if let Some(ref user_legend) = req.legend {
            let validated =
                validate_user_legend(user_legend).map_err(SignerError::InvalidPayload)?;
            lock.direction_legend = validated;
        }

        lock.password = chars;
        if let Some(ssh_min) = req.ssh_min_rounds {
            lock.ssh_profile.min_rounds = ssh_min.clamp(1, 30);
            lock.custom_rounds = None;
        }
        if let Some(timeout_s) = req.round_timeout_secs {
            lock.round_timeout_secs = timeout_s.clamp(10, 60);
        }
        if let Some(decoys) = req.decoy_rounds_enabled {
            lock.decoy_rounds_enabled = decoys;
        }
        if let Some(cvd) = req.cvd_safe {
            lock.cvd_safe = cvd;
        }

        // Enterprise single-key model: mint one immutable hardware Ed25519 key in RRAM.
        lock.enclave.rram.execute_dpa_chaff_pass(&lock.enclave.trng);
        let comment = req
            .key_comment
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("enterprise@humbled-chip");
        let signing_key = SigningKey::generate(&mut lock.enclave.trng);
        let managed = Self::create_managed_key(signing_key, comment, true);
        let pubkey = managed.pubkey_info.clone();
        lock.keys = vec![managed];
        lock.active_key_index = 0;
        lock.onboarded = true;

        let onboard_details = format!(
            "fingerprint={}, ssh_min_rounds={}",
            pubkey.fingerprint, lock.ssh_profile.min_rounds
        );
        lock.record_event(
            "onboarding",
            "[APPLICATION EVENT]",
            "ONBOARDING_SEALED",
            "One-time hardware onboarding completed and sealed with single Ed25519 identity",
            Some(&onboard_details),
        );

        let policy = Self::build_auth_policy_info(&mut lock);
        Ok(CompleteOnboardingResponse {
            onboarded: true,
            public_key: pubkey,
            policy,
            message: "Hardware onboarded & sealed with single immutable Ed25519 identity."
                .to_string(),
        })
    }

    /// Retrieves live Dabao hardware telemetry snapshot.
    pub fn dabao_telemetry(&self) -> DabaoSiliconTelemetry {
        if let Ok(lock) = self.inner.lock() {
            #[cfg(all(not(target_arch = "wasm32"), not(target_os = "xous")))]
            if let Some(ref hw) = lock.hardware {
                let port = hw.port_path().to_string();
                if let Ok(info) = hw.query_info() {
                    lock.enclave.owc.reset(info.owc);
                    if info.tampered {
                        lock.enclave
                            .tamper
                            .trigger_tamper("Hardware reported tampered state");
                    }
                    let mut telem = lock.enclave.telemetry();
                    telem.silicon_target = format!("Baochip-1x (Physical Silicon: {})", port);
                    telem.hardware_enclave_active = true;
                    return telem;
                }
            }
            lock.enclave.telemetry()
        } else {
            DabaoEnclave::new().telemetry()
        }
    }

    /// Simulates hardware tamper (active mesh breach, glitch attack) triggering instant zeroization.
    pub fn trigger_hardware_tamper(&self, reason: &str) {
        if let Ok(mut lock) = self.inner.lock() {
            #[cfg(all(not(target_arch = "wasm32"), not(target_os = "xous")))]
            if let Some(ref hw) = lock.hardware {
                let _ = hw.trigger_tamper();
            }
            lock.enclave.tamper.trigger_tamper(reason);
            // Zeroize private key material and active sessions
            lock.keys.clear();
            lock.active_session = None;
            lock.record_event(
                "tamper-alert",
                "[SIMULATED HARDWARE EVENT]",
                "TAMPER_LATCH",
                &format!("Hardware tamper triggered: {reason}"),
                Some("Silicon security mesh breach detected. All keys zeroized and enclave locked down."),
            );
        }
    }

    /// Checks if the Dabao hardware enclave is currently in a tampered lockdown state.
    pub fn is_hardware_tampered(&self) -> bool {
        if let Ok(lock) = self.inner.lock() {
            lock.enclave.tamper.is_tampered()
        } else {
            true
        }
    }

    /// Resets the enclave and reprovisions back to baseline factory state.
    pub fn reset_enclave(&self) -> Result<ResetEnclaveResponse, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "xous")))]
        let had_hardware = if let Some(ref hw) = lock.hardware {
            let _ = hw.reset_enclave();
            if let Ok(info) = hw.query_info() {
                lock.hardware_pubkey_raw = Some(info.public_key);
                if let Ok(verifying_key) = VerifyingKey::from_bytes(&info.public_key) {
                    let raw_bytes = verifying_key.to_bytes();
                    let ssh_wire_blob = encode_ed25519_public_wire(&raw_bytes);
                    let fingerprint = calculate_fingerprint(&ssh_wire_blob);
                    let comment = "dabao@humbled-chip";
                    let authorized_keys_line = format!(
                        "{} {} {}",
                        SSH_KEY_TYPE,
                        base64_encode(&ssh_wire_blob),
                        comment
                    );
                    let pubkey_info = PublicKeyInfo {
                        algorithm: SSH_KEY_TYPE.to_string(),
                        public_key_raw: raw_bytes.to_vec(),
                        ssh_wire_blob,
                        authorized_keys_line,
                        fingerprint,
                    };
                    let dummy_sk = SigningKey::from_bytes(&[0u8; 32]);
                    let hw_managed = ManagedKey {
                        signing_key: dummy_sk,
                        verifying_key,
                        comment: comment.to_string(),
                        pubkey_info,
                        is_hardcoded: true,
                        created_at: current_timestamp_secs(),
                    };
                    lock.keys.clear();
                    lock.keys.push(hw_managed);
                }
            }
            true
        } else {
            false
        };
        #[cfg(any(target_arch = "wasm32", target_os = "xous"))]
        let had_hardware = false;

        if !had_hardware {
            lock.keys.clear();
            #[cfg(not(feature = "hardware"))]
            {
                let hardcoded = Self::create_managed_key(
                    SigningKey::from_bytes(&DABAO_STATIC_SEED),
                    "dabao@humbled-chip",
                    true,
                );
                lock.keys.push(hardcoded);
            }
        }
        lock.enclave.tamper.reset();
        lock.enclave.owc.reset(0);
        lock.active_key_index = 0;
        lock.active_session = None;
        lock.shadow_sessions.clear();
        lock.challenge_request_timestamps.clear();
        lock.challenging_cancel_timestamps.clear();
        lock.custom_rounds = None;
        lock.round_timeout_secs = 30;
        lock.onboarded = false;
        lock.direction_legend = default_direction_legend();
        lock.palette_colors = default_color_hex_map();
        lock.events.clear();
        lock.record_event(
            "sys-reset",
            "[SIMULATED HARDWARE EVENT]",
            "ENCLAVE_RESET",
            "Enclave reprovisioned to clean factory state",
            Some("Tamper latch cleared, OWC reset, primary identity re-instantiated."),
        );
        let active_fp = lock
            .keys
            .first()
            .map(|k| k.pubkey_info.fingerprint.clone())
            .unwrap_or_default();
        Ok(ResetEnclaveResponse {
            success: true,
            message: "Secure enclave successfully reset and reprovisioned".to_string(),
            active_key_fingerprint: active_fp,
            owc_counter: lock.enclave.owc.counter(),
            tampered: lock.enclave.tamper.is_tampered(),
        })
    }

    /// Simulates a monotonic counter rollback attack.
    pub fn simulate_rollback(
        &self,
        target_counter: u64,
    ) -> Result<SimulateRollbackResponse, SignerError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|e| SignerError::Internal(e.to_string()))?;
        let current = lock.enclave.owc.counter();
        let (rejected, message) = if target_counter < current {
            lock.record_event(
                "rollback-attack",
                "[SIMULATED HARDWARE EVENT]",
                "ROLLBACK_REJECTED",
                &format!(
                    "Monotonic counter rollback attempt rejected: target {target_counter} < current {current}"
                ),
                Some("Hardware OWC enforces strict monotonically increasing counters. Decrement is physically impossible in silicon."),
            );
            (
                true,
                format!(
                    "Hardware OWC rejected rollback: cannot set counter to {target_counter} when current is {current}"
                ),
            )
        } else {
            (
                false,
                format!("Counter target {target_counter} is not a rollback (current is {current})"),
            )
        };
        Ok(SimulateRollbackResponse {
            rejected,
            current_counter: lock.enclave.owc.counter(),
            attempted_counter: target_counter,
            message,
        })
    }

    /// Retrieves year-long authentication heatmap & difficulty escalation telemetry (read-only, no auth required).
    pub fn get_activity_stats(&self) -> ActivityStatsResponse {
        let mut lock = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let policy = Self::build_auth_policy_info(&mut lock);
        let days = lock.replay_state.activity_days();
        let difficulty_history = lock.replay_state.difficulty_history();
        let total_success_year = days.iter().map(|d| u64::from(d.success_count)).sum();
        let total_failed_year = days.iter().map(|d| u64::from(d.failed_count)).sum();
        ActivityStatsResponse {
            days,
            difficulty_history,
            total_success_year,
            total_failed_year,
            current_ssh_rounds: policy.ssh_effective_rounds,
            current_owc: lock.enclave.owc.get(),
            tampered: lock.enclave.tamper.is_tampered(),
        }
    }

    /// Retrieves correlated event log records with provenance tags.
    pub fn get_event_log(
        &self,
        correlation_id: Option<&str>,
        limit: Option<usize>,
    ) -> GetEventLogResponse {
        if let Ok(lock) = self.inner.lock() {
            let max = limit.unwrap_or(100);
            let filtered: Vec<EventRecord> = lock
                .events
                .iter()
                .filter(|e| {
                    if let Some(cid) = correlation_id {
                        if !cid.is_empty() && e.correlation_id != cid {
                            return false;
                        }
                    }
                    true
                })
                .rev()
                .take(max)
                .cloned()
                .collect();
            let mut chronological = filtered;
            chronological.reverse();
            GetEventLogResponse {
                events: chronological,
                total_count: lock.events.len(),
            }
        } else {
            GetEventLogResponse {
                events: Vec::new(),
                total_count: 0,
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
        let signer = SignerService::empty();
        assert_eq!(signer.get_public_key(), Err(SignerError::NoIdentity));
        assert_eq!(signer.sign(b"test"), Err(SignerError::NoIdentity));
    }

    #[test]
    fn test_default_hardcoded_key() {
        let signer = SignerService::new();
        let keys = signer.list_keys().unwrap();
        assert_eq!(keys.keys.len(), 1);
        assert!(keys.keys[0].is_hardcoded);
        assert!(keys.keys[0].is_active);
        assert_eq!(keys.keys[0].comment, "dabao@humbled-chip");
        assert_eq!(
            keys.keys[0].fingerprint,
            "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"
        );
        assert_eq!(
            keys.active_fingerprint,
            "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"
        );
    }

    #[test]
    fn test_cannot_delete_hardcoded_key() {
        let signer = SignerService::new();
        let res = signer.delete_key("SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U");
        assert_eq!(res, Err(SignerError::CannotDeleteHardcodedKey));
    }

    #[test]
    fn test_generate_multiple_keys_and_switching() {
        let signer = SignerService::new();
        let key2 = signer.generate_key("test-secondary@humbled").unwrap();
        assert!(!key2.key.is_hardcoded);
        assert!(!key2.key.is_active);
        assert_eq!(key2.key.comment, "test-secondary@humbled");

        let list = signer.list_keys().unwrap();
        assert_eq!(list.keys.len(), 2);
        assert_eq!(
            list.active_fingerprint,
            "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"
        );

        signer.set_active_key(&key2.key.fingerprint).unwrap();
        let list2 = signer.list_keys().unwrap();
        assert_eq!(list2.active_fingerprint, key2.key.fingerprint);

        // Delete secondary key
        signer.delete_key(&key2.key.fingerprint).unwrap();
        let list3 = signer.list_keys().unwrap();
        assert_eq!(list3.keys.len(), 1);
        assert_eq!(
            list3.active_fingerprint,
            "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"
        );
    }

    #[test]
    fn test_export_private_key_strictly_forbidden() {
        let signer = SignerService::dabao_static();
        assert_eq!(signer.export_private_key(), Err(SignerError::NotPermitted));
    }

    #[test]
    fn test_unprotected_signing_lifecycle_and_verification() {
        let signer = SignerService::dabao_static();
        signer.set_require_authorization(false); // Legacy bypass mode for unit test

        let payload = b"unprotected test challenge";
        let sig_resp = signer.sign(payload).unwrap();
        assert_eq!(sig_resp.algorithm, SSH_KEY_TYPE);

        let pubkey_info = signer.get_public_key().unwrap();
        let valid = verify_ssh_wire_signature(
            &pubkey_info.public_key_raw,
            payload,
            &sig_resp.ssh_signature_blob,
        );
        assert!(valid);
    }

    fn complete_all_rounds_internal(
        signer: &SignerService,
        session_id: &str,
        totp: Option<&str>,
    ) -> SubmitResponseResult {
        loop {
            let chal = signer.get_challenge(session_id).expect("get_challenge");
            let lock = signer.inner.lock().unwrap();
            let expected = lock
                .active_session
                .as_ref()
                .unwrap()
                .expected_answer
                .clone();
            drop(lock);

            let mut payload =
                SubmitResponsePayload::new(session_id.to_string(), chal.round, expected);
            if let Some(code) = totp {
                payload = payload.with_totp(code.to_string());
            }
            let res = signer.submit_response(&payload).expect("submit_response");
            if res.status != SessionState::Challenging {
                return res;
            }
        }
    }

    /// Walks all rounds of a challenge under superposition, intentionally answering wrongly on
    /// `wrong_on_round` (or every round when `None`) while verifying intermediate rounds never
    /// disclose failure early.
    fn submit_rounds_with_fault(
        signer: &SignerService,
        session_id: &str,
        wrong_on_round: Option<u32>,
        totp: Option<&str>,
    ) -> SubmitResponseResult {
        loop {
            let chal = signer.get_challenge(session_id).expect("get_challenge");
            let expected = {
                let lock = signer.inner.lock().unwrap();
                lock.active_session
                    .as_ref()
                    .unwrap()
                    .expected_answer
                    .clone()
            };
            let is_wrong_round = wrong_on_round.is_none_or(|r| r == chal.round);
            let answer = if is_wrong_round {
                if expected == "U" {
                    "D".to_string()
                } else {
                    "U".to_string()
                }
            } else {
                expected
            };
            let mut payload =
                SubmitResponsePayload::new(session_id.to_string(), chal.round, answer);
            if let Some(code) = totp {
                payload = payload.with_totp(code.to_string());
            }
            let res = signer.submit_response(&payload).expect("submit_response");
            if chal.round < chal.total_rounds {
                assert_eq!(
                    res.status, SessionState::Challenging,
                    "Superposition invariant violated: intermediate round {} disclosed outcome early",
                    chal.round
                );
            }
            if res.status != SessionState::Challenging {
                return res;
            }
        }
    }

    #[test]
    fn test_challenge_gated_signing_lifecycle() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);
        // Default requires authorization
        let payload = b"challenge-gated payload 12345";
        let digest = hex::encode(Sha256::digest(payload));

        // Attempting to sign without authorization must fail!
        let err = signer.sign(payload).unwrap_err();
        assert_eq!(err, SignerError::AuthorizationRequired);

        // Step 1: Begin signing request (1P* variadic starts at 2 rounds for SSH)
        let begin_resp = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(
                digest.clone(),
                payload.len(),
                60,
            ))
            .unwrap();

        // Step 2: Retrieve challenge and complete all 1P* rounds
        let challenge = signer.get_challenge(&begin_resp.session_id).unwrap();
        assert_eq!(challenge.session_id, begin_resp.session_id);
        assert_eq!(challenge.total_rounds, 2);

        let sub_res = complete_all_rounds_internal(&signer, &begin_resp.session_id, None);
        assert_eq!(sub_res.status, SessionState::Authorized);

        // Step 3: Now signing MUST succeed!
        let sig_resp = signer.sign(payload).unwrap();
        let pubkey_info = signer.get_public_key().unwrap();
        let valid = verify_ssh_wire_signature(
            &pubkey_info.public_key_raw,
            payload,
            &sig_resp.ssh_signature_blob,
        );
        assert!(valid);

        // Step 4: Replay attempt MUST fail (authorization is single-use and consumed)!
        let replay_err = signer.sign(payload).unwrap_err();
        assert_eq!(replay_err, SignerError::AuthorizationConsumed);
    }

    #[test]
    fn test_challenge_wrong_answer_rejected() {
        let signer = SignerService::dabao_static();
        let payload = b"wrong answer test";
        let digest = hex::encode(Sha256::digest(payload));

        let begin_resp = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(
                digest.clone(),
                payload.len(),
                60,
            ))
            .unwrap();

        let sub_res = submit_rounds_with_fault(&signer, &begin_resp.session_id, Some(1), None);
        assert_eq!(sub_res.status, SessionState::Failed);

        // Signing must fail with SessionFailed
        let err = signer.sign(payload).unwrap_err();
        assert_eq!(err, SignerError::SessionFailed);
    }

    #[test]
    fn test_concurrent_request_returns_busy() {
        let signer = SignerService::dabao_static();
        let payload1 = b"req 1";
        let digest1 = hex::encode(Sha256::digest(payload1));

        let _ = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(
                digest1,
                payload1.len(),
                60,
            ))
            .unwrap();

        // Second request while first is active returns Busy
        let payload2 = b"req 2";
        let digest2 = hex::encode(Sha256::digest(payload2));
        let err = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(
                digest2,
                payload2.len(),
                60,
            ))
            .unwrap_err();
        assert_eq!(err, SignerError::Busy);
    }

    #[test]
    fn test_payload_mismatch_rejected() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);
        let payload_authorized = b"real payload";
        let digest = hex::encode(Sha256::digest(payload_authorized));

        let begin_resp = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(
                digest,
                payload_authorized.len(),
                60,
            ))
            .unwrap();

        let sub_res = complete_all_rounds_internal(&signer, &begin_resp.session_id, None);
        assert_eq!(sub_res.status, SessionState::Authorized);

        // Attempt to sign a DIFFERENT payload than what was authorized
        let altered_payload = b"altered payload!!";
        let err = signer.sign(altered_payload).unwrap_err();
        assert_eq!(err, SignerError::PayloadMismatch);
    }

    #[test]
    fn test_multip_password_cyclic_two_rounds() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);
        // Set multi-character password "K9" and 2 rounds
        signer.set_password_credentials("K9", 2, default_direction_legend());

        let payload = b"multip authorization payload";
        let digest = hex::encode(Sha256::digest(payload));

        let begin_resp = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(digest, payload.len(), 60))
            .unwrap();

        // Round 1
        let chal1 = signer.get_challenge(&begin_resp.session_id).unwrap();
        assert_eq!(chal1.round, 1);
        assert_eq!(chal1.total_rounds, 2);

        let lock = signer.inner.lock().unwrap();
        let exp1 = lock
            .active_session
            .as_ref()
            .unwrap()
            .expected_answer
            .clone();
        drop(lock);

        let sub1 = signer
            .submit_response(&SubmitResponsePayload::new(
                begin_resp.session_id.clone(),
                1,
                exp1,
            ))
            .unwrap();
        assert_eq!(sub1.status, SessionState::Challenging);

        // Sign must still fail because round 2 is pending
        assert_eq!(
            signer.sign(payload).unwrap_err(),
            SignerError::AuthorizationRequired
        );

        // Round 2
        let chal2 = signer.get_challenge(&begin_resp.session_id).unwrap();
        assert_eq!(chal2.round, 2);
        assert_eq!(chal2.total_rounds, 2);

        let lock = signer.inner.lock().unwrap();
        let exp2 = lock
            .active_session
            .as_ref()
            .unwrap()
            .expected_answer
            .clone();
        drop(lock);

        let sub2 = signer
            .submit_response(&SubmitResponsePayload::new(
                begin_resp.session_id.clone(),
                2,
                exp2,
            ))
            .unwrap();
        assert_eq!(sub2.status, SessionState::Authorized);

        // Now signing succeeds!
        let sig_resp = signer.sign(payload).unwrap();
        let pubkey_info = signer.get_public_key().unwrap();
        assert!(verify_ssh_wire_signature(
            &pubkey_info.public_key_raw,
            payload,
            &sig_resp.ssh_signature_blob
        ));
    }

    #[test]
    fn test_multip_cyclic_when_password_shorter_than_rounds() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);
        // Password length 1 ("Z"), but requires 3 challenge rounds (cycles 3 times!)
        signer.set_password_credentials("Z", 3, default_direction_legend());

        let payload = b"cyclic test";
        let digest = hex::encode(Sha256::digest(payload));

        let begin = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(digest, payload.len(), 60))
            .unwrap();

        for r in 1..=3 {
            let chal = signer.get_challenge(&begin.session_id).unwrap();
            assert_eq!(chal.round, r);
            assert_eq!(chal.total_rounds, 3);
            assert!(chal.grid.contains('Z'));

            let lock = signer.inner.lock().unwrap();
            let exp = lock
                .active_session
                .as_ref()
                .unwrap()
                .expected_answer
                .clone();
            drop(lock);

            let sub = signer
                .submit_response(&SubmitResponsePayload::new(
                    begin.session_id.clone(),
                    r,
                    exp,
                ))
                .unwrap();

            if r < 3 {
                assert_eq!(sub.status, SessionState::Challenging);
            } else {
                assert_eq!(sub.status, SessionState::Authorized);
            }
        }

        assert!(signer.sign(payload).is_ok());
    }

    #[test]
    fn test_multip_password_multilingual_utf8() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);
        // Password with mixed CJK, ASCII digit, Emoji, and Latin-Extended: "龙9🚀é"
        signer.set_password_credentials("龙9🚀é", 3, default_direction_legend());

        let payload = b"multilingual utf8 password verification";
        let digest = hex::encode(Sha256::digest(payload));

        let begin = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(digest, payload.len(), 60))
            .unwrap();

        let expected_targets = ['龙', '9', '🚀'];

        for (idx, &expected_target) in expected_targets.iter().enumerate() {
            let round = (idx + 1) as u32;
            let chal = signer.get_challenge(&begin.session_id).unwrap();
            assert_eq!(chal.round, round);
            assert_eq!(chal.total_rounds, 3);
            assert!(
                chal.grid.contains(expected_target),
                "Grid must contain target character {}",
                expected_target
            );

            let lock = signer.inner.lock().unwrap();
            let exp = lock
                .active_session
                .as_ref()
                .unwrap()
                .expected_answer
                .clone();
            drop(lock);

            let sub = signer
                .submit_response(&SubmitResponsePayload::new(
                    begin.session_id.clone(),
                    round,
                    exp,
                ))
                .unwrap();

            if round < 3 {
                assert_eq!(sub.status, SessionState::Challenging);
            } else {
                assert_eq!(sub.status, SessionState::Authorized);
            }
        }

        assert!(signer.sign(payload).is_ok());
    }

    #[test]
    fn test_multip_fails_if_any_round_wrong() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);
        signer.set_password_credentials("SECRET", 3, default_direction_legend());

        let payload = b"fail round 2 test";
        let digest = hex::encode(Sha256::digest(payload));

        let begin = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(digest, payload.len(), 60))
            .unwrap();

        // Fail specifically on round 2 while answering rounds 1 and 3 correctly:
        // round 2 stays in Challenging (superposition) and collapses to Failed on round 3.
        let sub_final = submit_rounds_with_fault(&signer, &begin.session_id, Some(2), None);
        assert_eq!(sub_final.status, SessionState::Failed);

        // Signing fails!
        assert_eq!(
            signer.sign(payload).unwrap_err(),
            SignerError::SessionFailed
        );
    }

    #[test]
    fn test_combined_totp_success_and_replay_rejection() {
        use humbled_protocol::totp::{
            decode_base32_seed, generate_totp, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS,
        };

        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);

        let seed_b32 = "JBSWY3DPEHPK3PXP";
        let raw_seed = decode_base32_seed(seed_b32).expect("valid seed");
        signer.set_totp_seed(Some(raw_seed.clone()));

        let payload = b"ssh combined test";
        let digest = hex::encode(Sha256::digest(payload));

        // Attempt 1: Valid visual + valid TOTP
        let begin = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(
                digest.clone(),
                payload.len(),
                60,
            ))
            .unwrap();

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let totp_code =
            generate_totp(&raw_seed, now, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS).unwrap();

        let sub = complete_all_rounds_internal(&signer, &begin.session_id, Some(&totp_code));
        assert_eq!(sub.status, SessionState::Authorized);
        assert!(signer.sign(payload).is_ok());

        // Attempt 2: Replay same TOTP step -> MUST BE REJECTED (FR-08)
        let begin2 = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(digest, payload.len(), 60))
            .unwrap();

        let replay_sub =
            complete_all_rounds_internal(&signer, &begin2.session_id, Some(&totp_code));
        assert_eq!(replay_sub.status, SessionState::Failed);
        assert_eq!(
            replay_sub.code.as_deref(),
            Some(humbled_protocol::AUTH_FAILED_CODE)
        );
    }

    #[test]
    fn test_combined_totp_wrong_code_fails() {
        use humbled_protocol::totp::decode_base32_seed;

        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);

        let seed_b32 = "JBSWY3DPEHPK3PXP";
        let raw_seed = decode_base32_seed(seed_b32).expect("valid seed");
        signer.set_totp_seed(Some(raw_seed));

        let payload = b"ssh wrong totp test";
        let digest = hex::encode(Sha256::digest(payload));

        let begin = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(digest, payload.len(), 60))
            .unwrap();

        // Submitting correct visual response across all rounds, but completely invalid TOTP code
        let sub = complete_all_rounds_internal(&signer, &begin.session_id, Some("999999"));
        assert_eq!(sub.status, SessionState::Failed);
        assert_eq!(
            sub.code.as_deref(),
            Some(humbled_protocol::AUTH_FAILED_CODE)
        );
    }

    #[test]
    fn test_throttling_enforced() {
        let signer = SignerService::dabao_static();
        // default throttle is 2 seconds
        let payload = b"throttle test";
        let digest = hex::encode(Sha256::digest(payload));

        let begin = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(digest, payload.len(), 60))
            .unwrap();

        // Immediate submission 1
        let _ = signer.submit_response(&SubmitResponsePayload::new(
            begin.session_id.clone(),
            1,
            "U".to_string(),
        ));

        // Immediate submission 2 without delay MUST trigger RateLimited
        let res2 = signer.submit_response(&SubmitResponsePayload::new(
            begin.session_id,
            1,
            "U".to_string(),
        ));
        assert_eq!(res2.unwrap_err(), SignerError::RateLimited);
    }

    #[test]
    fn test_admin_session_lifecycle() {
        use humbled_protocol::totp::{
            decode_base32_seed, generate_totp, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS,
        };

        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);

        let seed_b32 = "JBSWY3DPEHPK3PXP";
        let raw_seed = decode_base32_seed(seed_b32).expect("valid seed");
        signer.set_totp_seed(Some(raw_seed.clone()));

        // 1. Begin admin session (1P* enforces stronger 6+ rounds for admin)
        let begin_admin = signer.begin_admin_session(300).unwrap();
        assert!(!begin_admin.session_id.is_empty());
        let chal = signer.get_challenge(&begin_admin.session_id).unwrap();
        assert_eq!(chal.total_rounds, 6);

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let totp_code =
            generate_totp(&raw_seed, now, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS).unwrap();

        // 2. Complete all 1P* admin rounds with TOTP
        let sub = complete_all_rounds_internal(&signer, &begin_admin.session_id, Some(&totp_code));

        assert_eq!(sub.status, SessionState::Authorized);
        let token = sub.admin_token.expect("admin_token returned");

        // 3. Validate admin token
        assert!(signer.validate_admin_session(&token).valid);

        // 4. Invalid token returns false
        assert!(!signer.validate_admin_session("invalid-token").valid);

        // 5. Admin logout
        let _ = signer.admin_logout(&token);
        assert!(!signer.validate_admin_session(&token).valid);
    }

    #[test]
    fn test_admin_session_cannot_sign_ssh() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);

        let begin_admin = signer.begin_admin_session(300).unwrap();
        let sub = complete_all_rounds_internal(&signer, &begin_admin.session_id, None);
        assert_eq!(sub.status, SessionState::Authorized);

        // Now attempt to sign SSH with an admin session -> MUST FAIL WITH SessionPurposeMismatch (FR-03)
        let err = signer.sign(b"forbidden ssh request").unwrap_err();
        assert_eq!(err, SignerError::SessionPurposeMismatch);
    }

    #[test]
    fn test_1p_star_failure_escalation_and_policy_authorization() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);

        let initial_policy = signer.get_auth_policy();
        assert_eq!(initial_policy.protocol, "1P*");
        assert_eq!(initial_policy.ssh_effective_rounds, 2);
        assert_eq!(initial_policy.admin_effective_rounds, 6);

        // Cause 2 failed SSH attempts -> effective SSH rounds must escalate exponentially from 2 -> 3 -> 5
        for i in 0..2 {
            let payload = format!("fail-{i}");
            let digest = hex::encode(Sha256::digest(payload.as_bytes()));
            let begin = signer
                .begin_signing_request(&BeginSigningRequestPayload::new(digest, payload.len(), 60))
                .unwrap();
            let sub = submit_rounds_with_fault(&signer, &begin.session_id, Some(1), None);
            assert_eq!(sub.status, SessionState::Failed);
        }

        let escalated = signer.get_auth_policy();
        assert_eq!(escalated.ssh_recent_failures, 3);
        assert_eq!(escalated.ssh_effective_rounds, 5);
        let events = signer.get_event_log(None, Some(25));
        assert!(
            events
                .events
                .iter()
                .any(|e| e.category == "BRUTEFORCE_ATTEMPT" && e.provenance == "[SECURITY ALERT]"),
            "Expected BRUTEFORCE_ATTEMPT security alert telemetry event"
        );

        // Completing a valid escalated SSH session steps down failure penalty exponentially (3 -> 1 -> 0)
        for (expected_rounds, expected_penalty_after) in [(5u32, 1u32), (3u32, 0u32)] {
            let ok_payload = format!("recover-session-{expected_rounds}");
            let ok_digest = hex::encode(Sha256::digest(ok_payload.as_bytes()));
            let begin_ok = signer
                .begin_signing_request(&BeginSigningRequestPayload::new(
                    ok_digest,
                    ok_payload.len(),
                    60,
                ))
                .unwrap();
            let chal_ok = signer.get_challenge(&begin_ok.session_id).unwrap();
            assert_eq!(chal_ok.total_rounds, expected_rounds);
            let res_ok = complete_all_rounds_internal(&signer, &begin_ok.session_id, None);
            assert_eq!(res_ok.status, SessionState::Authorized);
            signer.sign(ok_payload.as_bytes()).unwrap();

            let policy_after = signer.get_auth_policy();
            assert_eq!(policy_after.ssh_recent_failures, expected_penalty_after);
            assert_eq!(
                policy_after.ssh_effective_rounds,
                2 + expected_penalty_after
            );
        }

        // Unauthorized policy update MUST fail with InvalidAdminToken
        let unauth_err = signer
            .update_auth_policy(&UpdateAuthPolicyPayload {
                token: "forged-token".to_string(),
                ssh_min_rounds: Some(5),
                admin_min_rounds: None,
                decoy_rounds_enabled: None,
                new_password: Some("ha".to_string()),
                palette_colors: None,
                round_timeout_secs: None,
                cvd_safe: None,
            })
            .unwrap_err();
        assert_eq!(unauth_err, SignerError::InvalidAdminToken);

        // Complete 6-round Admin 1P* challenge and update policy with real admin token
        let begin_adm = signer.begin_admin_session(300).unwrap();
        let res_adm = complete_all_rounds_internal(&signer, &begin_adm.session_id, None);
        let token = res_adm.admin_token.expect("admin token");

        let updated = signer
            .update_auth_policy(&UpdateAuthPolicyPayload {
                token,
                ssh_min_rounds: Some(4),
                admin_min_rounds: Some(8),
                decoy_rounds_enabled: Some(true),
                new_password: Some("ha".to_string()),
                palette_colors: None,
                round_timeout_secs: Some(25),
                cvd_safe: None,
            })
            .unwrap();
        assert_eq!(updated.ssh_min_rounds, 4);
        assert_eq!(updated.admin_min_rounds, 8);
        assert_eq!(updated.ssh_effective_rounds, 4);
        assert_eq!(updated.admin_effective_rounds, 8);
        assert_eq!(updated.round_timeout_secs, 25);
    }

    #[test]
    fn test_dabao_telemetry_reporting() {
        let signer = SignerService::dabao_static();
        let telem = signer.dabao_telemetry();
        assert!(telem.hardware_enclave_active);
        assert!(telem.trng_health_status.contains("HEALTHY"));
        assert!(telem.active_rram_slots > 0);
        assert_eq!(telem.tamper_event_count, 0);
        assert!(!signer.is_hardware_tampered());
    }

    #[test]
    fn test_dabao_tamper_zeroization_lockdown() {
        let signer = SignerService::dabao_static();
        signer.set_require_authorization(false);

        // Before tamper: signing works
        assert!(signer.sign(b"pre-tamper-payload").is_ok());

        // Simulate active mesh fault injection / tamper
        signer.trigger_hardware_tamper("Simulated clock glitch & active mesh breach");

        // Verify enclave is now tampered
        assert!(signer.is_hardware_tampered());
        let telem = signer.dabao_telemetry();
        assert_eq!(telem.tamper_event_count, 1);
        assert!(telem.tamper_mesh_status.contains("BREACHED"));

        // All subsequent sign attempts fail-closed
        let err = signer.sign(b"post-tamper-payload").unwrap_err();
        assert!(matches!(err, SignerError::HardwareTamperDetected(_)));

        // Generating new keys is also blocked
        let gen_err = signer.generate_key("should-fail").unwrap_err();
        assert!(matches!(gen_err, SignerError::HardwareTamperDetected(_)));
    }

    #[test]
    fn test_dabao_wire_dispatch_telemetry_and_tamper() {
        let signer = SignerService::dabao_static();

        // 1. Dispatch GetDabaoTelemetry
        let req_telem = Request::new(Opcode::GetDabaoTelemetry, 101, Vec::new()).unwrap();
        let resp_telem = signer.dispatch(&req_telem);
        assert_eq!(resp_telem.status, StatusCode::Ok);
        let telem: DabaoSiliconTelemetry = serde_json::from_slice(&resp_telem.payload).unwrap();
        assert!(telem.hardware_enclave_active);

        // 2. Dispatch TriggerTamper
        let tamper_req = TriggerTamperPayload {
            reason: "Voltage glitch test".to_string(),
            token: None,
        };
        let req_tamper = Request::new(
            Opcode::TriggerTamper,
            102,
            serde_json::to_vec(&tamper_req).unwrap(),
        )
        .unwrap();
        let resp_tamper = signer.dispatch(&req_tamper);
        assert_eq!(resp_tamper.status, StatusCode::Ok);
        let tamper_resp: TriggerTamperResponse =
            serde_json::from_slice(&resp_tamper.payload).unwrap();
        assert!(tamper_resp.tampered);

        // Verify enclave state is now tampered
        assert!(signer.is_hardware_tampered());
    }

    #[test]
    fn test_v07_reset_enclave_and_recovery() {
        let signer = SignerService::dabao_static();
        // Tamper the enclave
        signer.trigger_hardware_tamper("test glitch");
        assert!(signer.is_hardware_tampered());
        assert_eq!(signer.list_keys().unwrap().keys.len(), 0);

        // Reset the enclave
        let reset_res = signer.reset_enclave().unwrap();
        assert!(reset_res.success);
        assert!(!reset_res.tampered);
        assert_eq!(reset_res.owc_counter, 0);
        assert!(!signer.is_hardware_tampered());

        // Verify primary identity restored
        let keys = signer.list_keys().unwrap();
        assert_eq!(keys.keys.len(), 1);
        assert!(keys.keys[0].is_hardcoded);
    }

    #[test]
    fn test_v07_rollback_simulation() {
        let signer = SignerService::dabao_static();
        // Counter is 0 or low
        let initial_counter = signer.dabao_telemetry().owc_monotonic_counter;

        // Rollback attempt to smaller value should be rejected
        // First simulate counter increment by sign or direct
        signer.set_require_authorization(false);
        signer.sign(b"payload 1").unwrap();
        let counter_after = signer.dabao_telemetry().owc_monotonic_counter;
        assert!(counter_after > initial_counter);

        // Attempt rollback to 0
        let rollback_res = signer.simulate_rollback(0).unwrap();
        assert!(rollback_res.rejected);
        assert_eq!(rollback_res.current_counter, counter_after);
        assert_eq!(rollback_res.attempted_counter, 0);

        // Non-rollback (target >= current) should not be rejected
        let non_rollback = signer.simulate_rollback(counter_after + 5).unwrap();
        assert!(!non_rollback.rejected);
    }

    #[test]
    fn test_v07_event_log_and_provenance() {
        let signer = SignerService::dabao_static();
        let req = BeginSigningRequestPayload {
            payload_digest: "abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234abcd1234"
                .to_string(),
            payload_len: 32,
            key_type: SSH_KEY_TYPE.to_string(),
            timeout_secs: 60,
            key_fingerprint: None,
            correlation_id: Some("req-test-v07".to_string()),
        };
        let resp = signer.begin_signing_request(&req).unwrap();
        assert_eq!(resp.correlation_id.as_deref(), Some("req-test-v07"));

        let log = signer.get_event_log(Some("req-test-v07"), None);
        assert!(log.events.len() >= 2);
        assert!(log
            .events
            .iter()
            .any(|e| e.provenance == "[APPLICATION EVENT]"));
        assert!(log
            .events
            .iter()
            .any(|e| e.provenance == "[SIMULATED HARDWARE EVENT]"));
    }

    #[test]
    fn test_device_code_single_use_and_burn() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);

        let payload = b"ssh-oauth-device-payload";
        let digest = hex::encode(Sha256::digest(payload));

        let begin = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(digest, payload.len(), 60))
            .unwrap();
        assert_eq!(begin.device_code.len(), 6);
        assert!(begin.device_code.chars().all(|c| c.is_ascii_digit()));

        // Invalid format rejected immediately
        assert_eq!(
            signer.claim_device_code("abc").unwrap_err(),
            SignerError::InvalidDeviceCode
        );

        // Wrong 6-digit PIN enters a constant-shape shadow challenge (HMB-2026-010 anti-oracle):
        // returns rounds indistinguishable from real sessions and fails uniformly only at the final round!
        let wrong_code = if begin.device_code == "000000" {
            "999999"
        } else {
            "000000"
        };
        let shadow_chal = signer.claim_device_code(wrong_code).unwrap();
        assert_ne!(shadow_chal.session_id, begin.session_id);
        assert_eq!(shadow_chal.round, 1);
        assert_eq!(shadow_chal.total_rounds, 2);
        for r in 1..shadow_chal.total_rounds {
            let adv = signer
                .submit_response(&SubmitResponsePayload::new(
                    shadow_chal.session_id.clone(),
                    r,
                    "U",
                ))
                .unwrap();
            assert_eq!(adv.status, SessionState::Challenging);
        }
        let shadow_final = signer
            .submit_response(&SubmitResponsePayload::new(
                shadow_chal.session_id.clone(),
                shadow_chal.total_rounds,
                "U",
            ))
            .unwrap();
        assert_eq!(shadow_final.status, SessionState::Failed);
        assert_eq!(shadow_final.code.as_deref(), Some(AUTH_FAILED_CODE));
        assert_eq!(
            signer.sign(payload).unwrap_err(),
            SignerError::AuthorizationRequired
        );

        // Hyphenated formatting (XXX-XXX) matches real session once and burns the code in Dabao OWC
        let formatted = format!("{}-{}", &begin.device_code[..3], &begin.device_code[3..]);
        let chal = signer.claim_device_code(&formatted).unwrap();
        assert_eq!(chal.session_id, begin.session_id);

        // Second claim with exact same consumed code MUST ALSO enter shadow challenge and never authorize
        let replay_chal = signer.claim_device_code(&begin.device_code).unwrap();
        assert_ne!(replay_chal.session_id, begin.session_id);
        for r in 1..=replay_chal.total_rounds {
            let res = signer
                .submit_response(&SubmitResponsePayload::new(
                    replay_chal.session_id.clone(),
                    r,
                    "U",
                ))
                .unwrap();
            if r < replay_chal.total_rounds {
                assert_eq!(res.status, SessionState::Challenging);
            } else {
                assert_eq!(res.status, SessionState::Failed);
            }
        }

        // Dispatch via HMBL wire opcode 23 with malformed code still rejects immediately
        let req = Request::new(
            Opcode::ClaimDeviceCode,
            77,
            serde_json::to_vec(&ClaimDeviceCodePayload {
                code: "bad".to_string(),
            })
            .unwrap(),
        )
        .unwrap();
        let resp = signer.dispatch(&req);
        assert_eq!(resp.status, StatusCode::Error);
    }

    #[test]
    fn test_cancelled_session_burns_unclaimed_device_code() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);
        let begin = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(
                "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff",
                32,
                60,
            ))
            .unwrap();

        signer.cancel_request(&begin.session_id).unwrap();

        // Attempting to claim a cancelled session's PIN enters a constant-shape shadow challenge
        // that never recovers the cancelled session and fails uniformly on the final round.
        let shadow = signer.claim_device_code(&begin.device_code).unwrap();
        assert_ne!(shadow.session_id, begin.session_id);
        for r in 1..=shadow.total_rounds {
            let res = signer
                .submit_response(&SubmitResponsePayload::new(
                    shadow.session_id.clone(),
                    r,
                    "U",
                ))
                .unwrap();
            if r < shadow.total_rounds {
                assert_eq!(res.status, SessionState::Challenging);
            } else {
                assert_eq!(res.status, SessionState::Failed);
            }
        }
        assert_eq!(
            signer.sign(b"cancelled").unwrap_err(),
            SignerError::SessionCancelled
        );
    }

    #[test]
    fn test_one_time_onboarding_seals_and_sets_custom_palette() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);
        assert!(!signer.get_auth_policy().onboarded);

        let mut custom_palette = HashMap::new();
        custom_palette.insert("purple".to_string(), "#A855F7".to_string());
        custom_palette.insert("teal".to_string(), "#14B8A6".to_string());
        custom_palette.insert("cyan".to_string(), "#06B6D4".to_string());
        custom_palette.insert("coral".to_string(), "#FB7185".to_string());

        let mut user_legend = HashMap::new();
        user_legend.insert("purple".to_string(), "U".to_string());
        user_legend.insert("teal".to_string(), "D".to_string());
        user_legend.insert("cyan".to_string(), "L".to_string());
        user_legend.insert("coral".to_string(), "R".to_string());

        let onboarded = signer
            .complete_onboarding(&CompleteOnboardingPayload {
                password: "ha".to_string(),
                ssh_min_rounds: Some(3),
                decoy_rounds_enabled: Some(true),
                key_comment: Some("alice@acme.corp".to_string()),
                palette_colors: Some(custom_palette),
                legend: Some(user_legend.clone()),
                round_timeout_secs: Some(30),
                cvd_safe: None,
            })
            .expect("initial one-time onboarding succeeds");

        assert!(onboarded.onboarded);
        assert!(onboarded.policy.onboarded);
        assert_eq!(onboarded.policy.ssh_min_rounds, 3);
        assert_eq!(onboarded.policy.round_timeout_secs, 30);
        assert_eq!(onboarded.policy.legend_rotation, "enclave-sealed");
        // Stored palette & legend MUST NEVER be returned out of the enclave after onboarding
        assert!(
            onboarded.policy.palette_colors.is_none(),
            "palette_colors must never leave Baochip after sealing"
        );
        assert!(
            signer.get_auth_policy().palette_colors.is_none(),
            "get_auth_policy must never expose stored palette_colors"
        );
        assert!(onboarded
            .public_key
            .authorized_keys_line
            .ends_with("alice@acme.corp"));
        assert_eq!(signer.list_keys().unwrap().keys.len(), 1);

        // Challenges emitted after onboarding MUST NOT expose legend or secret palette overrides
        let begin = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(
                "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff",
                32,
                60,
            ))
            .unwrap();
        let chal = signer.get_challenge(&begin.session_id).unwrap();
        assert!(
            chal.legend.is_empty(),
            "Sealed 1P* legend must never leave the enclave in ChallengeData"
        );
        assert_eq!(chal.colors, default_color_hex_map());
        assert!(chal.timeout_remaining_secs <= 90 && chal.timeout_remaining_secs >= 85);

        // Human solves all 3 rounds using ONLY their memorized user_legend + passphrase ('h', 'a', 'h')
        let password_chars = ['h', 'a'];
        for round in 1..=3u32 {
            let c = signer.get_challenge(&begin.session_id).unwrap();
            assert!(c.legend.is_empty());
            let target = password_chars[((round - 1) as usize) % password_chars.len()];
            let target_str = target.to_string();
            let dir = c
                .color_buckets
                .iter()
                .find_map(|(col, chars)| {
                    if chars.contains(&target_str) {
                        Some(
                            user_legend
                                .get(col)
                                .cloned()
                                .unwrap_or_else(|| "S".to_string()),
                        )
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| "S".to_string());
            let res = signer
                .submit_response(&SubmitResponsePayload::new(
                    begin.session_id.clone(),
                    round,
                    dir,
                ))
                .unwrap();
            if round == 3 {
                assert_eq!(res.status, SessionState::Authorized);
            } else {
                assert_eq!(res.status, SessionState::Challenging);
            }
        }

        // Second onboarding attempt MUST fail closed
        let dup_err = signer
            .complete_onboarding(&CompleteOnboardingPayload {
                password: "new".to_string(),
                ssh_min_rounds: None,
                decoy_rounds_enabled: None,
                key_comment: None,
                palette_colors: None,
                legend: None,
                round_timeout_secs: None,
                cvd_safe: None,
            })
            .unwrap_err();
        assert_eq!(dup_err, SignerError::NotPermitted);

        // ResetEnclave unseals onboarding for factory reprovisioning
        signer.reset_enclave().unwrap();
        assert!(!signer.get_auth_policy().onboarded);
        assert_eq!(signer.get_auth_policy().round_timeout_secs, 30);
    }

    #[test]
    fn test_round_bounds_1_to_30_cap() {
        let signer = SignerService::dabao_static();
        let res = signer
            .complete_onboarding(&CompleteOnboardingPayload {
                password: "ha".to_string(),
                ssh_min_rounds: Some(99),
                decoy_rounds_enabled: Some(true),
                key_comment: None,
                palette_colors: None,
                legend: None,
                round_timeout_secs: Some(5), // below 10s clamps to 10s
                cvd_safe: None,
            })
            .unwrap();
        assert_eq!(res.policy.ssh_min_rounds, 30);
        assert_eq!(res.policy.ssh_effective_rounds, 30);
        assert_eq!(res.policy.round_timeout_secs, 10);
    }

    #[test]
    fn test_1p_star_anti_skip_spam_and_trng_iteration() {
        // 1) Verify generate_guarded_1p_star_round never permits Skip ("S") once
        //    skip_rounds_used reaches the per-session quota (total_rounds / 2).
        let signer = SignerService::dabao_static();
        {
            let mut lock = signer.inner.lock().unwrap();
            for r in 0..50u32 {
                let (data, expected) = lock.generate_guarded_1p_star_round(
                    "sess-guard",
                    &format!("chal-guard-{r}"),
                    "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff",
                    "SHA256:test",
                    30,
                    RoundSpec {
                        target_char: 'h',
                        is_decoy: true, // even with decoy requested, quota forbids Skip
                    },
                    2,
                    2,
                    1, // max_skips for 2 rounds = 1; quota already exhausted
                );
                assert_ne!(
                    expected, "S",
                    "Skip quota exhausted (1/1 for 2 rounds), round 2 must require U/D/L/R"
                );
                assert!(
                    matches!(expected.as_str(), "U" | "D" | "L" | "R"),
                    "expected valid cardinal direction, got {expected}"
                );
                assert_eq!(
                    data.resolve_expected_direction('h'),
                    expected,
                    "challenge bucket mapping must stay consistent with expected direction"
                );
            }
        }

        // 2) End-to-end simulation: across 30 randomized 2-to-5 round signing sessions
        //    (with decoy rounds enabled), spamming "S" on every round MUST succeed 0 / 30 times.
        let mut authorized_count = 0usize;
        for trial in 0..30u32 {
            let trial_signer = SignerService::dabao_static();
            trial_signer.set_throttle_min_interval(Duration::ZERO);
            let rounds = 2 + (trial % 4); // 2, 3, 4, 5 rounds
            trial_signer
                .complete_onboarding(&CompleteOnboardingPayload {
                    password: "ha".to_string(),
                    ssh_min_rounds: Some(rounds),
                    decoy_rounds_enabled: Some(true),
                    key_comment: None,
                    palette_colors: None,
                    legend: None,
                    round_timeout_secs: Some(30),
                    cvd_safe: None,
                })
                .unwrap();

            let begin = trial_signer
                .begin_signing_request(&BeginSigningRequestPayload::new(
                    format!("{trial:064x}"),
                    32,
                    30,
                ))
                .unwrap();

            let mut last_status = SessionState::Pending;
            for r in 1..=rounds {
                let res = trial_signer
                    .submit_response(&SubmitResponsePayload::new(
                        begin.session_id.clone(),
                        r,
                        "S",
                    ))
                    .unwrap();
                last_status = res.status;
                if matches!(last_status, SessionState::Authorized | SessionState::Failed) {
                    break;
                }
            }
            if last_status == SessionState::Authorized {
                authorized_count += 1;
            }
            assert_eq!(
                last_status,
                SessionState::Failed,
                "Trial {trial} ({rounds} rounds) must reject all-Skip spam"
            );
        }
        assert_eq!(authorized_count, 0, "All-Skip spam must yield 0% success");
    }

    #[test]
    fn test_persistent_escalation_saturates_and_steps_down_exponentially() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);

        // Saturate beyond max escalation (35 failures on baseline 2 -> saturates at +28 = 30 rounds)
        for idx in 0..35u32 {
            let payload = format!("saturate-{idx}");
            let digest = hex::encode(Sha256::digest(payload.as_bytes()));
            let begin = signer
                .begin_signing_request(&BeginSigningRequestPayload::new(digest, payload.len(), 30))
                .unwrap();
            let sub = submit_rounds_with_fault(&signer, &begin.session_id, None, None);
            assert_eq!(sub.status, SessionState::Failed);
        }

        let saturated = signer.get_auth_policy();
        assert_eq!(saturated.ssh_recent_failures, 28);
        assert_eq!(saturated.ssh_effective_rounds, 30);

        // Clearing full sessions steps down exponentially: 30 -> 10 -> 5 -> 3 -> 2
        for (expected_session_rounds, expected_next_rounds, expected_next_penalty) in [
            (30u32, 10u32, 8u32),
            (10u32, 5u32, 3u32),
            (5u32, 3u32, 1u32),
            (3u32, 2u32, 0u32),
        ] {
            let ok_payload = format!("stepdown-{expected_session_rounds}");
            let ok_digest = hex::encode(Sha256::digest(ok_payload.as_bytes()));
            let begin_ok = signer
                .begin_signing_request(&BeginSigningRequestPayload::new(
                    ok_digest,
                    ok_payload.len(),
                    30,
                ))
                .unwrap();
            let chal_ok = signer.get_challenge(&begin_ok.session_id).unwrap();
            assert_eq!(chal_ok.total_rounds, expected_session_rounds);
            let res_ok = complete_all_rounds_internal(&signer, &begin_ok.session_id, None);
            assert_eq!(res_ok.status, SessionState::Authorized);
            signer.sign(ok_payload.as_bytes()).unwrap();

            let after = signer.get_auth_policy();
            assert_eq!(after.ssh_recent_failures, expected_next_penalty);
            assert_eq!(after.ssh_effective_rounds, expected_next_rounds);
        }
    }

    #[test]
    fn test_1p_star_round_superposition_hides_intermediate_outcome() {
        let signer = SignerService::dabao_static();
        signer.set_throttle_min_interval(Duration::ZERO);
        signer
            .complete_onboarding(&CompleteOnboardingPayload {
                password: "test".to_string(),
                ssh_min_rounds: Some(4),
                decoy_rounds_enabled: Some(true),
                key_comment: None,
                palette_colors: None,
                legend: None,
                round_timeout_secs: Some(30),
                cvd_safe: None,
            })
            .unwrap();

        let payload = b"superposition-entangled-session";
        let digest = hex::encode(Sha256::digest(payload));
        let begin = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(digest, payload.len(), 60))
            .unwrap();

        // Round 1 intentionally WRONG; Rounds 2, 3, and 4 intentionally CORRECT
        for r in 1..=4u32 {
            let chal = signer.get_challenge(&begin.session_id).unwrap();
            assert_eq!(chal.round, r);
            assert_eq!(chal.total_rounds, 4);
            let exp = {
                let lock = signer.inner.lock().unwrap();
                lock.active_session
                    .as_ref()
                    .unwrap()
                    .expected_answer
                    .clone()
            };
            let move_ans = if r == 1 {
                if exp == "U" {
                    "D".to_string()
                } else {
                    "U".to_string()
                }
            } else {
                exp
            };

            let sub = signer
                .submit_response(&SubmitResponsePayload::new(
                    begin.session_id.clone(),
                    r,
                    move_ans,
                ))
                .unwrap();

            if r < 4 {
                assert_eq!(
                    sub.status,
                    SessionState::Challenging,
                    "Round {r} must stay in Challenging superposition without early failure"
                );
                assert_eq!(
                    sub.message,
                    format!("Round {r} recorded. Proceeding to round {} of 4.", r + 1)
                );
                assert_eq!(sub.code, None);
                assert_eq!(
                    signer.get_auth_policy().ssh_recent_failures,
                    0,
                    "Escalation must not leak mid-session on round {r}"
                );
                let logs = signer.get_event_log(None, Some(50));
                assert!(
                    !logs
                        .events
                        .iter()
                        .any(|e| e.category == "AUTH_FAILED" || e.category == "BRUTEFORCE_ATTEMPT"),
                    "Logs must not emit failure alerts mid-session on round {r}"
                );
            } else {
                assert_eq!(sub.status, SessionState::Failed);
                assert_eq!(sub.code.as_deref(), Some(AUTH_FAILED_CODE));
            }
        }

        assert_eq!(
            signer.sign(payload).unwrap_err(),
            SignerError::SessionFailed
        );
        let policy_after = signer.get_auth_policy();
        assert_eq!(policy_after.ssh_recent_failures, 1);
        assert_eq!(policy_after.ssh_effective_rounds, 5);
    }

    #[test]
    fn test_begin_signing_request_enforces_lockout_and_burst_rate_limit() {
        let signer = SignerService::dabao_static();
        let payload = b"rate-limit-check";
        let digest = hex::encode(Sha256::digest(payload));

        // Up to 6 challenge requests within 60s are admitted; the 7th is rate-limited.
        for _ in 0..MAX_CHALLENGE_REQUESTS_PER_WINDOW {
            let begin = signer
                .begin_signing_request(&BeginSigningRequestPayload::new(
                    digest.clone(),
                    payload.len(),
                    60,
                ))
                .unwrap();
            signer.cancel_request(&begin.session_id).unwrap();
        }

        let err = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(
                digest.clone(),
                payload.len(),
                60,
            ))
            .unwrap_err();
        assert_eq!(err, SignerError::RateLimited);

        // If locked out, begin_signing_request MUST also reject with LockedOut.
        {
            let mut lock = signer.inner.lock().unwrap();
            lock.challenge_request_timestamps.clear();
            for _ in 0..10 {
                lock.throttle_ssh.record_failure_with_cap(28);
            }
        }
        let locked_err = signer
            .begin_signing_request(&BeginSigningRequestPayload::new(digest, payload.len(), 60))
            .unwrap_err();
        assert!(matches!(locked_err, SignerError::LockedOut(_)));
    }

    #[test]
    fn test_repeated_challenging_cancellations_trigger_escalation() {
        let signer = SignerService::dabao_static();
        let payload = b"cancel-harvest-check";
        let digest = hex::encode(Sha256::digest(payload));

        for idx in 0..3 {
            let begin = signer
                .begin_signing_request(&BeginSigningRequestPayload::new(
                    digest.clone(),
                    payload.len(),
                    60,
                ))
                .unwrap();
            // Fetching GetChallenge moves session to Challenging (grid exposed)
            let _ = signer.get_challenge(&begin.session_id).unwrap();
            signer.cancel_request(&begin.session_id).unwrap();

            if idx < 2 {
                assert_eq!(signer.get_auth_policy().ssh_recent_failures, 0);
            } else {
                assert_eq!(signer.get_auth_policy().ssh_recent_failures, 1);
            }
        }
    }
}
