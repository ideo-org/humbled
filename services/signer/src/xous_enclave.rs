//! On-Chip Baochip-1x / Dabao Xous Enclave Command Processor
//!
//! Runs the authoritative `SignerService` (`1P*` entangled superposition, 4-of-12 TRNG legend
//! rotation, persistent escalation, exponential step-down, and Ed25519 signing) directly
//! inside Baochip Xous OS (`apps.uf2`) over USB CDC-ACM / UART2 (`PB13`/`PB14` 1,000,000 baud).
//!
//! Unauthenticated raw signing commands (`humbled clear`, `humbled data`, `humbled sign`) are
//! permanently disabled here: signatures are ONLY released after a full `1P*` challenge session
//! collapses to `Authorized` inside `SignerService::dispatch`.

use std::io::Cursor;

use humbled_protocol::{Request, MAX_PAYLOAD_LEN};

use crate::{SignerService, DABAO_STATIC_SEED};

/// Maximum hex-staged HMBL frame size (14-byte HMBL header + 64 KB payload).
pub const MAX_STAGED_HMBL_FRAME_BYTES: usize = MAX_PAYLOAD_LEN + 14;
/// Maximum hex characters returned inline in a single Xous console line
/// (Xous `log-server` / `println!` truncates lines around 1024 bytes).
pub const MAX_INLINE_HMBL_HEX: usize = 512;

/// Stateful on-chip REPL enclave wrapper for Baochip `dabao-console`.
pub struct DabaoConsoleEnclave {
    signer: SignerService,
    staged_rx: Vec<u8>,
    staged_tx: String,
}

impl Default for DabaoConsoleEnclave {
    fn default() -> Self {
        Self::new()
    }
}

impl DabaoConsoleEnclave {
    /// Initializes the on-chip enclave with a fresh hardware-TRNG identity (when `seed` is `None`)
    /// or a sealed persistent RRAM seed (`Some(seed)`).
    pub fn with_seed_or_ephemeral(seed: Option<[u8; 32]>, hw_entropy_words: &[u32]) -> Self {
        let signer = match seed {
            Some(s) => SignerService::with_seed(s, "dabao@humbled-chip"),
            None => SignerService::with_ephemeral_identity("dabao@humbled-chip"),
        };
        if !hw_entropy_words.is_empty() {
            if let Ok(lock) = signer.inner.lock() {
                lock.enclave.trng.mix_hardware_entropy(hw_entropy_words);
            }
        }
        signer.set_1p_star_credentials("ha", Some(2), None, true);
        Self {
            signer,
            staged_rx: Vec::new(),
            staged_tx: String::new(),
        }
    }

    /// Creates a deterministic dev-mode Xous enclave instance (for simulator / CI verification).
    pub fn new() -> Self {
        let signer = SignerService::with_seed(DABAO_STATIC_SEED, "dabao@humbled-chip");
        signer.set_1p_star_credentials("ha", Some(2), None, true);
        Self {
            signer,
            staged_rx: Vec::new(),
            staged_tx: String::new(),
        }
    }

    /// Mixes fresh hardware TRNG words into the enclave entropy pool.
    pub fn mix_trng_words(&self, words: &[u32]) {
        if !words.is_empty() {
            if let Ok(lock) = self.signer.inner.lock() {
                lock.enclave.trng.mix_hardware_entropy(words);
            }
        }
    }

    pub fn signer(&self) -> &SignerService {
        &self.signer
    }

    /// Processes a single `humbled <subcommand> [args]` line received over Xous USB/UART2.
    pub fn process_command(&mut self, args_line: &str) -> String {
        let trimmed = args_line.trim();
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let sub = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("").trim();

        match sub {
            "info" | "" => self.format_info(),
            "hmbl_clear" => {
                self.staged_rx.clear();
                self.staged_tx.clear();
                "HUMBLED_OK:cleared".to_string()
            }
            "hmbl_rx" => self.handle_hmbl_rx(rest),
            "hmbl_exec" => self.handle_hmbl_exec(),
            "hmbl_tx" => self.handle_hmbl_tx(rest),
            "tamper" => {
                let reason = if rest.is_empty() {
                    "xous-active-mesh"
                } else {
                    rest
                };
                self.signer.trigger_hardware_tamper(reason);
                "HUMBLED_TAMPER:zeroized".to_string()
            }
            "reset" => match self.signer.reset_enclave() {
                Ok(_) => {
                    self.staged_rx.clear();
                    "HUMBLED_RESET:ok".to_string()
                }
                Err(e) => format!("HUMBLED_ERR:{e}"),
            },
            // Explicitly refuse legacy unauthenticated raw signing commands (HMB-2026-023)
            "clear" | "data" | "sign" => {
                "HUMBLED_ERR:RAW_SIGN_REMOVED_USE_1P_STAR_HMBL".to_string()
            }
            other => format!("HUMBLED_ERR:unknown_cmd:{other}"),
        }
    }

