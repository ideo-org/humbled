//! Humbled SSH-Agent Adapter
//!
//! Implements the SSH agent protocol (RFC-draft / OpenSSH ssh-agent specification)
//! and bridges client signing requests to either:
//! - Hosted Xous Signer (over loopback TCP)
//! - Mock In-Memory Signer (when `--mock` is enabled)

use std::io::{self, Cursor, Read, Write};
use std::sync::Arc;
use thiserror::Error;

thread_local! {
    static CURRENT_CLIENT_TTY: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Sets the controlling TTY device path (e.g. `/dev/ttys003`) for the current agent connection thread.
pub fn set_current_client_tty(tty: Option<String>) {
    CURRENT_CLIENT_TTY.with(|cell| {
        *cell.borrow_mut() = tty;
    });
}

/// Resolves the controlling `/dev/<tty>` of a connected Unix domain socket peer, if available.
#[cfg(unix)]
pub fn resolve_unix_peer_tty(stream: &std::os::unix::net::UnixStream) -> Option<String> {
    let pid = get_unix_peer_pid(stream)?;
    resolve_tty_for_pid(pid)
}

#[cfg(target_os = "macos")]
fn get_unix_peer_pid(stream: &std::os::unix::net::UnixStream) -> Option<i32> {
    use std::os::unix::io::AsRawFd;
    const SOL_LOCAL: i32 = 0;
    const LOCAL_PEERPID: i32 = 0x002;
    extern "C" {
        fn getsockopt(
            socket: i32,
            level: i32,
            option_name: i32,
            option_value: *mut std::ffi::c_void,
            option_len: *mut u32,
        ) -> i32;
    }
    let mut pid: i32 = 0;
    let mut len: u32 = std::mem::size_of::<i32>() as u32;
    let rc = unsafe {
        getsockopt(
            stream.as_raw_fd(),
            SOL_LOCAL,
            LOCAL_PEERPID,
            (&mut pid as *mut i32).cast::<std::ffi::c_void>(),
            &mut len,
        )
    };
    if rc == 0 && pid > 0 {
        Some(pid)
    } else {
        None
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn get_unix_peer_pid(_stream: &std::os::unix::net::UnixStream) -> Option<i32> {
    None
}

#[cfg(unix)]
fn resolve_tty_for_pid(mut pid: i32) -> Option<String> {
    for _ in 0..4 {
        let out = std::process::Command::new("ps")
            .args(["-o", "tty=,ppid=", "-p", &pid.to_string()])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let parts: Vec<&str> = text.split_whitespace().collect();
        if let Some(&tty) = parts.first() {
            if !tty.is_empty() && tty != "??" && tty != "?" {
                return Some(if tty.starts_with("/dev/") {
                    tty.to_string()
                } else {
                    format!("/dev/{tty}")
                });
            }
        }
        let ppid = parts.get(1).and_then(|s| s.parse::<i32>().ok())?;
        if ppid <= 1 || ppid == pid {
            return None;
        }
        pid = ppid;
    }
    None
}

use ed25519_dalek::{Signer, SigningKey};
use humbled_protocol::*;
use humbled_xous_bridge::HumbledClient;
use rand::rngs::OsRng;

pub mod authentication;
pub use authentication::*;
pub mod http_bridge;
pub mod v11_ble;

// OpenSSH Agent Protocol Message Numbers
pub const SSH_AGENT_FAILURE: u8 = 5;
pub const SSH_AGENT_SUCCESS: u8 = 6;
pub const SSH_AGENTC_REQUEST_IDENTITIES: u8 = 11;
pub const SSH_AGENT_IDENTITIES_ANSWER: u8 = 12;
pub const SSH_AGENTC_SIGN_REQUEST: u8 = 13;
pub const SSH_AGENT_SIGN_RESPONSE: u8 = 14;
pub const SSH_AGENTC_ADD_IDENTITY: u8 = 17;
pub const SSH_AGENTC_REMOVE_IDENTITY: u8 = 18;
pub const SSH_AGENTC_REMOVE_ALL_IDENTITIES: u8 = 19;
pub const SSH_AGENTC_ADD_SMARTCARD_KEY: u8 = 20;
pub const SSH_AGENTC_REMOVE_SMARTCARD_KEY: u8 = 21;
pub const SSH_AGENTC_LOCK: u8 = 22;
pub const SSH_AGENTC_UNLOCK: u8 = 23;
pub const SSH_AGENTC_ADD_ID_CONSTRAINED: u8 = 25;
pub const SSH_AGENTC_ADD_SMARTCARD_KEY_CONSTRAINED: u8 = 26;
pub const SSH_AGENTC_EXTENSION: u8 = 27;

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

    pub fn primary() -> Self {
        let (seed, comment) = resolve_primary_seed();
        Self::from_seed(seed, &comment)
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

/// Hosted backend that relays queries to the Humbled Xous signer over TCP,
/// or runs browser-mediated BLE signing with local public-key metadata fallback (`--ble`).
pub struct HostedBackend {
    signer_addr: String,
    web_ui_url: String,
    require_challenge: bool,
    signing_lock: Arc<std::sync::Mutex<()>>,
    pending_registry: v11_ble::PendingSignRegistry,
    app_origin: String,
    request_timeout_secs: u64,
    ble_browser_mode: bool,
    local_http_port: u16,
    fallback_pubkey_path: Option<std::path::PathBuf>,
    disable_browser_launch: bool,
    skip_1p_protocol: bool,
}

impl HostedBackend {
    pub fn new(signer_addr: &str) -> Self {
        Self {
            signer_addr: signer_addr.to_string(),
            web_ui_url: "http://127.0.0.1:9999".to_string(),
            require_challenge: true,
            signing_lock: Arc::new(std::sync::Mutex::new(())),
            pending_registry: v11_ble::PendingSignRegistry::new(),
            app_origin: v11_ble::DEFAULT_APP_ORIGIN.to_string(),
            request_timeout_secs: v11_ble::DEFAULT_REQUEST_TIMEOUT_SECS,
            ble_browser_mode: false,
            local_http_port: 9999,
            fallback_pubkey_path: None,
            disable_browser_launch: false,
            skip_1p_protocol: false,
        }
    }

    pub fn with_options(signer_addr: &str, web_ui_url: &str, require_challenge: bool) -> Self {
        Self {
            signer_addr: signer_addr.to_string(),
            web_ui_url: web_ui_url.to_string(),
            require_challenge,
            signing_lock: Arc::new(std::sync::Mutex::new(())),
            pending_registry: v11_ble::PendingSignRegistry::new(),
            app_origin: v11_ble::DEFAULT_APP_ORIGIN.to_string(),
            request_timeout_secs: v11_ble::DEFAULT_REQUEST_TIMEOUT_SECS,
            ble_browser_mode: false,
            local_http_port: 9999,
            fallback_pubkey_path: None,
            disable_browser_launch: false,
            skip_1p_protocol: false,
        }
    }

    pub fn with_v11_options(
        signer_addr: &str,
        web_ui_url: &str,
        require_challenge: bool,
        pending_registry: v11_ble::PendingSignRegistry,
        app_origin: &str,
        request_timeout_secs: u64,
        ble_browser_mode: bool,
    ) -> Self {
        Self {
            signer_addr: signer_addr.to_string(),
            web_ui_url: web_ui_url.to_string(),
            require_challenge,
            signing_lock: Arc::new(std::sync::Mutex::new(())),
            pending_registry,
            app_origin: v11_ble::normalize_origin(app_origin),
            request_timeout_secs: request_timeout_secs.max(1),
            ble_browser_mode,
            local_http_port: 9999,
            fallback_pubkey_path: None,
            disable_browser_launch: false,
            skip_1p_protocol: false,
        }
    }

    pub fn with_local_http_port(mut self, port: u16) -> Self {
        if port >= 1024 {
            self.local_http_port = port;
        }
        self
    }

    pub fn with_fallback_pubkey_path<P: Into<std::path::PathBuf>>(mut self, path: P) -> Self {
        self.fallback_pubkey_path = Some(path.into());
        self
    }

    pub fn with_browser_launch_disabled(mut self, disabled: bool) -> Self {
        self.disable_browser_launch = disabled;
        self
    }

    pub fn with_skip_1p_protocol(mut self, skip: bool) -> Self {
        self.skip_1p_protocol = skip;
        self
    }

    fn connect(&self) -> Result<HumbledClient, AgentError> {
        HumbledClient::connect(&self.signer_addr)
            .map_err(|e| AgentError::BackendUnavailable(format!("{}: {}", self.signer_addr, e)))
    }

    fn load_ble_fallback_identities(&self) -> Result<Vec<(Vec<u8>, String)>, AgentError> {
        let mut candidates = Vec::new();
        if let Some(ref custom) = self.fallback_pubkey_path {
            candidates.push(custom.clone());
        }
        if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
            let ssh_dir = std::path::PathBuf::from(&home).join(".ssh");
            candidates.push(ssh_dir.join("humbled.pub"));
            let keys_dir = std::path::PathBuf::from(home).join(".humbled").join("keys");
            candidates.push(keys_dir.join("humbled.pub"));
            candidates.push(keys_dir.join("default.pub"));
        }

        let mut loaded = Vec::new();
        for path in candidates {
            if let Ok(contents) = std::fs::read_to_string(&path) {
                for line in contents.lines() {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 2 && parts[0] == "ssh-ed25519" {
                        if let Ok(wire_blob) = data_encoding::BASE64.decode(parts[1].as_bytes()) {
                            let comment = parts.get(2).copied().unwrap_or("humbled-ble@device");
                            if !loaded.iter().any(|(b, _)| b == &wire_blob) {
                                loaded.push((wire_blob, comment.to_string()));
                            }
                        }
                    }
                }
            }
            if !loaded.is_empty() {
                break;
            }
        }

        if loaded.is_empty() {
            Err(AgentError::BackendUnavailable(
                "No public key found at ~/.ssh/humbled.pub for BLE-only mode. Download humbled.pub from https://app.humbled.ideomind.org/onboarding and place it at ~/.ssh/humbled.pub."
                    .into(),
            ))
        } else {
            Ok(loaded)
        }
    }

    fn launch_browser_url(&self, launch_url: &str) {
        let skip_browser = self.disable_browser_launch
            || matches!(
                std::env::var("HUMBLED_NO_BROWSER").as_deref(),
                Ok("1") | Ok("true")
            );
        if skip_browser {
            return;
        }
        #[cfg(target_os = "windows")]
        {
            let launched = std::process::Command::new("explorer.exe")
                .arg(launch_url)
                .spawn();
            if launched.is_err() {
                let _ = std::process::Command::new("cmd")
                    .args(["/c", "start", "", launch_url])
                    .spawn();
            }
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("open").arg(launch_url).spawn();
        }
        #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
        {
            let _ = std::process::Command::new("xdg-open")
                .arg(launch_url)
                .spawn();
        }
    }
}

impl AgentBackend for HostedBackend {
    fn get_identities(&self) -> Result<Vec<(Vec<u8>, String)>, AgentError> {
        let client_res = self.connect();
        let mut client = match client_res {
            Ok(c) => c,
            Err(err) => {
                if self.ble_browser_mode {
                    return self.load_ble_fallback_identities();
                }
                return Err(err);
            }
        };
        if let Ok(keys_resp) = client.list_keys() {
            if !keys_resp.keys.is_empty() {
                let mut keys = keys_resp.keys;
                // Option A fallback: Prioritize user's chosen active/default key to index 0
                // When IdentityFile is not set in ~/.ssh/config, OpenSSH attempts this key first
                keys.sort_by_key(|k| {
                    if k.fingerprint == keys_resp.active_fingerprint {
                        0
                    } else {
                        1
                    }
                });
                return Ok(keys
                    .into_iter()
                    .map(|k| (k.ssh_wire_blob, k.comment))
                    .collect());
            }
        }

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
        let mut tcp_client = match self.connect() {
            Ok(c) => Some(c),
            Err(err) => {
                if self.ble_browser_mode {
                    None
                } else {
                    return Err(err);
                }
            }
        };

        let (key_fingerprint, key_comment) = if let Some(ref mut client) = tcp_client {
            let keys_resp = client
                .list_keys()
                .map_err(|e| AgentError::BackendUnavailable(e.to_string()))?;

            if let Some(matching_key) = keys_resp
                .keys
                .iter()
                .find(|k| k.ssh_wire_blob.as_slice() == wire_public_key)
            {
                (
                    matching_key.fingerprint.clone(),
                    matching_key.comment.clone(),
                )
            } else {
                // Hardware-isolated Dabao / HB02 enclaves may return an empty ListKeys
                // while sealed; fall back to GetPublicKey just like get_identities().
                let pub_resp = client
                    .call(Opcode::GetPublicKey, vec![])
                    .map_err(|e| AgentError::SigningFailed(e.to_string()))?;
                if pub_resp.status != StatusCode::Ok {
                    return Err(AgentError::KeyNotFound);
                }
                let pub_info: PublicKeyInfo = serde_json::from_slice(&pub_resp.payload)
                    .map_err(|e| AgentError::SigningFailed(e.to_string()))?;
                if pub_info.ssh_wire_blob.as_slice() != wire_public_key {
                    return Err(AgentError::KeyNotFound);
                }
                let comment = pub_info
                    .authorized_keys_line
                    .split_whitespace()
                    .nth(2)
                    .unwrap_or("dabao@humbled-chip")
                    .to_string();
                (pub_info.fingerprint, comment)
            }
        } else {
            let fallback_ids = self.load_ble_fallback_identities()?;
            let (_, comment) = fallback_ids
                .into_iter()
                .find(|(blob, _)| blob.as_slice() == wire_public_key)
                .ok_or(AgentError::KeyNotFound)?;
            (calculate_fingerprint(wire_public_key), comment)
        };

        if !self.require_challenge {
            let client = tcp_client.as_mut().ok_or_else(|| {
                AgentError::BackendUnavailable(
                    "Unprotected v0.1 bypass requires local TCP signer".into(),
                )
            })?;
            let sign_resp = client
                .sign_with_key(data, Some(&key_fingerprint))
                .map_err(|e| AgentError::SigningFailed(e.to_string()))?;
            return Ok(sign_resp.ssh_signature_blob);
        }

        // AG-04: Serialize interactive signing requests with Mutex queue so parallel calls queue gracefully
        let _guard = self
            .signing_lock
            .lock()
            .map_err(|e| AgentError::SigningFailed(format!("Lock error: {e}")))?;

        // v0.2 / v0.7 / v1.1 Challenge-Gated Signing Flow
        use sha2::{Digest, Sha256};
        let payload_digest = hex::encode(Sha256::digest(data));
        let correlation_id = v11_ble::generate_req_id();

        println!(
            "\n================================================================================"
        );
        println!("[HUMBLED AUTH] Visual Challenge Authorization Required for SSH Signing!");
        println!("[HUMBLED AUTH] Correlation ID:   {}", correlation_id);
        println!("[HUMBLED AUTH] Key Fingerprint:  {}", key_fingerprint);
        println!("[HUMBLED AUTH] Key Comment:      {}", key_comment);
        println!("[HUMBLED AUTH] Payload Digest:   {}", payload_digest);

        let now_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let (session_id, device_code, session_timeout_secs, expires_at, signer_session_active) =
            if let Some(ref mut client) = tcp_client {
                let mut begin_resp = client.begin_signing_request_with_key_and_correlation(
                    &payload_digest,
                    data.len(),
                    self.request_timeout_secs, // configurable timeout (default 60s)
                    Some(&key_fingerprint),
                    Some(&correlation_id),
                );

                // Auto-heal: If signer is busy from a stale/abandoned session, cancel it and retry immediately
                if let Err(ref e) = begin_resp {
                    let err_str = e.to_string();
                    if err_str.contains("busy") || err_str.contains("Busy") {
                        eprintln!(
                            "[HUMBLED AUTH] Stale session on signer detected, clearing for new request..."
                        );
                        let _ = client.cancel_request("");
                        std::thread::sleep(std::time::Duration::from_millis(150));
                        begin_resp = client.begin_signing_request_with_key_and_correlation(
                            &payload_digest,
                            data.len(),
                            self.request_timeout_secs,
                            Some(&key_fingerprint),
                            Some(&correlation_id),
                        );
                    }
                }

                let begin_resp = begin_resp.map_err(|e| {
                    AgentError::SigningFailed(format!("Failed to initiate challenge: {e}"))
                })?;

                let timeout_secs = begin_resp.timeout_secs.max(self.request_timeout_secs);
                (
                    begin_resp.session_id,
                    begin_resp.device_code,
                    timeout_secs,
                    begin_resp.expires_at,
                    true,
                )
            } else {
                // Pure browser-mediated BLE signing without requiring local TCP signer
                (
                    format!("ble-{}", &correlation_id[4..12]),
                    String::new(),
                    self.request_timeout_secs,
                    now_secs + self.request_timeout_secs,
                    false,
                )
            };

        let frag_token = self
            .pending_registry
            .begin_with_1p(
                correlation_id.clone(),
                key_fingerprint.clone(),
                wire_public_key.to_vec(),
                data.to_vec(),
                std::time::Duration::from_secs(session_timeout_secs),
                if signer_session_active {
                    Some(session_id.clone())
                } else {
                    None
                },
                self.skip_1p_protocol,
            )
            .map_err(|e| AgentError::SigningFailed(e.to_string()))?;

        let base_web_url = self.web_ui_url.trim_end_matches('/');
        let device_url = format!("{}/oauth/device", base_web_url);
        let launch_url = if self.ble_browser_mode {
            v11_ble::build_sign_fragment_url_with_port(
                &self.app_origin,
                &correlation_id,
                &frag_token,
                self.local_http_port,
            )
        } else if device_code.is_empty() {
            format!("{}/?session={}", base_web_url, session_id)
        } else {
            format!("{}?code={}", device_url, device_code)
        };
        // HMB-2026-018: Never persist or log the single-use `tok=` secret to disk or TTYs.
        let safe_display_url = if self.ble_browser_mode {
            v11_ble::build_redacted_sign_url(&self.app_origin, &correlation_id)
        } else {
            launch_url.clone()
        };
        let formatted_code = if device_code.len() == 6 {
            format!("{}-{}", &device_code[..3], &device_code[3..])
        } else {
            device_code.clone()
        };

        let active_info = serde_json::json!({
            "session_id": session_id,
            "device_code": device_code,
            "formatted_code": formatted_code,
            "device_url": device_url,
            "auth_url": safe_display_url,
            "correlation_id": correlation_id,
            "payload_digest": payload_digest,
            "key_fingerprint": key_fingerprint,
            "key_comment": key_comment,
            "timeout_secs": session_timeout_secs,
            "expires_at": expires_at,
            "ble_browser_mode": self.ble_browser_mode,
            "status": "pending",
            "timestamp": now_secs,
        });
        let _ = std::fs::create_dir_all(".ai");
        let _ = std::fs::write(".ai/humbled_active_session.json", active_info.to_string());

        let home_session_path = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .ok()
            .map(|h| {
                std::path::PathBuf::from(h)
                    .join(".humbled")
                    .join("active_session.json")
            });
        if let Some(ref p) = home_session_path {
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(p, active_info.to_string());
        }

        println!("[HUMBLED AUTH] Active Session: {}", session_id);
        if !device_code.is_empty() {
            println!(
                "[HUMBLED AUTH] One-Time Device Code: {} (single-use, expires in {}s)",
                formatted_code, session_timeout_secs
            );
            println!(
                "[HUMBLED AUTH] Open {} and enter code, or visit:",
                device_url
            );
        } else {
            println!("[HUMBLED AUTH] Please open in your browser to complete authorization:");
        }
        println!("               ==> {}", safe_display_url);
        println!(
            "================================================================================"
        );

        CURRENT_CLIENT_TTY.with(|cell| {
            if let Some(ref tty_path) = *cell.borrow() {
                if let Ok(mut tty) = std::fs::OpenOptions::new().write(true).open(tty_path) {
                    let _ = writeln!(
                        tty,
                        "\n[HUMBLED AUTH] Complete authorization in your browser:\n  ==> {}",
                        safe_display_url
                    );
                }
            }
        });

        self.launch_browser_url(&launch_url);

        let start_time = std::time::Instant::now();
        let timeout = std::time::Duration::from_secs(session_timeout_secs);
        let mut announced_1p_auth = false;

        let signing_result = (|| -> Result<Vec<u8>, AgentError> {
            loop {
                if let Some(verified_sig) = self
                    .pending_registry
                    .take_verified_signature(&correlation_id)
                {
                    println!(
                        "[HUMBLED AUTH] Verified signature received via local server / paste fallback."
                    );
                    if let Some(ref mut client) = tcp_client {
                        if signer_session_active {
                            let _ = client.cancel_request(&session_id);
                        }
                    }
                    return Ok(verified_sig);
                }

                if start_time.elapsed() > timeout {
                    println!(
                        "[HUMBLED AUTH] Visual challenge authorization timed out ({}s limit). Session cancelled.",
                        session_timeout_secs
                    );
                    return Err(AgentError::SigningFailed(format!(
                        "Visual challenge authorization timed out ({}s limit)",
                        session_timeout_secs
                    )));
                }

                std::thread::sleep(std::time::Duration::from_millis(250));

                if signer_session_active {
                    if let Some(ref mut client) = tcp_client {
                        let status = client.get_session_status(&session_id).map_err(|e| {
                            AgentError::SigningFailed(format!("Session status check failed: {e}"))
                        })?;

                        match status.state {
                            SessionState::Authorized => {
                                if self.ble_browser_mode {
                                    if !announced_1p_auth {
                                        println!(
                                            "[HUMBLED AUTH] 1P* visual challenge authorized! Waiting for hardware BLE signature..."
                                        );
                                        announced_1p_auth = true;
                                    }
                                } else {
                                    println!(
                                        "[HUMBLED AUTH] Microkernel verification succeeded! Signing payload..."
                                    );
                                    break;
                                }
                            }
                            SessionState::Failed => {
                                println!("[HUMBLED AUTH] Visual challenge failed: authorization denied by microkernel.");
                                return Err(AgentError::SigningFailed(
                                    "Visual challenge authorization denied".into(),
                                ));
                            }
                            SessionState::Expired => {
                                println!("[HUMBLED AUTH] Visual challenge session expired.");
                                return Err(AgentError::SigningFailed(
                                    "Visual challenge session expired".into(),
                                ));
                            }
                            SessionState::Cancelled => {
                                println!("[HUMBLED AUTH] Visual challenge cancelled by user.");
                                return Err(AgentError::SigningFailed(
                                    "Visual challenge cancelled".into(),
                                ));
                            }
                            SessionState::Pending | SessionState::Challenging => {}
                            SessionState::Completed | SessionState::Signing => {
                                println!("[HUMBLED AUTH] Authorization already consumed.");
                                return Err(AgentError::SigningFailed(
                                    "Authorization already consumed".into(),
                                ));
                            }
                        }
                    }
                }
            }

            let client = tcp_client.as_mut().ok_or_else(|| {
                AgentError::SigningFailed("No active TCP signer for post-challenge sign".into())
            })?;
            let sign_resp = client
                .sign_with_key(data, Some(&key_fingerprint))
                .map_err(|e| AgentError::SigningFailed(format!("Signing failed: {e}")))?;

            v11_ble::verify_ssh_ed25519_signature(
                wire_public_key,
                data,
                &sign_resp.ssh_signature_blob,
            )
            .map_err(|e| AgentError::SigningFailed(format!("Agent verification failed: {e}")))?;

            println!("[HUMBLED AUTH] Signature generated and returned to OpenSSH client.");
            Ok(sign_resp.ssh_signature_blob)
        })();

        self.pending_registry.clear(&correlation_id);

        // AG-08: Abandoned/disconnected connection handling — cancel backend session if failed
        if signing_result.is_err() && signer_session_active {
            if let Some(ref mut client) = tcp_client {
                let _ = client.cancel_request(&session_id);
            }
        }

        let final_status = if signing_result.is_ok() {
            "authorized"
        } else {
            "denied"
        };
        let done_info = serde_json::json!({
            "session_id": session_id,
            "device_code": device_code,
            "status": final_status,
            "timestamp": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
        });
        let _ = std::fs::write(".ai/humbled_active_session.json", done_info.to_string());
        if let Some(ref p) = home_session_path {
            let _ = std::fs::write(p, done_info.to_string());
        }

        signing_result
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

            // AG-07: Reject unsupported flags for Ed25519
            if (flags & 0xFFFFFFF8) != 0 {
                eprintln!("[WARN] Unsupported flags {:#x} in sign request", flags);
                return build_failure_packet();
            }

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

        // AG-06: Reject unsupported mutation/lock requests cleanly
        SSH_AGENTC_ADD_IDENTITY
        | SSH_AGENTC_REMOVE_IDENTITY
        | SSH_AGENTC_REMOVE_ALL_IDENTITIES
        | SSH_AGENTC_ADD_ID_CONSTRAINED
        | SSH_AGENTC_ADD_SMARTCARD_KEY
        | SSH_AGENTC_REMOVE_SMARTCARD_KEY
        | SSH_AGENTC_LOCK
        | SSH_AGENTC_UNLOCK
        | SSH_AGENTC_ADD_SMARTCARD_KEY_CONSTRAINED
        | SSH_AGENTC_EXTENSION => {
            eprintln!(
                "[INFO] Unsupported mutation/lock request (opcode {msg_type}): keys are hardware-isolated in Dabao enclave."
            );
            build_failure_packet()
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

    #[test]
    fn test_v07_mutation_requests_rejected_cleanly() {
        let mock = MockBackend::new("test");
        let mutation_opcodes = [
            SSH_AGENTC_ADD_IDENTITY,
            SSH_AGENTC_REMOVE_IDENTITY,
            SSH_AGENTC_REMOVE_ALL_IDENTITIES,
            SSH_AGENTC_LOCK,
            SSH_AGENTC_UNLOCK,
            SSH_AGENTC_ADD_ID_CONSTRAINED,
        ];
        for op in mutation_opcodes {
            let req = vec![op, 0, 0, 0];
            let resp = process_agent_request(&mock, &req);
            assert_eq!(
                resp,
                vec![SSH_AGENT_FAILURE],
                "Opcode {op} must fail closed"
            );
        }
    }

    #[test]
    fn test_v07_unsupported_flags_rejected() {
        let mock = MockBackend::new("test");
        let identities = mock.get_identities().unwrap();
        let (pubkey, _) = &identities[0];

        let mut sign_req = vec![SSH_AGENTC_SIGN_REQUEST];
        write_ssh_string(&mut sign_req, pubkey).unwrap();
        write_ssh_string(&mut sign_req, b"test-data").unwrap();
        sign_req.extend_from_slice(&0x80u32.to_be_bytes()); // invalid flags

        let resp = process_agent_request(&mock, &sign_req);
        assert_eq!(resp, vec![SSH_AGENT_FAILURE]);
    }

    #[test]
    fn test_v07_oversized_packet_rejected() {
        // Construct packet header with length 300KB
        let len = (300 * 1024u32).to_be_bytes();
        let mut cursor = Cursor::new(len.to_vec());
        let res = read_agent_packet(&mut cursor);
        assert!(res.is_err());
        assert_eq!(res.unwrap_err().kind(), io::ErrorKind::InvalidData);
    }
}
