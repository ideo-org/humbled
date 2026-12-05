//! Humbled Browser WASM Enclave Simulator
//!
//! Runs the authentic Rust `humbled-protocol` + `humbled-signer` (`1P*`, `ed25519-dalek`,
//! `DabaoTrng`, `DabaoRram`, `DabaoOwc`, `DabaoTamper`, and `HMBL` v1 framing) directly inside
//! the browser via WebAssembly for zero-install static product evaluation and sandbox labs.
//!
//! Security boundary: This crate runs purely in browser RAM with an ephemeral simulated identity
//! and NEVER substitutes for physical Baochip Dabao silicon on external SSH servers (`AG-06`).

use std::io::Cursor;

use humbled_protocol::{BeginSigningRequestPayload, Opcode, Request, StatusCode};
use humbled_signer::SignerService;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

/// In-browser simulated Humbled hardware enclave backed by the real Rust `SignerService`.
#[wasm_bindgen]
pub struct WasmHumbledEnclave {
    signer: SignerService,
}

impl Default for WasmHumbledEnclave {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl WasmHumbledEnclave {
    /// Initializes an ephemeral simulated enclave with an in-memory Ed25519 identity.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let signer = SignerService::with_ephemeral_identity("wasm-sim@humbled-enclave");
        // Default 1P* variadic demo passphrase "ha" (2+ rounds, can be customized via CompleteOnboarding)
        signer.set_1p_star_credentials("ha", Some(2), None, true);
        Self { signer }
    }

    /// Processes a raw `HMBL` v1 binary wire frame and returns the encoded `HMBL` response frame.
    pub fn process_hmbl_frame(&self, frame: &[u8]) -> Result<Vec<u8>, JsValue> {
        let mut cursor = Cursor::new(frame);
        let req = Request::read_from(&mut cursor)
            .map_err(|e| JsValue::from_str(&format!("Invalid HMBL frame: {e}")))?;
        let resp = self.signer.dispatch(&req);
        let mut out = Vec::new();
        resp.write_to(&mut out)
            .map_err(|e| JsValue::from_str(&format!("Failed to encode HMBL response: {e}")))?;
        Ok(out)
    }