    fn format_info(&self) -> String {
        let telem = self.signer.dabao_telemetry();
        let pub_hex = self
            .signer
            .get_public_key()
            .map(|pk| hex::encode(pk.public_key_raw))
            .unwrap_or_default();
        let trng_hex = if let Ok(lock) = self.signer.inner.lock() {
            format!("{:08x}", lock.enclave.trng.next_u32_hardware())
        } else {
            "00000000".to_string()
        };
        let tampered = telem.tamper_mesh_status.contains("BREACHED");
        format!(
            "HUMBLED_INFO:chip=bao1x:os=xous:owc={}:tampered={}:trng_hex={}:pub={}:enclave=1p-star",
            telem.owc_monotonic_counter, tampered, trng_hex, pub_hex
        )
    }

    fn handle_hmbl_rx(&mut self, hex_chunk: &str) -> String {
        if hex_chunk.is_empty() {
            return format!("HUMBLED_OK:{}", self.staged_rx.len());
        }
        let decoded = match hex::decode(hex_chunk) {
            Ok(b) => b,
            Err(e) => return format!("HUMBLED_ERR:invalid_hex:{e}"),
        };
        if self.staged_rx.len().saturating_add(decoded.len()) > MAX_STAGED_HMBL_FRAME_BYTES {
            self.staged_rx.clear();
            return "HUMBLED_ERR:hmbl_frame_too_large".to_string();
        }
        self.staged_rx.extend_from_slice(&decoded);
        format!("HUMBLED_OK:{}", self.staged_rx.len())
    }

    fn handle_hmbl_exec(&mut self) -> String {
        let frame = std::mem::take(&mut self.staged_rx);
        let mut cursor = Cursor::new(&frame);
        let req = match Request::read_from(&mut cursor) {
            Ok(r) => r,
            Err(e) => return format!("HUMBLED_ERR:invalid_hmbl:{e}"),
        };
        let resp = self.signer.dispatch(&req);
        let mut out = Vec::new();
        if let Err(e) = resp.write_to(&mut out) {
            return format!("HUMBLED_ERR:encode_hmbl:{e}");
        }
        let hex_out = hex::encode(out);
        if hex_out.len() <= MAX_INLINE_HMBL_HEX {
            self.staged_tx.clear();
            format!("HUMBLED_HMBL:{hex_out}")
        } else {
            let total = hex_out.len();
            self.staged_tx = hex_out;
            format!("HUMBLED_HMBL_CHUNKED:{total}")
        }
    }

