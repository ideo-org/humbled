//! Physical Baochip Dabao USB CDC-ACM Serial Hardware Bridge
//!
//! Communicates with the real Baochip-1x (Dabao) hardware running Xous OS
//! over `/dev/cu.usbmodem*` (macOS) or `/dev/ttyACM*` (Linux) at 1,000,000 baud 8N1.
//!
//! # Version Reporting
//!
//! The `HUMBLED_INFO:` response from Xous firmware includes `chip`, `os`, `owc`, `tampered`,
//! `trng_hex`, and `pub` fields, but NOT a `signer_version` field. To expose the Xous
//! firmware version, xous-core would need to be modified to include it in the response.
//! The host-side signer version (SIGNER_VERSION) is used instead for "Signer Backend".

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
#[cfg(unix)]
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct DabaoHardwareInfo {
    pub chip: String,
    pub os: String,
    pub owc: u64,
    pub tampered: bool,
    pub trng_hex: String,
    pub public_key: [u8; 32],
}

#[derive(Debug, Clone)]
pub struct DabaoHardwareSignResult {
    pub signature: [u8; 64],
    pub owc: u64,
    pub trng_hex: String,
}

pub struct DabaoSerialHardware {
    port_path: String,
    file: Mutex<File>,
    hmbl_lock: Mutex<()>,
}

impl DabaoSerialHardware {
    /// Opens the physical Dabao USB CDC-ACM serial port, configures 1,000,000 baud raw mode,
    /// and verifies the `humbled info` handshake with the on-chip Xous enclave.
    /// If the Dabao is sitting in the `boot1` baremetal bootloader REPL, automatically issues
    /// `boot\r` and waits for Xous OS to enumerate before retrying once.
    pub fn connect(port_path: &str) -> Result<(Self, DabaoHardwareInfo), String> {
        Self::connect_inner(port_path, true)
    }

    fn connect_inner(
        port_path: &str,
        allow_boot1_autoboot: bool,
    ) -> Result<(Self, DabaoHardwareInfo), String> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(port_path)
            .map_err(|e| format!("Failed to open Dabao serial port {port_path}: {e}"))?;

        #[cfg(unix)]
        {
            if let Ok(cloned) = file.try_clone() {
                let _ = Command::new("stty")
                    .args(["raw", "-echo", "-ixon", "1000000"])
                    .stdin(Stdio::from(cloned))
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }

        let hw = Self {
            port_path: port_path.to_string(),
            file: Mutex::new(file),
            hmbl_lock: Mutex::new(()),
        };

        match hw.query_info() {
            Ok(info) => Ok((hw, info)),
            Err(err) if allow_boot1_autoboot && err.starts_with("BOOT1_MODE:") => {
                println!(
                    "[INFO] Dabao on {} is in boot1 bootloader; issuing `boot` to start Xous OS...",
                    port_path
                );
                if let Ok(mut guard) = hw.file.lock() {
                    let _ = guard.write_all(b"boot\r");
                    let _ = guard.flush();
                }
                drop(hw);
                std::thread::sleep(Duration::from_millis(2500));
                let next_port = Self::autodetect_port().unwrap_or_else(|| port_path.to_string());
                Self::connect_inner(&next_port, false)
            }
            Err(err) => Err(err),
        }
    }

    pub fn port_path(&self) -> &str {
        &self.port_path
    }

