//! Physical Baochip Dabao USB HID Hardware Bridge (`RailBao` architecture)
//!
//! Communicates directly with the standalone `humbled-enclave` Xous app over
//! USB HID (`VID = 0x1D50`, `PID = 0x6197`, `usage_page = 0xF1D0`) using 64-byte
//! `HMBL-HID` binary packets, eliminating USB CDC text REPL hex-chunking.

use std::io::{Cursor, Read, Write};
use std::net::TcpStream;
use std::sync::Mutex;
use std::time::Duration;

use hidapi::{HidApi, HidDevice};
use humbled_protocol::{
    encode_hid_packets, DabaoSiliconTelemetry, HidFrameAssembler, Opcode, PublicKeyInfo, Request,
    Response, StatusCode, BAOCHIP_DABAO_PID, BAOCHIP_DABAO_VID, BAOCHIP_HID_USAGE_PAGE,
    HID_PACKET_SIZE,
};

use crate::dabao_serial::{DabaoHardwareInfo, DabaoSerialHardware};

const HID_READ_TIMEOUT_MS: i32 = 6000;

/// Unified physical Baochip Dabao hardware transport (`USB HID` primary, `CDC-ACM Serial` fallback).
pub enum DabaoHardwareTransport {
    Hid(DabaoHidHardware),
    Serial(DabaoSerialHardware),
}

impl DabaoHardwareTransport {
    pub fn port_path(&self) -> &str {
        match self {
            Self::Hid(h) => h.device_label(),
            Self::Serial(s) => s.port_path(),
        }
    }

    pub fn query_info(&self) -> Result<DabaoHardwareInfo, String> {
        match self {
            Self::Hid(h) => h.query_info(),
            Self::Serial(s) => s.query_info(),
        }
    }

    pub fn dispatch_hmbl(&self, req: &Request) -> Result<Response, String> {
        match self {
            Self::Hid(h) => h.dispatch_hmbl(req),
            Self::Serial(s) => s.dispatch_hmbl(req),
        }
    }

    pub fn trigger_tamper(&self) -> Result<(), String> {
        match self {
            Self::Hid(h) => h.trigger_tamper(),
            Self::Serial(s) => s.trigger_tamper(),
        }
    }

    pub fn reset_enclave(&self) -> Result<(), String> {
        match self {
            Self::Hid(h) => h.reset_enclave(),
            Self::Serial(s) => s.reset_enclave(),
        }
    }
}

enum HidBackend {
    Usb(HidDevice),
    Tcp(TcpStream),
}

/// Host-side USB HID client for the standalone `humbled-enclave` Xous app
/// (supports both physical USB HID and Xous hosted-mode `dabao-emu` TCP bridge).
pub struct DabaoHidHardware {
    device_label: String,
    device: Mutex<HidBackend>,
    hmbl_lock: Mutex<()>,
    next_request_id: Mutex<u32>,
}

impl DabaoHidHardware {
    /// Connects to a Xous `dabao-emu` hosted-mode HID TCP bridge (e.g. `127.0.0.1:6197`).
    pub fn connect_tcp(addr: &str) -> Result<(Self, DabaoHardwareInfo), String> {
        let stream = TcpStream::connect(addr).map_err(|e| {
            format!("Failed to connect to Dabao hosted-mode HID bridge {addr}: {e}")
        })?;
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(Duration::from_millis(HID_READ_TIMEOUT_MS as u64)));

