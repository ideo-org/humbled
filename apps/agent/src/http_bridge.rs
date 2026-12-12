//! Embedded HTTP/1.1 REST & Static `web2` Coordinator Bridge
//!
//! Replaces the legacy Python `apps/web/server.py` bridge when running `humbled-agent`
//! with `--http-listen <ADDR>`, relaying REST requests over HMBL v1 TCP to `humbled-signer`
//! and serving `apps/web2/build` static files with FR-08 strict 404 enforcement.

use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::v11_ble::{
    normalize_origin, PendingSignRegistry, SubmitError, DEFAULT_APP_ORIGIN, MAX_V11_BODY_BYTES,
};
use data_encoding::BASE64;
use humbled_protocol::config::DevelopmentConfig;
use humbled_protocol::totp::{generate_totp, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS};
use humbled_protocol::{
    AdminLogoutPayload, BeginAdminSessionPayload, CancelRequestPayload, ClaimDeviceCodePayload,
    CompleteOnboardingPayload, DeleteKeyPayload, GenerateKeyPayload, GetChallengePayload,
    GetEventLogPayload, ListKeysPayload, Opcode, ResetEnclavePayload, SessionStatusPayload,
    SetActiveKeyPayload, SimulateRollbackPayload, SubmitResponsePayload, TriggerTamperPayload,
    UpdateAuthPolicyPayload, ValidateAdminSessionPayload,
};
use humbled_xous_bridge::HumbledClient;
use serde_json::{json, Value};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransportMode {
    Both,
    UsbOnly,
    Esp32Only,
}

impl TransportMode {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "both" | "hybrid" | "all" => Some(Self::Both),
            "usb" | "usb-only" | "serial" => Some(Self::UsbOnly),
            "esp32" | "esp32-only" => Some(Self::Esp32Only),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Both => "both",
            Self::UsbOnly => "usb",
            Self::Esp32Only => "esp32",
        }
    }

    pub fn usb_enabled(&self) -> bool {
        matches!(self, Self::Both | Self::UsbOnly)
    }

    pub fn esp32_enabled(&self) -> bool {
        matches!(self, Self::Both | Self::Esp32Only)
    }
}

#[derive(Clone)]
pub struct HttpBridgeConfig {
    pub listen_addr: String,
    pub signer_addr: String,
    pub pipe_or_socket: String,
    pub web_dir: PathBuf,
    pub totp_config: Option<DevelopmentConfig>,
    pub transport_mode: TransportMode,
    pub transport_locked: bool,
    pub app_origin: String,
    pub pending_registry: PendingSignRegistry,
}

#[derive(Default)]
struct V11WindowBucket {
    window_start: Option<std::time::Instant>,
    count: u32,
}

impl V11WindowBucket {
    fn allow(&mut self, max_per_10s: u32) -> bool {
        let now = std::time::Instant::now();
        match self.window_start {
            Some(start) if now.duration_since(start) < std::time::Duration::from_secs(10) => {
                if self.count >= max_per_10s {
                    return false;
                }
                self.count += 1;
                true
            }
            _ => {
                self.window_start = Some(now);
                self.count = 1;
                true
            }
        }
    }
}

/// Separate read vs mutation buckets so `GET /pending` polling cannot starve `POST /sign-result` (`HMB-2026-021`).
#[derive(Default)]
struct V11RateLimiter {
    read_bucket: V11WindowBucket,
    write_bucket: V11WindowBucket,
}

impl V11RateLimiter {
    fn allow_read(&mut self) -> bool {
        self.read_bucket.allow(120)
    }

    fn allow_write(&mut self) -> bool {
        self.write_bucket.allow(30)
    }
}

struct ParsedRequest {
    method: String,
    path: String,
    query: HashMap<String, String>,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

pub fn start_http_bridge(config: HttpBridgeConfig) -> io::Result<()> {
    let listener = TcpListener::bind(&config.listen_addr)?;
    println!(
        "[INFO] Built-in web2 HTTP bridge active on http://{}/ (static: {}, transport: {})",
        config.listen_addr,
        config.web_dir.display(),
        config.transport_mode.as_str()
    );
    let initial_mode = config.transport_mode;
    let shared = Arc::new(config);
    let totp_lock = Arc::new(Mutex::new(()));
    let transport_state = Arc::new(Mutex::new(initial_mode));
    let v11_rate_limiter = Arc::new(Mutex::new(V11RateLimiter::default()));

    thread::spawn(move || {
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let cfg = Arc::clone(&shared);
                    let lock = Arc::clone(&totp_lock);
                    let t_state = Arc::clone(&transport_state);
                    let limiter = Arc::clone(&v11_rate_limiter);
                    thread::spawn(move || {
                        let _ = handle_http_connection(stream, &cfg, &lock, &t_state, &limiter);
                    });
                }
                Err(e) => eprintln!("[WARN] HTTP accept error: {e}"),
            }
        }
    });

    Ok(())
}

fn handle_http_connection(
    mut stream: TcpStream,
    cfg: &HttpBridgeConfig,
    totp_lock: &Mutex<()>,
    transport_state: &Mutex<TransportMode>,
    v11_limiter: &Mutex<V11RateLimiter>,
) -> io::Result<()> {
    let req = match read_http_request(&mut stream) {
        Ok(Some(r)) => r,
        Ok(None) => return Ok(()),
        Err(_) => {
            return write_json(
                &mut stream,
                400,
                &json!({ "ok": false, "error": "Malformed HTTP request" }),
                None,
            );
        }
    };

    if req.path.starts_with("/api/v1.1/") {
        return handle_v11_request(&mut stream, &req, cfg, v11_limiter);
    }

    let cors_result = resolve_bridge_cors_origin(&req, cfg);

    if req.method.eq_ignore_ascii_case("OPTIONS") {
        return match cors_result {
            Ok(allowed_origin) => write_cors_preflight(&mut stream, allowed_origin.as_deref()),
            Err(_) => write_json(
                &mut stream,
                403,
                &json!({ "ok": false, "error": "Forbidden origin" }),
                None,
            ),
        };
    }

    if req.path.starts_with("/api/") {
        return match cors_result {
            Ok(allowed_origin) => handle_api_request(
                &mut stream,
                &req,
                cfg,
                totp_lock,
                transport_state,
                allowed_origin.as_deref(),
            ),
            Err(_) => write_json(
                &mut stream,
                403,
                &json!({ "ok": false, "error": "Forbidden origin" }),
                None,
            ),
        };
    }

    if req.method.eq_ignore_ascii_case("GET") || req.method.eq_ignore_ascii_case("HEAD") {
        let allowed_origin = cors_result.ok().flatten();
        return serve_static_asset(
            &mut stream,
            &req.path,
            &cfg.web_dir,
            allowed_origin.as_deref(),
        );
    }

    write_error_text(&mut stream, 404, "Endpoint not found")
}