    /// Executes an `HMBL` opcode with a JSON string payload and returns `{ ok, data | error }` JSON.
    pub fn call_opcode_json(&self, opcode: u8, payload_json: &str) -> String {
        let op = match Opcode::try_from(opcode) {
            Ok(op) => op,
            Err(e) => return json!({ "ok": false, "error": e.to_string() }).to_string(),
        };
        let payload = if payload_json.trim().is_empty() {
            Vec::new()
        } else {
            payload_json.as_bytes().to_vec()
        };
        let req = match Request::new(op, 1, payload) {
            Ok(r) => r,
            Err(e) => return json!({ "ok": false, "error": e.to_string() }).to_string(),
        };
        let resp = self.signer.dispatch(&req);
        if resp.status == StatusCode::Ok {
            let data: Value = serde_json::from_slice(&resp.payload)
                .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&resp.payload).into()));
            json!({ "ok": true, "data": data }).to_string()
        } else {
            let err_text = String::from_utf8_lossy(&resp.payload).to_string();
            let err_msg = serde_json::from_str::<Value>(&err_text)
                .ok()
                .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(String::from))
                .unwrap_or(err_text);
            json!({ "ok": false, "error": err_msg }).to_string()
        }
    }

    /// Returns a composite `/api/info`-compatible JSON payload for the browser UI.
    pub fn get_info_json(&self) -> String {
        let ver = self.signer.get_version();
        let pk = self.signer.get_public_key().ok();
        let policy = self.signer.get_auth_policy();
        let telem = self.signer.dabao_telemetry();
        json!({
            "ok": true,
            "data": {
                "version": ver,
                "public_key": pk,
                "auth": {
                    "mode": "1p-star-wasm",
                    "provider": "wasm-enclave",
                    "totp_augmented": false,
                    "onboarded": policy.onboarded,
                },
                "telemetry": telem,
                "simulated": true
            }
        })
        .to_string()
    }

    /// Configures the simulated 1P* passphrase, rounds, and decoy policy in memory.
    pub fn configure_demo_policy(&self, password: &str, ssh_rounds: u32, decoys: bool) {
        let clean = if password.trim().is_empty() {
            "ha"
        } else {
            password.trim()
        };
        self.signer
            .set_1p_star_credentials(clean, Some(ssh_rounds.clamp(1, 30)), None, decoys);
    }

    /// Starts a simulated SSH signing session and returns the `BeginSigningRequest` result (with 6-digit PIN).
    pub fn issue_demo_session(&self, digest_hex: &str, timeout_secs: u64) -> String {
        let payload = BeginSigningRequestPayload {
            payload_digest: if digest_hex.trim().is_empty() {
                "a1b2c3d4e5f67890".repeat(4)
            } else {
                digest_hex.trim().to_string()
            },
            payload_len: 128,
            key_type: humbled_protocol::SSH_KEY_TYPE.to_string(),
            timeout_secs: timeout_secs.clamp(10, 300),
            key_fingerprint: None,
            correlation_id: Some("wasm-demo".to_string()),
        };
        let raw = serde_json::to_string(&payload).unwrap_or_default();
        self.call_opcode_json(Opcode::BeginSigningRequest as u8, &raw)
    }

    /// Generates an OpenSSH `ssh-ed25519` signature inside the WASM enclave only after authorization.
    pub fn sign_authorized_payload(&self, data: &[u8]) -> Result<Vec<u8>, JsValue> {
        let resp = self
            .signer
            .sign(data)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(resp.ssh_signature_blob)
    }

    /// Resets the WASM enclave and restores a fresh ephemeral simulated identity.
    pub fn reset_and_reprovision(&self) -> String {
        match self.signer.reset_enclave() {
            Ok(res) => {
                let _ = self.signer.generate_identity("wasm-sim@humbled-enclave");
                json!({ "ok": true, "data": res }).to_string()
            }
            Err(e) => json!({ "ok": false, "error": e.to_string() }).to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humbled_protocol::ClaimDeviceCodePayload;

    #[test]
    fn test_wasm_enclave_roundtrip_info_and_1p_pin() {
        let enclave = WasmHumbledEnclave::new();
        let info: Value = serde_json::from_str(&enclave.get_info_json()).unwrap();
        assert_eq!(info["ok"], true);
        assert_eq!(info["data"]["simulated"], true);

        let began: Value =
            serde_json::from_str(&enclave.issue_demo_session("deadbeef".repeat(8).as_str(), 60))
                .unwrap();
        assert_eq!(began["ok"], true);
        let pin = began["data"]["device_code"].as_str().unwrap().to_string();
        assert_eq!(pin.len(), 6);

        let claim_json = serde_json::to_string(&ClaimDeviceCodePayload { code: pin }).unwrap();
        let claimed: Value = serde_json::from_str(
            &enclave.call_opcode_json(Opcode::ClaimDeviceCode as u8, &claim_json),
        )
        .unwrap();
        assert_eq!(claimed["ok"], true);
        assert!(claimed["data"]["legend"].is_object());
    }

    #[test]
    fn test_wasm_enclave_hmbl_frame_ping_and_telemetry() {
        let enclave = WasmHumbledEnclave::new();
        let req = Request::new(Opcode::Ping, 42, b"hello-wasm".to_vec()).unwrap();
        let mut req_bytes = Vec::new();
        req.write_to(&mut req_bytes).unwrap();

        let resp_bytes = enclave.process_hmbl_frame(&req_bytes).unwrap();
        let resp = humbled_protocol::Response::read_from(&mut Cursor::new(&resp_bytes)).unwrap();
        assert_eq!(resp.status, StatusCode::Ok);
        assert_eq!(resp.req_id, 42);
        assert_eq!(resp.payload, b"hello-wasm");
    }
}