    fn handle_hmbl_tx(&self, rest: &str) -> String {
        let mut parts = rest.split_whitespace();
        let offset: usize = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let req_len: usize = parts
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or(MAX_INLINE_HMBL_HEX)
            .min(MAX_INLINE_HMBL_HEX);
        if offset >= self.staged_tx.len() {
            return format!("HUMBLED_HMBL_CHUNK:{offset}:");
        }
        let end = offset.saturating_add(req_len).min(self.staged_tx.len());
        format!(
            "HUMBLED_HMBL_CHUNK:{offset}:{}",
            &self.staged_tx[offset..end]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humbled_protocol::{
        BeginSigningRequestPayload, BeginSigningResponsePayload, ChallengeData, Opcode,
        SignRequestPayload, SignResponsePayload, StatusCode, SubmitResponsePayload,
        SubmitResponseResult,
    };

    fn exec_hmbl(
        enclave: &mut DabaoConsoleEnclave,
        op: Opcode,
        payload: Vec<u8>,
    ) -> humbled_protocol::Response {
        let req = Request::new(op, 42, payload).unwrap();
        let mut raw = Vec::new();
        req.write_to(&mut raw).unwrap();

        assert_eq!(enclave.process_command("hmbl_clear"), "HUMBLED_OK:cleared");
        let hex_str = hex::encode(raw);
        for chunk in hex_str.as_bytes().chunks(64) {
            let chunk_s = std::str::from_utf8(chunk).unwrap();
            let rx_out = enclave.process_command(&format!("hmbl_rx {chunk_s}"));
            assert!(rx_out.starts_with("HUMBLED_OK:"), "unexpected rx: {rx_out}");
        }
        let exec_out = enclave.process_command("hmbl_exec");
        let resp_hex = if let Some(inline) = exec_out.strip_prefix("HUMBLED_HMBL:") {
            inline.to_string()
        } else if let Some(len_str) = exec_out.strip_prefix("HUMBLED_HMBL_CHUNKED:") {
            let total_len: usize = len_str.parse().unwrap();
            let mut assembled = String::with_capacity(total_len);
            while assembled.len() < total_len {
                let offset = assembled.len();
                let chunk_out = enclave.process_command(&format!("hmbl_tx {offset}"));
                let prefix = format!("HUMBLED_HMBL_CHUNK:{offset}:");
                let chunk = chunk_out
                    .strip_prefix(&prefix)
                    .expect("expected HUMBLED_HMBL_CHUNK prefix");
                assert!(!chunk.is_empty());
                assembled.push_str(chunk);
            }
            assembled
        } else {
            panic!("unexpected hmbl_exec output: {exec_out}");
        };
        let resp_bytes = hex::decode(&resp_hex).unwrap();
        humbled_protocol::Response::read_from(&mut Cursor::new(&resp_bytes)).unwrap()
    }

    #[test]
    fn test_xous_enclave_rejects_raw_sign_and_enforces_onchip_1p_star_superposition() {
        let mut enclave = DabaoConsoleEnclave::new();

        // 1. Legacy raw signing commands are permanently removed
        assert_eq!(
            enclave.process_command("clear"),
            "HUMBLED_ERR:RAW_SIGN_REMOVED_USE_1P_STAR_HMBL"
        );
        assert_eq!(
            enclave.process_command("data deadbeef"),
            "HUMBLED_ERR:RAW_SIGN_REMOVED_USE_1P_STAR_HMBL"
        );
        assert_eq!(
            enclave.process_command("sign"),
            "HUMBLED_ERR:RAW_SIGN_REMOVED_USE_1P_STAR_HMBL"
        );

        // 2. Direct HMBL OP_SIGN without 1P* authorization fails closed
        let raw_payload = b"unauthorized-bao-sign";
        let sign_req = serde_json::to_vec(&SignRequestPayload {
            data: raw_payload.to_vec(),
            key_fingerprint: None,
        })
        .unwrap();
        let unauth_resp = exec_hmbl(&mut enclave, Opcode::Sign, sign_req.clone());
        assert_eq!(unauth_resp.status, StatusCode::Error);

        // 3. Full on-chip 1P* superposition session authorizes & signs
        let info = enclave.process_command("info");
        assert!(info.starts_with("HUMBLED_INFO:chip=bao1x:os=xous:"));
        assert!(info.contains(":enclave=1p-star"));

        use sha2::{Digest, Sha256};
        let digest = hex::encode(Sha256::digest(raw_payload));
        let begin_resp = exec_hmbl(
            &mut enclave,
            Opcode::BeginSigningRequest,
            serde_json::to_vec(&BeginSigningRequestPayload::new(
                digest,
                raw_payload.len(),
                60,
            ))
            .unwrap(),
        );
        assert_eq!(begin_resp.status, StatusCode::Ok);
        let began: BeginSigningResponsePayload =
            serde_json::from_slice(&begin_resp.payload).unwrap();

        loop {
            let get_chal = exec_hmbl(
                &mut enclave,
                Opcode::GetChallenge,
                serde_json::to_vec(&humbled_protocol::GetChallengePayload {
                    session_id: began.session_id.clone(),
                })
                .unwrap(),
            );
            assert_eq!(get_chal.status, StatusCode::Ok);
            let chal: ChallengeData = serde_json::from_slice(&get_chal.payload).unwrap();
            let ans = {
                let lock = enclave.signer().inner.lock().unwrap();
                lock.active_session
                    .as_ref()
                    .unwrap()
                    .expected_answer
                    .clone()
            };
            let sub = exec_hmbl(
                &mut enclave,
                Opcode::SubmitResponse,
                serde_json::to_vec(&SubmitResponsePayload::new(
                    began.session_id.clone(),
                    chal.round,
                    ans,
                ))
                .unwrap(),
            );
            assert_eq!(sub.status, StatusCode::Ok);
            let sub_res: SubmitResponseResult = serde_json::from_slice(&sub.payload).unwrap();
            if sub_res.status != humbled_protocol::SessionState::Challenging {
                assert_eq!(sub_res.status, humbled_protocol::SessionState::Authorized);
                break;
            }
        }

        let signed = exec_hmbl(&mut enclave, Opcode::Sign, sign_req);
        assert_eq!(signed.status, StatusCode::Ok);
        let sig_resp: SignResponsePayload = serde_json::from_slice(&signed.payload).unwrap();
        assert_eq!(sig_resp.signature_raw.len(), 64);
    }
}