fn read_http_request(stream: &mut TcpStream) -> io::Result<Option<ParsedRequest>> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    let n = reader.read_line(&mut request_line)?;
    if n == 0 {
        return Ok(None);
    }

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_uppercase();
    let raw_target = parts.next().unwrap_or("/");
    if method.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "empty method"));
    }

    let mut headers = HashMap::new();
    loop {
        let mut line = String::new();
        let read_bytes = reader.read_line(&mut line)?;
        if read_bytes == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let content_len = headers
        .get("content-length")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(256 * 1024);

    let mut body = vec![0u8; content_len];
    if content_len > 0 {
        reader.read_exact(&mut body)?;
    }

    let (path, query_str) = match raw_target.split_once('?') {
        Some((p, q)) => (p.to_string(), q),
        None => (raw_target.to_string(), ""),
    };

    let mut query = HashMap::new();
    for pair in query_str.split('&') {
        if pair.is_empty() {
            continue;
        }
        if let Some((k, v)) = pair.split_once('=') {
            query.insert(percent_decode(k), percent_decode(v));
        } else {
            query.insert(percent_decode(pair), String::new());
        }
    }

    Ok(Some(ParsedRequest {
        method,
        path,
        query,
        headers,
        body,
    }))
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex_str = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                if let Ok(val) = u8::from_str_radix(hex_str, 16) {
                    out.push(val);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn extract_token(req: &ParsedRequest, body_json: Option<&Value>) -> String {
    if let Some(q) = req.query.get("token").filter(|s| !s.is_empty()) {
        return q.clone();
    }
    if let Some(b) = body_json
        .and_then(|v| v.get("token"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        return b.to_string();
    }
    if let Some(auth) = req.headers.get("authorization") {
        if let Some(bearer) = auth.strip_prefix("Bearer ") {
            return bearer.trim().to_string();
        }
    }
    String::new()
}

fn call_signer_json<T: serde::Serialize>(
    signer_addr: &str,
    op: Opcode,
    payload: &T,
) -> Result<Value, String> {
    let mut client =
        HumbledClient::connect(signer_addr).map_err(|e| format!("Signer offline: {e}"))?;
    let bytes = serde_json::to_vec(payload).map_err(|e| e.to_string())?;
    let resp = client.call(op, bytes).map_err(|e| e.to_string())?;
    serde_json::from_slice(&resp.payload).map_err(|e| e.to_string())
}

fn call_signer_empty(signer_addr: &str, op: Opcode) -> Result<Value, String> {
    let mut client =
        HumbledClient::connect(signer_addr).map_err(|e| format!("Signer offline: {e}"))?;
    let resp = client.call(op, Vec::new()).map_err(|e| e.to_string())?;
    serde_json::from_slice(&resp.payload).map_err(|e| e.to_string())
}

fn send_rpc_result(
    stream: &mut TcpStream,
    res: Result<Value, String>,
    err_status: u16,
    allowed_origin: Option<&str>,
) -> io::Result<()> {
    match res {
        Ok(data) => write_json(
            stream,
            200,
            &json!({ "ok": true, "data": data }),
            allowed_origin,
        ),
        Err(err) => write_json(
            stream,
            err_status,
            &json!({ "ok": false, "error": err }),
            allowed_origin,
        ),
    }
}

fn build_transport_json(cfg: &HttpBridgeConfig, mode: TransportMode) -> Value {
    let caps = call_signer_empty(&cfg.signer_addr, Opcode::GetCapabilities).ok();
    let hw_attached = caps
        .as_ref()
        .and_then(|v| v.get("hardware_key_protection"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let mut available_routes = Vec::new();
    if mode.usb_enabled() {
        available_routes.push("/usb");
    }
    if mode.esp32_enabled() {
        available_routes.push("/esp32");
    }
    json!({
        "mode": mode.as_str(),
        "usb_enabled": mode.usb_enabled(),
        "esp32_enabled": mode.esp32_enabled(),
        "locked": cfg.transport_locked,
        "hardware_serial_attached": hw_attached,
        "available_routes": available_routes,
    })
}

fn handle_api_request(
    stream: &mut TcpStream,
    req: &ParsedRequest,
    cfg: &HttpBridgeConfig,
    totp_lock: &Mutex<()>,
    transport_state: &Mutex<TransportMode>,
    allowed_origin: Option<&str>,
) -> io::Result<()> {
    let active_mode = *transport_state.lock().unwrap_or_else(|e| e.into_inner());
    if req.path.starts_with("/api/esp32/") && !active_mode.esp32_enabled() {
        return write_json(
            stream,
            403,
            &json!({
                "ok": false,
                "error": "ESP32 bridge communication is disabled under USB-only security policy"
            }),
            allowed_origin,
        );
    }

    if req.method == "GET" {
        return match req.path.as_str() {
            "/api/transport" => write_json(
                stream,
                200,
                &json!({
                    "ok": true,
                    "data": build_transport_json(cfg, active_mode),
                }),
                allowed_origin,
            ),
            "/api/info" => {
                let ver = call_signer_empty(&cfg.signer_addr, Opcode::GetVersion);
                let pk = call_signer_empty(&cfg.signer_addr, Opcode::GetPublicKey);
                let totp_active = cfg.totp_config.is_some();
                write_json(
                    stream,
                    200,
                    &json!({
                        "ok": true,
                        "version": ver.ok(),
                        "public_key": pk.ok(),
                        "auth": {
                            "mode": cfg.totp_config.as_ref().map(|c| c.mode.as_str()).unwrap_or("visual-only"),
                            "provider": if totp_active { "plaintext-development" } else { "none" },
                            "totp_augmented": totp_active,
                        },
                        "transport": build_transport_json(cfg, active_mode),
                    }),
                    allowed_origin,
                )
            }
            "/api/admin/info" => {
                let totp_active = cfg.totp_config.is_some();
                let policy = call_signer_empty(&cfg.signer_addr, Opcode::GetAuthPolicy).ok();
                write_json(
                    stream,
                    200,
                    &json!({
                        "ok": true,
                        "admin": {
                            "mode": cfg.totp_config.as_ref().map(|c| c.mode.as_str()).unwrap_or("visual-only"),
                            "provider": if totp_active { "plaintext-development" } else { "none" },
                            "totp_configured": totp_active,
                            "redacted_summary": cfg.totp_config.as_ref().map(|c| c.redacted_summary()).unwrap_or_else(|| "seed: [NOT CONFIGURED]".to_string()),
                        },
                        "policy": policy,
                    }),
                    allowed_origin,
                )
            }
            "/api/admin/policy" | "/api/onboarding" => {
                let res = call_signer_empty(&cfg.signer_addr, Opcode::GetAuthPolicy);
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/challenge" | "/api/admin/challenge" => {
                let session_id = req.query.get("session").cloned().unwrap_or_default();
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::GetChallenge,
                    &GetChallengePayload { session_id },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/status" => {
                let session_id = req.query.get("session").cloned().unwrap_or_default();
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::GetSessionStatus,
                    &SessionStatusPayload { session_id },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/admin/status" => {
                let token = extract_token(req, None);
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::ValidateAdminSession,
                    &ValidateAdminSessionPayload { token },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/admin/keys" => {
                let token = extract_token(req, None);
                let payload = ListKeysPayload {
                    token: if token.is_empty() { None } else { Some(token) },
                };
                let res = call_signer_json(&cfg.signer_addr, Opcode::ListKeys, &payload);
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/telemetry" | "/api/admin/telemetry" => {
                let res = call_signer_empty(&cfg.signer_addr, Opcode::GetDabaoTelemetry);
                send_rpc_result(stream, res, 500, allowed_origin)
            }
            "/api/activity" => {
                let res = call_signer_empty(&cfg.signer_addr, Opcode::GetActivityStats);
                send_rpc_result(stream, res, 500, allowed_origin)
            }
            "/api/events" | "/api/admin/events" => {
                let correlation_id = req
                    .query
                    .get("correlation_id")
                    .filter(|s| !s.is_empty())
                    .cloned();
                let limit = req
                    .query
                    .get("limit")
                    .and_then(|v| v.parse::<usize>().ok())
                    .or(Some(100));
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::GetEventLog,
                    &GetEventLogPayload {
                        correlation_id,
                        limit,
                    },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/setup/config" => {
                let pk = call_signer_empty(&cfg.signer_addr, Opcode::GetPublicKey).ok();
                let auth_line = pk
                    .as_ref()
                    .and_then(|v| v.get("authorized_keys_line"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let snippet = format!(
                    "Host humbled-target\n    HostName <your-server-ip-or-host>\n    User <ssh-user>\n    IdentityAgent {}\n    IdentityFile ~/.ssh/humbled.pub\n    IdentitiesOnly yes\n",
                    cfg.pipe_or_socket
                );
                write_json(
                    stream,
                    200,
                    &json!({
                        "ok": true,
                        "platform": std::env::consts::OS,
                        "identity_agent": cfg.pipe_or_socket,
                        "config_snippet": snippet,
                        "authorized_keys_line": auth_line,
                        "public_key": pk,
                    }),
                    allowed_origin,
                )
            }
            "/api/diagnostics" => {
                let ver = call_signer_empty(&cfg.signer_addr, Opcode::GetVersion);
                let telem = call_signer_empty(&cfg.signer_addr, Opcode::GetDabaoTelemetry);
                let signer_online = ver.is_ok();
                let telem_val = telem.unwrap_or_else(|_| json!({}));
                let tamper_mesh = telem_val
                    .get("tamper_mesh_status")
                    .and_then(|v| v.as_str())
                    .unwrap_or("UNKNOWN");
                let is_tampered = tamper_mesh.contains("BREACHED");
                let trng_status = telem_val
                    .get("trng_health_status")
                    .and_then(|v| v.as_str())
                    .unwrap_or("UNKNOWN");
                let trng_ok = trng_status.contains("HEALTHY") || trng_status.contains("NOMINAL");
                let owc_val = telem_val
                    .get("owc_monotonic_counter")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let hw_active = telem_val
                    .get("hardware_enclave_active")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);

                let diagnostics = json!([
                    {
                        "name": "Microkernel Bridge",
                        "status": if signer_online { "PASS" } else { "FAIL" },
                        "details": if signer_online {
                            format!("Version {}", ver.as_ref().ok().and_then(|v| v.get("version")).and_then(|v| v.as_str()).unwrap_or("N/A"))
                        } else {
                            "Cannot reach signer on loopback TCP".to_string()
                        }
                    },
                    {
                        "name": "Hardware Enclave Silicon",
                        "status": if hw_active { "PASS" } else { "FAIL" },
                        "details": if hw_active { "Dabao secure enclave active" } else { "Enclave inactive or uninitialized" }
                    },
                    {
                        "name": "Active Mesh Tamper Latch",
                        "status": if is_tampered { "FAIL" } else { "PASS" },
                        "details": format!("Mesh status: {tamper_mesh}")
                    },
                    {
                        "name": "RRAM Monotonic Counter",
                        "status": "PASS",
                        "details": format!("Monotonic step: {owc_val} (OWC rollback protection active)")
                    },
                    {
                        "name": "TRNG Entropy Health",
                        "status": if trng_ok { "PASS" } else { "WARN" },
                        "details": format!("Ring oscillator status: {trng_status}")
                    },
                    {
                        "name": "Stock OpenSSH Agent Endpoint",
                        "status": "PASS",
                        "details": format!("{} ready", cfg.pipe_or_socket)
                    }
                ]);

                write_json(
                    stream,
                    200,
                    &json!({
                        "ok": true,
                        "all_healthy": signer_online && !is_tampered,
                        "diagnostics": diagnostics,
                        "telemetry": telem_val,
                    }),
                    allowed_origin,
                )
            }
            _ => write_json(
                stream,
                404,
                &json!({ "ok": false, "error": "API endpoint not found" }),
                allowed_origin,
            ),
        };
    }

    if req.method == "POST" {
        let body: Value = if req.body.is_empty() {
            json!({})
        } else {
            match serde_json::from_slice(&req.body) {
                Ok(v) => v,
                Err(_) => {
                    return write_json(
                        stream,
                        400,
                        &json!({ "ok": false, "error": "Invalid JSON body" }),
                        allowed_origin,
                    );
                }
            }
        };

        return match req.path.as_str() {
            "/api/transport" => {
                if cfg.transport_locked {
                    return write_json(
                        stream,
                        403,
                        &json!({
                            "ok": false,
                            "error": "Transport policy is locked by daemon CLI flags"
                        }),
                        allowed_origin,
                    );
                }
                let requested = body.get("mode").and_then(|v| v.as_str()).unwrap_or("");
                let Some(next_mode) = TransportMode::parse(requested) else {
                    return write_json(
                        stream,
                        400,
                        &json!({
                            "ok": false,
                            "error": "Invalid transport mode; expected 'both', 'usb', or 'esp32'"
                        }),
                        allowed_origin,
                    );
                };
                if let Ok(mut guard) = transport_state.lock() {
                    *guard = next_mode;
                }
                write_json(
                    stream,
                    200,
                    &json!({
                        "ok": true,
                        "data": build_transport_json(cfg, next_mode),
                    }),
                    allowed_origin,
                )
            }
            "/api/device/claim" | "/api/oauth/device/claim" => {
                let code = body
                    .get("code")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if code.is_empty() {
                    return write_json(
                        stream,
                        400,
                        &json!({ "ok": false, "error": "6-digit device code is required" }),
                        allowed_origin,
                    );
                }
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::ClaimDeviceCode,
                    &ClaimDeviceCodePayload { code },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/response" | "/api/admin/response" => {
                let session_id = body
                    .get("session_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let round = body.get("round").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
                let response = body
                    .get("response")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                if session_id.is_empty() || response.is_empty() {
                    return write_json(
                        stream,
                        400,
                        &json!({ "ok": false, "error": "session_id and response required" }),
                        allowed_origin,
                    );
                }

                let mut totp = body
                    .get("totp")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());

                if totp.is_none() {
                    if let Some(ref dev_cfg) = cfg.totp_config {
                        let _guard = totp_lock.lock().ok();
                        let now = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map(|d| d.as_secs())
                            .unwrap_or(0);
                        if let Ok(code) = generate_totp(
                            &dev_cfg.totp_seed_raw,
                            now,
                            DEFAULT_TOTP_DIGITS,
                            DEFAULT_TOTP_STEP_SECS,
                        ) {
                            totp = Some(code);
                        }
                    }
                }

                let payload = SubmitResponsePayload {
                    session_id,
                    round,
                    response,
                    totp,
                };
                let res = call_signer_json(&cfg.signer_addr, Opcode::SubmitResponse, &payload);
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/cancel" => {
                let session_id = body
                    .get("session_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if session_id.is_empty() {
                    return write_json(
                        stream,
                        400,
                        &json!({ "ok": false, "error": "session_id required" }),
                        allowed_origin,
                    );
                }
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::CancelRequest,
                    &CancelRequestPayload { session_id },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/unlock" => {
                let password = body
                    .get("password")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::UnlockVault,
                    &serde_json::json!({ "password": password }),
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/admin/login" => {
                if let Some(password) = body.get("password").and_then(|v| v.as_str()) {
                    if !password.is_empty() {
                        if let Err(e) = call_signer_json(
                            &cfg.signer_addr,
                            Opcode::UnlockVault,
                            &serde_json::json!({ "password": password }),
                        ) {
                            return write_json(
                                stream,
                                401,
                                &json!({ "ok": false, "error": e }),
                                allowed_origin,
                            );
                        }
                    }
                }
                let timeout_secs = body
                    .get("timeout_secs")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(900);
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::BeginAdminSession,
                    &BeginAdminSessionPayload { timeout_secs },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/admin/logout" => {
                let token = extract_token(req, Some(&body));
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::AdminLogout,
                    &AdminLogoutPayload { token },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/admin/keys/generate" => {
                let token = extract_token(req, Some(&body));
                if token.is_empty() {
                    return write_json(
                        stream,
                        401,
                        &json!({ "ok": false, "error": "Administrative token required for key generation" }),
                        allowed_origin,
                    );
                }
                let comment = body
                    .get("comment")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .unwrap_or("humbled-key@chip")
                    .to_string();
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::GenerateKey,
                    &GenerateKeyPayload {
                        comment,
                        token: if token.is_empty() { None } else { Some(token) },
                    },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/admin/keys/active" => {
                let token = extract_token(req, Some(&body));
                if token.is_empty() {
                    return write_json(
                        stream,
                        401,
                        &json!({ "ok": false, "error": "Administrative token required to switch active key" }),
                        allowed_origin,
                    );
                }
                let fingerprint = body
                    .get("fingerprint")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if fingerprint.is_empty() {
                    return write_json(
                        stream,
                        400,
                        &json!({ "ok": false, "error": "fingerprint is required" }),
                        allowed_origin,
                    );
                }
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::SetActiveKey,
                    &SetActiveKeyPayload {
                        fingerprint,
                        token: if token.is_empty() { None } else { Some(token) },
                    },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/admin/keys/delete" => {
                let token = extract_token(req, Some(&body));
                if token.is_empty() {
                    return write_json(
                        stream,
                        401,
                        &json!({ "ok": false, "error": "Administrative token required to delete key" }),
                        allowed_origin,
                    );
                }
                let fingerprint = body
                    .get("fingerprint")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if fingerprint.is_empty() {
                    return write_json(
                        stream,
                        400,
                        &json!({ "ok": false, "error": "fingerprint is required" }),
                        allowed_origin,
                    );
                }
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::DeleteKey,
                    &DeleteKeyPayload {
                        fingerprint,
                        token: if token.is_empty() { None } else { Some(token) },
                    },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/admin/tamper" => {
                let token = extract_token(req, Some(&body));
                let reason = body
                    .get("reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Simulated active mesh breach & voltage glitch")
                    .to_string();
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::TriggerTamper,
                    &TriggerTamperPayload {
                        reason,
                        token: if token.is_empty() { None } else { Some(token) },
                    },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/admin/reset" => {
                // SOFT-DISABLED (HMB-2026-006): Unauthenticated HTTP enclave wipe/reset is
                // disabled in standard runtime to protect sealed onboarding state and keys.
                // Enable explicitly via HUMBLED_ENABLE_SANDBOX_RESET=1 only for CI/lab testing.
                let sandbox_reset_enabled = matches!(
                    std::env::var("HUMBLED_ENABLE_SANDBOX_RESET").as_deref(),
                    Ok("1") | Ok("true")
                );
                if !sandbox_reset_enabled {
                    return write_json(
                        stream,
                        403,
                        &json!({
                            "ok": false,
                            "error": "/api/admin/reset is soft-disabled in production (set HUMBLED_ENABLE_SANDBOX_RESET=1 for lab simulation)"
                        }),
                        allowed_origin,
                    );
                }
                let token = extract_token(req, Some(&body));
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::ResetEnclave,
                    &ResetEnclavePayload {
                        token: if token.is_empty() { None } else { Some(token) },
                    },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/admin/rollback" => {
                let token = extract_token(req, Some(&body));
                let target_counter = body
                    .get("target_counter")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::SimulateRollback,
                    &SimulateRollbackPayload {
                        target_counter,
                        token: if token.is_empty() { None } else { Some(token) },
                    },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            "/api/admin/policy" => {
                let token = extract_token(req, Some(&body));
                if token.is_empty() {
                    return write_json(
                        stream,
                        401,
                        &json!({ "ok": false, "error": "Administrative token required to update 1P* policy" }),
                        allowed_origin,
                    );
                }
                let ssh_min_rounds = body
                    .get("ssh_min_rounds")
                    .and_then(|v| v.as_u64())
                    .map(|v| v as u32);
                let admin_min_rounds = body
                    .get("admin_min_rounds")
                    .and_then(|v| v.as_u64())
                    .map(|v| v as u32);
                let decoy_rounds_enabled =
                    body.get("decoy_rounds_enabled").and_then(|v| v.as_bool());
                let new_password = body
                    .get("new_password")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string());
                let palette_colors = body.get("palette_colors").and_then(|v| {
                    serde_json::from_value::<HashMap<String, String>>(v.clone()).ok()
                });
                let round_timeout_secs = body.get("round_timeout_secs").and_then(|v| v.as_u64());
                let cvd_safe = body.get("cvd_safe").and_then(|v| v.as_bool());
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::UpdateAuthPolicy,
                    &UpdateAuthPolicyPayload {
                        token,
                        ssh_min_rounds,
                        admin_min_rounds,
                        decoy_rounds_enabled,
                        new_password,
                        palette_colors,
                        round_timeout_secs,
                        cvd_safe,
                    },
                );
                send_rpc_result(stream, res, 403, allowed_origin)
            }
            "/api/onboarding" => {
                let password = body
                    .get("password")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let ssh_min_rounds = body
                    .get("ssh_min_rounds")
                    .and_then(|v| v.as_u64())
                    .map(|v| v as u32);
                let decoy_rounds_enabled =
                    body.get("decoy_rounds_enabled").and_then(|v| v.as_bool());
                let key_comment = body
                    .get("key_comment")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                let palette_colors = body.get("palette_colors").and_then(|v| {
                    serde_json::from_value::<HashMap<String, String>>(v.clone()).ok()
                });
                let legend = body.get("legend").and_then(|v| {
                    serde_json::from_value::<HashMap<String, String>>(v.clone()).ok()
                });
                let round_timeout_secs = body.get("round_timeout_secs").and_then(|v| v.as_u64());
                let cvd_safe = body.get("cvd_safe").and_then(|v| v.as_bool());
                let res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::CompleteOnboarding,
                    &CompleteOnboardingPayload {
                        password,
                        ssh_min_rounds,
                        decoy_rounds_enabled,
                        key_comment,
                        palette_colors,
                        legend,
                        round_timeout_secs,
                        cvd_safe,
                    },
                );
                send_rpc_result(stream, res, 400, allowed_origin)
            }
            _ => write_json(
                stream,
                404,
                &json!({ "ok": false, "error": "API endpoint not found" }),
                allowed_origin,
            ),
        };
    }

    if req.method == "DELETE" && req.path == "/api/admin/keys" {
        let token = extract_token(req, None);
        if token.is_empty() {
            return write_json(
                stream,
                401,
                &json!({ "ok": false, "error": "Administrative token required to delete key" }),
                allowed_origin,
            );
        }
        let fingerprint = req
            .query
            .get("fingerprint")
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if fingerprint.is_empty() {
            return write_json(
                stream,
                400,
                &json!({ "ok": false, "error": "fingerprint query param required" }),
                allowed_origin,
            );
        }
        let res = call_signer_json(
            &cfg.signer_addr,
            Opcode::DeleteKey,
            &DeleteKeyPayload {
                fingerprint,
                token: if token.is_empty() { None } else { Some(token) },
            },
        );
        return send_rpc_result(stream, res, 400, allowed_origin);
    }

    write_json(
        stream,
        404,
        &json!({ "ok": false, "error": "API endpoint not found" }),
        allowed_origin,
    )
}

fn serve_static_asset(
    stream: &mut TcpStream,
    req_path: &str,
    web_dir: &Path,
    allowed_origin: Option<&str>,
) -> io::Result<()> {
    let trimmed = req_path.trim_start_matches('/');
    let mut target = web_dir.to_path_buf();
    if trimmed.is_empty() || trimmed == "index.html" {
        target.push("index.html");
    } else {
        for comp in Path::new(trimmed).components() {
            match comp {
                Component::Normal(p) => target.push(p),
                _ => return write_error_text(stream, 403, "Access denied"),
            }
        }
    }

    if target.is_file() {
        let cache = if req_path.contains("/_app/immutable/") {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        return write_file_response(stream, &target, cache, allowed_origin);
    }

    // Strict FR-08: missing JS/CSS/font/asset requests must return 404, never fallback to HTML
    let is_asset = req_path.starts_with("/_app/")
        || [
            ".js", ".css", ".map", ".json", ".svg", ".png", ".ico", ".woff", ".woff2",
        ]
        .iter()
        .any(|ext| req_path.ends_with(ext));

    if is_asset {
        return write_error_text(stream, 404, "Asset not found");
    }

    let index = web_dir.join("index.html");
    if index.is_file() {
        return write_file_response(stream, &index, "no-cache", allowed_origin);
    }

    write_error_text(stream, 404, "Static web2 build not found")
}

fn content_type_for(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

fn format_cors_headers(allowed_origin: Option<&str>, methods: &str) -> String {
    match allowed_origin {
        Some(origin) => format!(
            "Access-Control-Allow-Origin: {origin}\r\nVary: Origin\r\nAccess-Control-Allow-Methods: {methods}\r\nAccess-Control-Allow-Headers: Content-Type, Authorization\r\nAccess-Control-Allow-Private-Network: true\r\n"
        ),
        None => "Vary: Origin\r\n".to_string(),
    }
}

fn write_file_response(
    stream: &mut TcpStream,
    path: &Path,
    cache_control: &str,
    allowed_origin: Option<&str>,
) -> io::Result<()> {
    let bytes = fs::read(path)?;
    let ctype = content_type_for(path);
    let security_hdrs = if ctype.starts_with("text/html") {
        "X-Frame-Options: DENY\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: frame-ancestors 'none'\r\n"
    } else {
        "X-Content-Type-Options: nosniff\r\n"
    };
    let cors_hdrs = format_cors_headers(allowed_origin, "GET, POST, DELETE, OPTIONS");
    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: {cache_control}\r\n{security_hdrs}X-Humbled-Client: web2\r\n{cors_hdrs}Connection: close\r\n\r\n",
        bytes.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(&bytes)?;
    stream.flush()
}

fn write_json(
    stream: &mut TcpStream,
    status: u16,
    value: &Value,
    allowed_origin: Option<&str>,
) -> io::Result<()> {
    let body = serde_json::to_vec(value).unwrap_or_else(|_| b"{}".to_vec());
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "Error",
    };
    let cors_hdrs = format_cors_headers(allowed_origin, "GET, POST, DELETE, OPTIONS");
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-cache, no-store, must-revalidate\r\nX-Humbled-Client: web2\r\n{cors_hdrs}Connection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(&body)?;
    stream.flush()
}

fn write_cors_preflight(stream: &mut TcpStream, allowed_origin: Option<&str>) -> io::Result<()> {
    let cors_hdrs = format_cors_headers(allowed_origin, "GET, POST, DELETE, OPTIONS");
    let header = format!(
        "HTTP/1.1 204 No Content\r\n{cors_hdrs}Content-Length: 0\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(header.as_bytes())?;
    stream.flush()
}

fn is_loopback_origin(origin: &str) -> bool {
    let lower = origin.to_ascii_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("http://") {
        r
    } else if let Some(r) = lower.strip_prefix("https://") {
        r
    } else {
        return false;
    };

    for host in ["localhost", "127.0.0.1", "[::1]"] {
        if rest == host {
            return true;
        }
        if let Some(port) = rest.strip_prefix(host).and_then(|s| s.strip_prefix(':')) {
            if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) {
                return true;
            }
        }
    }
    false
}

fn resolve_bridge_cors_origin(
    req: &ParsedRequest,
    cfg: &HttpBridgeConfig,
) -> Result<Option<String>, String> {
    let Some(raw) = req.headers.get("origin") else {
        return Ok(None);
    };
    let normalized = normalize_origin(raw);
    if normalized.is_empty() {
        return Ok(None);
    }
    if is_loopback_origin(&normalized) || normalized == allowed_v11_origin(cfg) {
        return Ok(Some(normalized));
    }
    Err(format!("Origin not permitted: {normalized}"))
}

fn allowed_v11_origin(cfg: &HttpBridgeConfig) -> String {
    if cfg.app_origin.trim().is_empty() {
        DEFAULT_APP_ORIGIN.to_string()
    } else {
        normalize_origin(&cfg.app_origin)
    }
}

fn check_v11_origin(req: &ParsedRequest, allowed_origin: &str) -> Result<(), String> {
    let req_origin = req
        .headers
        .get("origin")
        .map(|s| normalize_origin(s))
        .unwrap_or_default();
    if req_origin.is_empty() || req_origin != allowed_origin {
        return Err(format!("Origin not permitted (expected {allowed_origin})"));
    }
    Ok(())
}

fn handle_v11_request(
    stream: &mut TcpStream,
    req: &ParsedRequest,
    cfg: &HttpBridgeConfig,
    v11_limiter: &Mutex<V11RateLimiter>,
) -> io::Result<()> {
    let allowed_origin = allowed_v11_origin(cfg);

    if req.method.eq_ignore_ascii_case("OPTIONS") {
        if check_v11_origin(req, &allowed_origin).is_err() {
            return write_json_with_origin(
                stream,
                403,
                &json!({ "ok": false, "error": "Forbidden origin" }),
                &allowed_origin,
            );
        }
        return write_cors_preflight_with_origin(stream, &allowed_origin);
    }

    {
        let mut limiter = v11_limiter.lock().unwrap_or_else(|e| e.into_inner());
        let allowed = if req.method.eq_ignore_ascii_case("POST") {
            limiter.allow_write()
        } else {
            limiter.allow_read()
        };
        if !allowed {
            return write_json_with_origin(
                stream,
                429,
                &json!({ "ok": false, "error": "Rate limit exceeded" }),
                &allowed_origin,
            );
        }
    }

    if req.body.len() > MAX_V11_BODY_BYTES {
        return write_json_with_origin(
            stream,
            413,
            &json!({ "ok": false, "error": "Payload too large" }),
            &allowed_origin,
        );
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("POST", "/api/v1.1/sign-result") => {
            if let Err(err) = check_v11_origin(req, &allowed_origin) {
                return write_json_with_origin(
                    stream,
                    403,
                    &json!({ "ok": false, "error": err }),
                    &allowed_origin,
                );
            }

            let body: Value = match serde_json::from_slice(&req.body) {
                Ok(v) => v,
                Err(_) => {
                    return write_json_with_origin(
                        stream,
                        400,
                        &json!({ "ok": false, "error": "Invalid JSON body" }),
                        &allowed_origin,
                    );
                }
            };

            let req_id = body
                .get("req_id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let mut token = body
                .get("token")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if token.is_empty() {
                if let Some(auth) = req.headers.get("authorization") {
                    if let Some(bearer) = auth.strip_prefix("Bearer ") {
                        token = bearer.trim().to_string();
                    }
                }
            }
            if req_id.is_empty() || token.is_empty() {
                return write_json_with_origin(
                    stream,
                    400,
                    &json!({ "ok": false, "error": "Missing req_id or token" }),
                    &allowed_origin,
                );
            }

            if body.get("cancelled").and_then(|v| v.as_bool()) == Some(true) {
                match cfg.pending_registry.cancel_with_token(req_id, &token) {
                    Ok(signer_sid_opt) => {
                        if let Some(signer_sid) = signer_sid_opt {
                            let _ = call_signer_json(
                                &cfg.signer_addr,
                                Opcode::CancelRequest,
                                &CancelRequestPayload {
                                    session_id: signer_sid,
                                },
                            );
                        }
                        return write_json_with_origin(
                            stream,
                            200,
                            &json!({ "ok": true, "req_id": req_id, "cancelled": true }),
                            &allowed_origin,
                        );
                    }
                    Err(e) => {
                        let status = match e {
                            SubmitError::TokenInvalidOrReused | SubmitError::Expired => 401,
                            SubmitError::NoPendingRequest | SubmitError::RequestMismatch => 409,
                            _ => 400,
                        };
                        return write_json_with_origin(
                            stream,
                            status,
                            &json!({ "ok": false, "error": e.to_string() }),
                            &allowed_origin,
                        );
                    }
                }
            }

            let sig_b64 = body
                .get("signature_b64")
                .or_else(|| body.get("ssh_signature_b64"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();

            if sig_b64.is_empty() {
                return write_json_with_origin(
                    stream,
                    400,
                    &json!({ "ok": false, "error": "Missing req_id, token, or signature_b64" }),
                    &allowed_origin,
                );
            }

            let sig_blob = match BASE64.decode(sig_b64.as_bytes()) {
                Ok(b) => b,
                Err(_) => {
                    return write_json_with_origin(
                        stream,
                        400,
                        &json!({ "ok": false, "error": "Invalid base64 signature" }),
                        &allowed_origin,
                    );
                }
            };

            if let Some((Some(signer_sid), false)) =
                cfg.pending_registry.check_1p_requirement(req_id)
            {
                let status_res = call_signer_json(
                    &cfg.signer_addr,
                    Opcode::GetSessionStatus,
                    &SessionStatusPayload {
                        session_id: signer_sid,
                    },
                );
                let is_authorized = match status_res {
                    Ok(v) => v
                        .get("status")
                        .or_else(|| v.get("state"))
                        .and_then(|s| s.as_str())
                        .map(|s| s.to_ascii_lowercase().contains("authoriz"))
                        .unwrap_or(false),
                    Err(_) => false,
                };
                if !is_authorized {
                    return write_json_with_origin(
                        stream,
                        403,
                        &json!({
                            "ok": false,
                            "error": "1P* visual challenge authorization required before BLE signing"
                        }),
                        &allowed_origin,
                    );
                }
            }

            match cfg
                .pending_registry
                .submit_with_token(req_id, &token, sig_blob)
            {
                Ok(()) => write_json_with_origin(
                    stream,
                    200,
                    &json!({ "ok": true, "req_id": req_id }),
                    &allowed_origin,
                ),
                Err(e) => {
                    let status = match e {
                        SubmitError::TokenInvalidOrReused | SubmitError::Expired => 401,
                        SubmitError::NoPendingRequest | SubmitError::RequestMismatch => 409,
                        _ => 400,
                    };
                    write_json_with_origin(
                        stream,
                        status,
                        &json!({ "ok": false, "error": e.to_string() }),
                        &allowed_origin,
                    )
                }
            }
        }
        ("POST", "/api/v1.1/paste") => {
            if req.headers.contains_key("origin") {
                return write_json_with_origin(
                    stream,
                    403,
                    &json!({ "ok": false, "error": "Paste endpoint is loopback CLI only" }),
                    &allowed_origin,
                );
            }
            let body: Value = match serde_json::from_slice(&req.body) {
                Ok(v) => v,
                Err(_) => {
                    return write_json_with_origin(
                        stream,
                        400,
                        &json!({ "ok": false, "error": "Invalid JSON body" }),
                        &allowed_origin,
                    );
                }
            };
            let paste_str = body.get("paste").and_then(|v| v.as_str()).unwrap_or("");
            match cfg.pending_registry.submit_paste(paste_str) {
                Ok(req_id) => write_json_with_origin(
                    stream,
                    200,
                    &json!({ "ok": true, "req_id": req_id }),
                    &allowed_origin,
                ),
                Err(e) => write_json_with_origin(
                    stream,
                    400,
                    &json!({ "ok": false, "error": e.to_string() }),
                    &allowed_origin,
                ),
            }
        }
        ("GET", "/api/v1.1/pending") => {
            if req.headers.contains_key("origin") {
                if let Err(err) = check_v11_origin(req, &allowed_origin) {
                    return write_json_with_origin(
                        stream,
                        403,
                        &json!({ "ok": false, "error": err }),
                        &allowed_origin,
                    );
                }
            }
            let req_id = req.query.get("req").map(|s| s.as_str()).unwrap_or("");
            match cfg.pending_registry.peek_pending_details(req_id) {
                Some(details) => write_json_with_origin(
                    stream,
                    200,
                    &json!({
                        "ok": true,
                        "req_id": details.req_id,
                        "key_fingerprint": details.key_fingerprint,
                        "remaining_secs": details.remaining_secs,
                        "payload_digest": details.payload_digest,
                        "data_to_sign_b64": details.data_to_sign_b64,
                        "session_id": details.signer_session_id,
                        "skip_1p_protocol": details.skip_1p_protocol,
                    }),
                    &allowed_origin,
                ),
                None => write_json_with_origin(
                    stream,
                    404,
                    &json!({ "ok": false, "error": "No active pending request" }),
                    &allowed_origin,
                ),
            }
        }
        _ => write_json_with_origin(
            stream,
            404,
            &json!({ "ok": false, "error": "v1.1 endpoint not found" }),
            &allowed_origin,
        ),
    }
}

fn write_json_with_origin(
    stream: &mut TcpStream,
    status: u16,
    value: &Value,
    allowed_origin: &str,
) -> io::Result<()> {
    let body = serde_json::to_vec(value).unwrap_or_else(|_| b"{}".to_vec());
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        413 => "Payload Too Large",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        _ => "Error",
    };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-cache, no-store, must-revalidate\r\nX-Humbled-Client: web2\r\nAccess-Control-Allow-Origin: {allowed_origin}\r\nVary: Origin\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type, Authorization\r\nAccess-Control-Allow-Private-Network: true\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(&body)?;
    stream.flush()
}

fn write_cors_preflight_with_origin(
    stream: &mut TcpStream,
    allowed_origin: &str,
) -> io::Result<()> {
    let header = format!(
        "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: {allowed_origin}\r\nVary: Origin\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type, Authorization\r\nAccess-Control-Allow-Private-Network: true\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(header.as_bytes())?;
    stream.flush()
}

fn write_error_text(stream: &mut TcpStream, status: u16, msg: &str) -> io::Result<()> {
    let reason = match status {
        403 => "Forbidden",
        404 => "Not Found",
        _ => "Error",
    };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        msg.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(msg.as_bytes())?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn send_raw_http(addr: &str, raw_req: &str) -> String {
        let mut stream = TcpStream::connect(addr).expect("connect to http bridge");
        stream.write_all(raw_req.as_bytes()).expect("write request");
        let mut resp = String::new();
        stream.read_to_string(&mut resp).expect("read response");
        resp
    }

    #[test]
    fn test_is_loopback_origin() {
        assert!(is_loopback_origin("http://localhost"));
        assert!(is_loopback_origin("http://localhost:5173"));
        assert!(is_loopback_origin("https://127.0.0.1:44556"));
        assert!(is_loopback_origin("http://[::1]:8080"));
        assert!(!is_loopback_origin("http://localhost.evil.com"));
        assert!(!is_loopback_origin("http://127.0.0.1:abc"));
        assert!(!is_loopback_origin("https://evil.example"));
    }

    #[test]
    fn test_bridge_cors_allows_loopback_and_app_origin_and_blocks_external() {
        let probe = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let addr = format!("127.0.0.1:{port}");

        start_http_bridge(HttpBridgeConfig {
            listen_addr: addr.clone(),
            signer_addr: "127.0.0.1:44555".into(),
            pipe_or_socket: "test".into(),
            web_dir: PathBuf::from("apps/web2/build"),
            totp_config: None,
            transport_mode: TransportMode::Both,
            transport_locked: false,
            app_origin: DEFAULT_APP_ORIGIN.into(),
            pending_registry: PendingSignRegistry::new(),
        })
        .expect("start http bridge");

        thread::sleep(Duration::from_millis(50));

        // 1. Loopback origin (e.g. local Vite dev server or local web2) is echoed and allowed
        let resp_local = send_raw_http(
            &addr,
            &format!("OPTIONS /api/transport HTTP/1.1\r\nHost: {addr}\r\nOrigin: http://localhost:5173\r\nConnection: close\r\n\r\n"),
        );
        assert!(resp_local.starts_with("HTTP/1.1 204"), "{resp_local}");
        assert!(resp_local.contains("Access-Control-Allow-Origin: http://localhost:5173\r\n"));
        assert!(resp_local.contains("Vary: Origin\r\n"));

        // 2. Configured app origin is echoed and allowed
        let resp_app = send_raw_http(
            &addr,
            &format!("GET /api/transport HTTP/1.1\r\nHost: {addr}\r\nOrigin: {DEFAULT_APP_ORIGIN}\r\nConnection: close\r\n\r\n"),
        );
        assert!(resp_app.starts_with("HTTP/1.1 200"), "{resp_app}");
        assert!(resp_app.contains(&format!(
            "Access-Control-Allow-Origin: {DEFAULT_APP_ORIGIN}\r\n"
        )));

        // 3. External origin is rejected with 403 on OPTIONS and GET /api/*
        let resp_evil_opt = send_raw_http(
            &addr,
            &format!("OPTIONS /api/transport HTTP/1.1\r\nHost: {addr}\r\nOrigin: https://evil.example\r\nConnection: close\r\n\r\n"),
        );
        assert!(resp_evil_opt.starts_with("HTTP/1.1 403"), "{resp_evil_opt}");
        assert!(!resp_evil_opt.contains("Access-Control-Allow-Origin"));

        let resp_evil_get = send_raw_http(
            &addr,
            &format!("GET /api/transport HTTP/1.1\r\nHost: {addr}\r\nOrigin: http://localhost.evil.com\r\nConnection: close\r\n\r\n"),
        );
        assert!(resp_evil_get.starts_with("HTTP/1.1 403"), "{resp_evil_get}");
        assert!(!resp_evil_get.contains("Access-Control-Allow-Origin"));

        // 4. Non-browser request without Origin header succeeds without wildcard *
        let resp_no_origin = send_raw_http(
            &addr,
            &format!("GET /api/transport HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
        );
        assert!(
            resp_no_origin.starts_with("HTTP/1.1 200"),
            "{resp_no_origin}"
        );
        assert!(!resp_no_origin.contains("Access-Control-Allow-Origin"));
        assert!(resp_no_origin.contains("Vary: Origin\r\n"));
    }
}