    /// Auto-detects a connected Baochip Dabao USB serial device on macOS, Linux, or Windows.
    #[cfg(unix)]
    pub fn autodetect_port() -> Option<String> {
        if let Ok(entries) = std::fs::read_dir("/dev") {
            let mut candidates: Vec<String> = entries
                .flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().to_string();
                    if name.starts_with("cu.usbmodem") || name.starts_with("ttyACM") {
                        Some(format!("/dev/{name}"))
                    } else {
                        None
                    }
                })
                .collect();
            candidates.sort();
            return candidates.into_iter().next();
        }
        None
    }

    /// Auto-detects a connected Baochip Dabao COM port on Windows.
    #[cfg(windows)]
    pub fn autodetect_port() -> Option<String> {
        for i in 1..=32 {
            let port = format!("COM{i}");
            if let Ok(file) = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&port)
            {
                drop(file);
                return Some(port);
            }
        }
        None
    }

    /// Sends a command line with 8-byte pacing so Baochip's 16-entry keyboard queue never overflows,
    /// and reads lines until a matching `HUMBLED_*` response prefix is received.
    fn exchange(
        &self,
        cmd: &str,
        expected_prefixes: &[&str],
        timeout_ms: u64,
    ) -> Result<String, String> {
        let mut guard = self
            .file
            .lock()
            .map_err(|e| format!("Serial mutex poisoned: {e}"))?;

        // Drain any stale pending bytes from console and flush line noise with a leading '\r'
        drain_pending(&mut guard);
        let _ = guard.write_all(b"\r");
        let _ = guard.flush();
        std::thread::sleep(Duration::from_millis(15));
        drain_pending(&mut guard);

        let full_cmd = format!("{cmd}\r");
        let bytes = full_cmd.as_bytes();
        for chunk in bytes.chunks(8) {
            guard
                .write_all(chunk)
                .map_err(|e| format!("Serial write failed on {}: {e}", self.port_path))?;
            let _ = guard.flush();
            std::thread::sleep(Duration::from_millis(10));
        }

        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        let mut acc = String::new();
        let mut buf = [0u8; 256];

        while Instant::now() < deadline {
            if !wait_readable(&guard, 100) {
                continue;
            }
            match guard.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    let chunk_str = String::from_utf8_lossy(&buf[..n]);
                    acc.push_str(&chunk_str);
                    // Only inspect complete newline-terminated lines so multi-packet
                    // responses (e.g. long `HUMBLED_HMBL:` hex payloads) are never
                    // returned truncated mid-frame.
                    let Some(nl_pos) = acc.rfind('\n') else {
                        continue;
                    };
                    let complete = &acc[..nl_pos];
                    let mut saw_stock_help = false;
                    let mut saw_boot1_help = false;
                    for line in complete.lines() {
                        let clean = line.trim();
                        for prefix in expected_prefixes {
                            if let Some(pos) = clean.find(prefix) {
                                return Ok(clean[pos..].to_string());
                            }
                        }
                        if clean.starts_with("HUMBLED_ERR:") {
                            return Err(clean.trim_start_matches("HUMBLED_ERR:").to_string());
                        }
                        if clean.contains("Commands: echo, ver") {
                            saw_stock_help = true;
                        }
                        if clean.contains("Commands include:") && clean.contains("boot") {
                            saw_boot1_help = true;
                        }
                    }
                    if saw_boot1_help {
                        return Err(
                            "BOOT1_MODE: Dabao is in boot1 bootloader REPL (not Xous OS yet)."
                                .to_string(),
                        );
                    }
                    if saw_stock_help {
                        return Err(
                            "Connected Dabao is running stock dabao-console without `humbled` firmware. Flash apps.uf2 first."
                                .to_string(),
                        );
                    }
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
                Err(e) => {
                    return Err(format!("Serial read error on {}: {e}", self.port_path));
                }
            }
        }

        Err(format!(
            "Timed out waiting for Dabao response to `{cmd}` (buffer: {})",
            acc.trim()
        ))
    }

    pub fn query_info(&self) -> Result<DabaoHardwareInfo, String> {
        let line = self.exchange("humbled info", &["HUMBLED_INFO:"], 3000)?;
        let body = line.trim_start_matches("HUMBLED_INFO:");
        let mut chip = String::from("bao1x");
        let mut os = String::from("xous");
        let mut owc = 0u64;
        let mut tampered = false;
        let mut trng_hex = String::new();
        let mut pub_hex = String::new();

        for part in body.split(':') {
            if let Some((k, v)) = part.split_once('=') {
                match k {
                    "chip" => chip = v.to_string(),
                    "os" => os = v.to_string(),
                    "owc" => owc = v.parse().unwrap_or(0),
                    "tampered" => tampered = v == "true",
                    "trng_hex" => trng_hex = v.to_string(),
                    "pub" => pub_hex = v.to_string(),
                    _ => {}
                }
            }
        }

        let pub_bytes =
            hex::decode(&pub_hex).map_err(|e| format!("Invalid public key hex from Dabao: {e}"))?;
        if pub_bytes.len() != 32 {
            return Err(format!(
                "Expected 32-byte public key from Dabao, got {}",
                pub_bytes.len()
            ));
        }
        let mut public_key = [0u8; 32];
        public_key.copy_from_slice(&pub_bytes);

        Ok(DabaoHardwareInfo {
            chip,
            os,
            owc,
            tampered,
            trng_hex,
            public_key,
        })
    }

    /// Dispatches an HMBL v1 Request directly into the on-chip Baochip Xous 1P* enclave
    /// via `humbled hmbl_clear` -> `humbled hmbl_rx <hex>` -> `humbled hmbl_exec`.
    /// Unauthenticated raw `humbled sign` is permanently removed; signing occurs on silicon
    /// only after full 1P* superposition collapse.
    pub fn dispatch_hmbl(
        &self,
        req: &humbled_protocol::Request,
    ) -> Result<humbled_protocol::Response, String> {
        let _hmbl_guard = self
            .hmbl_lock
            .lock()
            .map_err(|e| format!("HMBL mutex poisoned: {e}"))?;
        let mut raw_frame = Vec::new();
        req.write_to(&mut raw_frame)
            .map_err(|e| format!("Failed to encode HMBL frame: {e}"))?;

        let _ = self.exchange("humbled hmbl_clear", &["HUMBLED_OK:"], 2000)?;
        let hex_frame = hex::encode(&raw_frame);
        for chunk in hex_frame.as_bytes().chunks(64) {
            let chunk_str = std::str::from_utf8(chunk).unwrap_or("");
            let cmd = format!("humbled hmbl_rx {chunk_str}");
            let _ = self.exchange(&cmd, &["HUMBLED_OK:"], 2000)?;
        }
        let line = self.exchange(
            "humbled hmbl_exec",
            &["HUMBLED_HMBL:", "HUMBLED_HMBL_CHUNKED:"],
            6000,
        )?;
        let hex_resp = if let Some(inline) = line.strip_prefix("HUMBLED_HMBL:") {
            inline.trim().to_string()
        } else if let Some(len_str) = line.strip_prefix("HUMBLED_HMBL_CHUNKED:") {
            let total_len: usize = len_str
                .trim()
                .parse()
                .map_err(|e| format!("Invalid HUMBLED_HMBL_CHUNKED length from Dabao: {e}"))?;
            let mut assembled = String::with_capacity(total_len);
            while assembled.len() < total_len {
                let offset = assembled.len();
                let chunk_line = self.exchange(
                    &format!("humbled hmbl_tx {offset}"),
                    &["HUMBLED_HMBL_CHUNK:"],
                    3000,
                )?;
                let expected_prefix = format!("HUMBLED_HMBL_CHUNK:{offset}:");
                let chunk = chunk_line
                    .strip_prefix(&expected_prefix)
                    .ok_or_else(|| format!("Unexpected HMBL TX chunk header: {chunk_line}"))?
                    .trim();
                if chunk.is_empty() {
                    return Err(format!(
                        "Truncated HMBL TX stream from Dabao at offset {offset}/{total_len}"
                    ));
                }
                assembled.push_str(chunk);
            }
            assembled
        } else {
            return Err(format!("Unexpected HMBL exec response from Dabao: {line}"));
        };
        let resp_bytes = hex::decode(hex_resp.trim())
            .map_err(|e| format!("Invalid HUMBLED_HMBL response hex from Dabao: {e}"))?;
        let mut cursor = std::io::Cursor::new(&resp_bytes);
        humbled_protocol::Response::read_from(&mut cursor)
            .map_err(|e| format!("Malformed HMBL response frame from Dabao: {e}"))
    }

    pub fn trigger_tamper(&self) -> Result<(), String> {
        let _ = self.exchange("humbled tamper", &["HUMBLED_TAMPER:"], 2000)?;
        Ok(())
    }

    pub fn reset_enclave(&self) -> Result<(), String> {
        let _ = self.exchange("humbled reset", &["HUMBLED_RESET:"], 3000)?;
        Ok(())
    }
}

#[cfg(unix)]
fn wait_readable(file: &File, timeout_ms: i32) -> bool {
    use std::os::unix::io::AsRawFd;
    #[repr(C)]
    struct PollFd {
        fd: i32,
        events: i16,
        revents: i16,
    }
    const POLLIN: i16 = 0x0001;
    extern "C" {
        fn poll(fds: *mut PollFd, nfds: u32, timeout: i32) -> i32;
    }
    let mut pfd = PollFd {
        fd: file.as_raw_fd(),
        events: POLLIN,
        revents: 0,
    };
    let rc = unsafe { poll(&mut pfd as *mut PollFd, 1, timeout_ms) };
    rc > 0 && (pfd.revents & POLLIN) != 0
}

#[cfg(not(unix))]
fn wait_readable(_file: &File, _timeout_ms: i32) -> bool {
    true
}

fn drain_pending(file: &mut File) {
    let mut scratch = [0u8; 256];
    while wait_readable(file, 20) {
        match file.read(&mut scratch) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
    }
}