        let hw = Self {
            device_label: format!("Xous Hosted HID ({addr})"),
            device: Mutex::new(HidBackend::Tcp(stream)),
            hmbl_lock: Mutex::new(()),
            next_request_id: Mutex::new(1),
        };
        let info = hw.query_info()?;
        Ok((hw, info))
    }

    /// Discovers and connects to a physical Baochip Dabao USB HID FIDO/HMBL interface
    /// (`VID = 0x1D50`, `PID = 0x6197`, `usage_page = 0xF1D0`), or falls back to
    /// `HUMBLED_DABAO_EMU` TCP bridge if set.
    pub fn connect_auto() -> Result<(Self, DabaoHardwareInfo), String> {
        if let Ok(emu_addr) = std::env::var("HUMBLED_DABAO_EMU") {
            let addr = if emu_addr.trim().is_empty() {
                "127.0.0.1:6197".to_string()
            } else {
                emu_addr
            };
            return Self::connect_tcp(&addr);
        }

        let api = HidApi::new().map_err(|e| format!("Failed to initialize hidapi: {e}"))?;

        let target = api
            .device_list()
            .find(|info| {
                info.vendor_id() == BAOCHIP_DABAO_VID
                    && info.product_id() == BAOCHIP_DABAO_PID
                    && (info.usage_page() == BAOCHIP_HID_USAGE_PAGE || info.usage_page() == 0)
            })
            .ok_or_else(|| {
                format!(
                    "No Baochip Dabao USB HID device found (VID=0x{:04x}, PID=0x{:04x}, usage_page=0x{:04x})",
                    BAOCHIP_DABAO_VID, BAOCHIP_DABAO_PID, BAOCHIP_HID_USAGE_PAGE
                )
            })?;

        let path_str = target.path().to_string_lossy().into_owned();
        let serial = target.serial_number().unwrap_or("unknown").to_string();
        let device = target
            .open_device(&api)
            .map_err(|e| format!("Failed to open Dabao USB HID device {path_str}: {e}"))?;

        let hw = Self {
            device_label: format!(
                "USB HID 0x{BAOCHIP_DABAO_VID:04x}:0x{BAOCHIP_DABAO_PID:04x} (sn:{serial})"
            ),
            device: Mutex::new(HidBackend::Usb(device)),
            hmbl_lock: Mutex::new(()),
            next_request_id: Mutex::new(1),
        };

        let info = hw.query_info()?;
        Ok((hw, info))
    }

    pub fn device_label(&self) -> &str {
        &self.device_label
    }

    fn alloc_request_id(&self) -> u32 {
        let mut guard = self
            .next_request_id
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let id = *guard;
        *guard = guard.wrapping_add(1).max(1);
        id
    }

    /// Sends a binary `HMBL` request over 64-byte USB HID packets and reads the response.
    pub fn dispatch_hmbl(&self, req: &Request) -> Result<Response, String> {
        let _hmbl_guard = self
            .hmbl_lock
            .lock()
            .map_err(|e| format!("HMBL-HID mutex poisoned: {e}"))?;

        let mut raw_frame = Vec::new();
        req.write_to(&mut raw_frame)
            .map_err(|e| format!("Failed to encode HMBL request: {e}"))?;

        let packets = encode_hid_packets(&raw_frame)
            .map_err(|e| format!("Failed to packetize HMBL-HID frame: {e}"))?;

        let mut dev = self
            .device
            .lock()
            .map_err(|e| format!("HID device mutex poisoned: {e}"))?;

        for pkt in packets {
            match &mut *dev {
                HidBackend::Usb(usb) => {
                    // Prepend 0x00 report ID for hid_write when device has no report IDs
                    let mut out = [0u8; HID_PACKET_SIZE + 1];
                    out[1..].copy_from_slice(&pkt);
                    let written = usb
                        .write(&out)
                        .map_err(|e| format!("Dabao HID write failed: {e}"))?;
                    if written == 0 {
                        return Err("Dabao HID write returned 0 bytes".to_string());
                    }
                }
                HidBackend::Tcp(tcp) => {
                    tcp.write_all(&pkt)
                        .map_err(|e| format!("Dabao hosted HID TCP write failed: {e}"))?;
                    let _ = tcp.flush();
                }
            }
        }

        let mut assembler = HidFrameAssembler::new();
        let mut rx_buf = [0u8; HID_PACKET_SIZE];
        loop {
            match &mut *dev {
                HidBackend::Usb(usb) => {
                    let n = usb
                        .read_timeout(&mut rx_buf, HID_READ_TIMEOUT_MS)
                        .map_err(|e| format!("Dabao HID read failed: {e}"))?;
                    if n == 0 {
                        return Err("Timed out waiting for Dabao HID response".to_string());
                    }
                    if n < HID_PACKET_SIZE {
                        return Err(format!(
                            "Short Dabao HID packet: expected {HID_PACKET_SIZE} bytes, got {n}"
                        ));
                    }
                }
                HidBackend::Tcp(tcp) => {
                    tcp.read_exact(&mut rx_buf)
                        .map_err(|e| format!("Dabao hosted HID TCP read failed: {e}"))?;
                }
            }
            if let Some(resp_bytes) = assembler
                .push_packet(&rx_buf)
                .map_err(|e| format!("Dabao HID frame assembly error: {e}"))?
            {
                let mut cursor = Cursor::new(&resp_bytes);
                return Response::read_from(&mut cursor)
                    .map_err(|e| format!("Invalid HMBL response from Dabao HID: {e}"));
            }
        }
    }

    /// Queries live Dabao telemetry + active Ed25519 public key over HMBL-HID.
    pub fn query_info(&self) -> Result<DabaoHardwareInfo, String> {
        let telem_req = Request::new(Opcode::GetDabaoTelemetry, self.alloc_request_id(), vec![])
            .map_err(|e| format!("Failed to build GetDabaoTelemetry: {e}"))?;
        let telem_resp = self.dispatch_hmbl(&telem_req)?;
        if telem_resp.status != StatusCode::Ok {
            return Err("Dabao GetDabaoTelemetry failed".to_string());
        }
        let telem: DabaoSiliconTelemetry = serde_json::from_slice(&telem_resp.payload)
            .map_err(|e| format!("Invalid GetDabaoTelemetry JSON: {e}"))?;

        let pub_req = Request::new(Opcode::GetPublicKey, self.alloc_request_id(), vec![])
            .map_err(|e| format!("Failed to build GetPublicKey: {e}"))?;
        let pub_resp = self.dispatch_hmbl(&pub_req)?;
        if pub_resp.status != StatusCode::Ok {
            return Err("Dabao GetPublicKey failed".to_string());
        }
        let pub_payload: PublicKeyInfo = serde_json::from_slice(&pub_resp.payload)
            .map_err(|e| format!("Invalid GetPublicKey JSON: {e}"))?;

        if pub_payload.public_key_raw.len() != 32 {
            return Err(format!(
                "Expected 32-byte public key from Dabao HID, got {}",
                pub_payload.public_key_raw.len()
            ));
        }
        let mut raw_pub = [0u8; 32];
        raw_pub.copy_from_slice(&pub_payload.public_key_raw);

        Ok(DabaoHardwareInfo {
            chip: "bao1x".to_string(),
            os: "xous-hid".to_string(),
            owc: telem.owc_monotonic_counter,
            tampered: telem.tamper_mesh_status.contains("BREACHED"),
            trng_hex: format!("{:08x}", telem.trng_reseed_count),
            public_key: raw_pub,
        })
    }

    pub fn trigger_tamper(&self) -> Result<(), String> {
        let req = Request::new(Opcode::TriggerTamper, self.alloc_request_id(), vec![])
            .map_err(|e| format!("Failed to build TriggerTamper: {e}"))?;
        let resp = self.dispatch_hmbl(&req)?;
        if resp.status == StatusCode::Ok {
            Ok(())
        } else {
            Err("Dabao TriggerTamper failed".to_string())
        }
    }

    pub fn reset_enclave(&self) -> Result<(), String> {
        let req = Request::new(Opcode::ResetEnclave, self.alloc_request_id(), vec![])
            .map_err(|e| format!("Failed to build ResetEnclave: {e}"))?;
        let resp = self.dispatch_hmbl(&req)?;
        if resp.status == StatusCode::Ok {
            Ok(())
        } else {
            Err("Dabao ResetEnclave failed".to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signature, VerifyingKey};
    use humbled_protocol::{
        BeginSigningRequestPayload, BeginSigningResponsePayload, ChallengeData,
        GetChallengePayload, SessionState, SignRequestPayload, SignResponsePayload,
        SubmitResponsePayload, SubmitResponseResult,
    };
    use sha2::{Digest, Sha256};

    #[test]
    fn test_hosted_dabao_emu_hid_roundtrip() {
        let Ok(addr) = std::env::var("HUMBLED_DABAO_EMU") else {
            return;
        };
        let target = if addr.trim().is_empty() {
            "127.0.0.1:6197".to_string()
        } else {
            addr
        };
        let (hw, info) = DabaoHidHardware::connect_tcp(&target)
            .expect("connect to live Xous dabao-emu HID TCP bridge");
        assert_eq!(info.chip, "bao1x");
        assert_eq!(info.os, "xous-hid");
        assert_ne!(info.public_key, [0u8; 32]);

        let ping = Request::new(Opcode::Ping, 99, b"railbao-hid-ok".to_vec()).unwrap();
        let resp = hw.dispatch_hmbl(&ping).expect("HMBL-HID Ping");
        assert_eq!(resp.status, StatusCode::Ok);
        assert_eq!(resp.payload, b"railbao-hid-ok");

        // Full 1P* challenge-gated Ed25519 signing over HMBL-HID
        let payload_to_sign = b"ssh-ed25519-hosted-xous-e2e-test".to_vec();
        let digest = hex::encode(Sha256::digest(&payload_to_sign));
        let begin_payload = serde_json::to_vec(&BeginSigningRequestPayload::new(
            digest,
            payload_to_sign.len(),
            60,
        ))
        .unwrap();
        let begin_resp = hw
            .dispatch_hmbl(&Request::new(Opcode::BeginSigningRequest, 100, begin_payload).unwrap())
            .unwrap();
        assert_eq!(begin_resp.status, StatusCode::Ok);
        let begin: BeginSigningResponsePayload =
            serde_json::from_slice(&begin_resp.payload).unwrap();

        let pw_chars: Vec<char> = "ha".chars().collect();
        let mut req_id = 101u32;
        loop {
            let get_chal_payload = serde_json::to_vec(&GetChallengePayload {
                session_id: begin.session_id.clone(),
            })
            .unwrap();
            let ch_resp = hw
                .dispatch_hmbl(
                    &Request::new(Opcode::GetChallenge, req_id, get_chal_payload).unwrap(),
                )
                .unwrap();
            req_id += 1;
            assert_eq!(ch_resp.status, StatusCode::Ok);
            let ch: ChallengeData = serde_json::from_slice(&ch_resp.payload).unwrap();
            let target_char =
                pw_chars[(ch.round.saturating_sub(1) as usize) % pw_chars.len()].to_string();
            let mut answer_dir = "Skip".to_string();
            for (color, chars) in &ch.color_buckets {
                if chars.iter().any(|c| c == &target_char) {
                    if let Some(dir) = ch.legend.get(color) {
                        answer_dir = dir.clone();
                        break;
                    }
                }
            }
            let sub_payload = serde_json::to_vec(&SubmitResponsePayload::new(
                begin.session_id.clone(),
                ch.round,
                answer_dir,
            ))
            .unwrap();
            let sub_resp = hw
                .dispatch_hmbl(&Request::new(Opcode::SubmitResponse, req_id, sub_payload).unwrap())
                .unwrap();
            req_id += 1;
            assert_eq!(sub_resp.status, StatusCode::Ok);
            let res: SubmitResponseResult = serde_json::from_slice(&sub_resp.payload).unwrap();
            if res.status != SessionState::Challenging {
                assert_eq!(res.status, SessionState::Authorized);
                break;
            }
        }

        let sign_payload = serde_json::to_vec(&SignRequestPayload {
            data: payload_to_sign.clone(),
            key_fingerprint: None,
        })
        .unwrap();
        let sign_resp = hw
            .dispatch_hmbl(&Request::new(Opcode::Sign, req_id, sign_payload).unwrap())
            .unwrap();
        assert_eq!(sign_resp.status, StatusCode::Ok);
        let signed: SignResponsePayload = serde_json::from_slice(&sign_resp.payload).unwrap();
        assert_eq!(signed.signature_raw.len(), 64);

        let vk = VerifyingKey::from_bytes(&info.public_key).unwrap();
        let sig = Signature::from_slice(&signed.signature_raw).unwrap();
        vk.verify_strict(&payload_to_sign, &sig)
            .expect("Ed25519 signature from Xous humbled-enclave must verify");
        println!(
            "Xous dabao-emu E2E verified: pubkey={:02x?}, owc={}",
            &info.public_key[..4],
            info.owc
        );
    }
}
