//! On-Chip Baochip-1x / Dabao Xous Enclave Command Processor
//!
//! Runs the authoritative `SignerService` (`1P*` entangled superposition, 4-of-12 TRNG legend
//! rotation, persistent escalation, exponential step-down, and Ed25519 signing) directly
//! inside Baochip Xous OS (`apps.uf2`) over USB CDC-ACM / UART2 (`PB13`/`PB14` 1,000,000 baud).
//!
//! Unauthenticated raw signing commands (`humbled clear`, `humbled data`, `humbled sign`) are
//! permanently disabled here: signatures are ONLY released after a full `1P*` challenge session
//! collapses to `Authorized` inside `SignerService::dispatch`.

use std::collections::HashMap;
use std::io::Cursor;

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use ed25519_dalek::SigningKey;
use humbled_protocol::{Opcode, Request, Response, MAX_PAYLOAD_LEN};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zeroize::Zeroize;

use crate::kdf_vault::{seal_seed, unseal_seed, SealedSeedVault};
use crate::{SignerService, DABAO_STATIC_SEED};

/// Persisted key material + metadata stored in Baochip RRAM slots.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistentKeyRecord {
    pub seed: [u8; 32],
    pub comment: String,
    pub is_hardcoded: bool,
    pub created_at: u64,
}

/// Complete on-chip `1P*` enclave state persisted across Baochip reboots.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistentEnclaveState {
    pub version: u32,
    pub onboarded: bool,
    pub password: String,
    pub direction_legend: HashMap<String, String>,
    pub palette_colors: HashMap<String, String>,
    pub ssh_min_rounds: u32,
    pub admin_min_rounds: u32,
    pub custom_rounds: Option<u32>,
    pub round_timeout_secs: u64,
    pub decoy_rounds_enabled: bool,
    pub ssh_recent_failures: u32,
    pub admin_recent_failures: u32,
    pub owc: u64,
    pub tampered: bool,
    pub keys: Vec<PersistentKeyRecord>,
    pub active_key_index: usize,
}

/// Maximum hex-staged HMBL frame size (14-byte HMBL header + 64 KB payload).
pub const MAX_STAGED_HMBL_FRAME_BYTES: usize = MAX_PAYLOAD_LEN + 14;
/// Maximum hex characters returned inline in a single Xous console line
/// (Xous `log-server` / `println!` truncates lines around 1024 bytes).
pub const MAX_INLINE_HMBL_HEX: usize = 512;

/// Stateful on-chip enclave wrapper for Baochip Dabao (`humbled-enclave` / `dabao-console`).
pub struct DabaoConsoleEnclave {
    signer: SignerService,
    staged_rx: Vec<u8>,
    staged_tx: String,
    dirty: bool,
    chip_unique_salt: [u8; 16],
    sealed_vault: Option<SealedSeedVault>,
    volatile_locked: bool,
    public_key_bytes: [u8; 32],
    key_comment: String,
}

impl Default for DabaoConsoleEnclave {
    fn default() -> Self {
        Self::new()
    }
}

fn fill_trng_bytes(trng: &crate::dabao_enclave::DabaoTrng, out: &mut [u8]) {
    for chunk in out.chunks_mut(4) {
        let w = trng.next_u32_hardware().to_le_bytes();
        chunk.copy_from_slice(&w[..chunk.len()]);
    }
}

fn derive_hb03_pw_key(kek: &[u8; 32], salt: &[u8; 16]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(kek);
    h.update(salt);
    h.update(b"hb03-pw");
    h.finalize().into()
}

fn draw_trng_bytes(signer: &SignerService, out: &mut [u8]) {
    if let Ok(lock) = signer.inner.lock() {
        fill_trng_bytes(&lock.enclave.trng, out);
    }
}

fn extract_active_pub_and_comment(signer: &SignerService) -> ([u8; 32], String) {
    if let Ok(lock) = signer.inner.lock() {
        if let Some(k) = lock
            .keys
            .get(lock.active_key_index)
            .or_else(|| lock.keys.first())
        {
            return (k.signing_key.verifying_key().to_bytes(), k.comment.clone());
        }
    }
    ([0u8; 32], "dabao@humbled-chip".to_string())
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
        let mut chip_unique_salt = [0u8; 16];
        draw_trng_bytes(&signer, &mut chip_unique_salt);
        let (public_key_bytes, key_comment) = extract_active_pub_and_comment(&signer);
        Self {
            signer,
            staged_rx: Vec::new(),
            staged_tx: String::new(),
            dirty: false,
            chip_unique_salt,
            sealed_vault: None,
            volatile_locked: false,
            public_key_bytes,
            key_comment,
        }
    }

    /// Creates a deterministic dev-mode Xous enclave instance (for simulator / CI verification).
    pub fn new() -> Self {
        let signer = SignerService::with_seed(DABAO_STATIC_SEED, "dabao@humbled-chip");
        signer.set_1p_star_credentials("ha", Some(2), None, true);
        let mut chip_unique_salt = [0u8; 16];
        draw_trng_bytes(&signer, &mut chip_unique_salt);
        let (public_key_bytes, key_comment) = extract_active_pub_and_comment(&signer);
        Self {
            signer,
            staged_rx: Vec::new(),
            staged_tx: String::new(),
            dirty: false,
            chip_unique_salt,
            sealed_vault: None,
            volatile_locked: false,
            public_key_bytes,
            key_comment,
        }
    }

    /// Returns `true` when the Ed25519 `SigningKey` is sealed in RRAM and absent from volatile SRAM.
    pub fn is_vault_locked(&self) -> bool {
        self.volatile_locked
    }

    /// Zeroizes volatile SRAM working keys and locks the enclave until unlocked with `passphrase`.
    pub fn lock_vault(&mut self) {
        if let Ok(mut lock) = self.signer.inner.lock() {
            for k in lock.keys.iter_mut() {
                let mut zero_bytes = [0u8; 32];
                k.signing_key = SigningKey::from_bytes(&zero_bytes);
                zero_bytes.zeroize();
            }
            lock.keys.clear();
            lock.active_session = None;
            for ch in lock.password.iter_mut() {
                *ch = '\0';
            }
            lock.password.clear();
        }
        self.volatile_locked = true;
    }

    /// Derives `Key_wrap = KDF(passphrase, chip_unique_salt)` and decrypts the RRAM-sealed
    /// Ed25519 `SigningKey` strictly into volatile SRAM.
    pub fn unlock_vault(&mut self, passphrase: &str) -> Result<(), String> {
        let sealed = self
            .sealed_vault
            .as_ref()
            .ok_or_else(|| "VAULT_UNLOCK_FAILED: no sealed RRAM vault present".to_string())?;
        let seed = unseal_seed(sealed, passphrase)?;
        self.signer
            .load_from_seed(*seed, &self.key_comment)
            .map_err(|e| format!("VAULT_UNLOCK_FAILED: {e}"))?;
        if let Ok(mut lock) = self.signer.inner.lock() {
            lock.password = passphrase.chars().collect();
        }
        self.volatile_locked = false;
        Ok(())
    }

    /// Returns `true` if enclave state mutated since the last persistence flush, clearing the flag.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::replace(&mut self.dirty, false)
    }

    /// Exports an AES-256-GCM sealed compact binary snapshot (`HB02`) for Baochip RRAM slots.
    /// Never writes the plaintext Ed25519 seed or user passphrase.
    pub fn export_compact_state(&self) -> Vec<u8> {
        let mut lock = self.signer.inner.lock().expect("signer mutex poisoned");
        let mut out = Vec::with_capacity(256);
        out.extend_from_slice(b"HB02");
        out.push(u8::from(lock.onboarded));
        out.push(u8::from(lock.enclave.tamper.is_tampered()));
        out.push(u8::from(lock.decoy_rounds_enabled));
        out.push(lock.ssh_profile.min_rounds.min(30) as u8);
        out.push(lock.admin_profile.min_rounds.min(30) as u8);
        out.push(lock.custom_rounds.unwrap_or(0).min(30) as u8);
        out.push(lock.round_timeout_secs.clamp(10, 60) as u8);
        out.extend_from_slice(
            &(lock.throttle_ssh.recent_failures().min(u16::MAX as u32) as u16).to_le_bytes(),
        );
        out.extend_from_slice(
            &(lock.throttle_admin.recent_failures().min(u16::MAX as u32) as u16).to_le_bytes(),
        );
        out.extend_from_slice(&lock.enclave.owc.get().to_le_bytes());

        let active_key = lock
            .keys
            .get(lock.active_key_index)
            .or_else(|| lock.keys.first());

        let (pub_bytes, comment_str, sealed) = if let Some(k) = active_key {
            let mut seed = zeroize::Zeroizing::new(k.signing_key.to_bytes());
            let pw: String = lock.password.iter().collect();
            let mut nonce = [0u8; 12];
            fill_trng_bytes(&lock.enclave.trng, &mut nonce);
            let sealed = seal_seed(&seed, &pw, &self.chip_unique_salt, &nonce)
                .expect("AES-256-GCM vault seal");
            seed.zeroize();
            (
                k.signing_key.verifying_key().to_bytes(),
                k.comment.clone(),
                sealed,
            )
        } else if let Some(ref existing_sealed) = self.sealed_vault {
            (
                self.public_key_bytes,
                self.key_comment.clone(),
                existing_sealed.clone(),
            )
        } else {
            let mut nonce = [0u8; 12];
            fill_trng_bytes(&lock.enclave.trng, &mut nonce);
            let zero_seed = [0u8; 32];
            let sealed = seal_seed(&zero_seed, "tampered", &self.chip_unique_salt, &nonce)
                .expect("AES-256-GCM vault seal");
            (self.public_key_bytes, self.key_comment.clone(), sealed)
        };

        out.extend_from_slice(&pub_bytes);
        out.extend_from_slice(&sealed.salt);
        out.extend_from_slice(&sealed.nonce);
        out.extend_from_slice(&sealed.pw_verifier);
        out.extend_from_slice(&sealed.ciphertext_and_tag);

        let comment = comment_str.as_bytes();
        let comment_len = comment.len().min(64);
        out.push(comment_len as u8);
        out.extend_from_slice(&comment[..comment_len]);

        let legend_entries: Vec<(&String, &String)> =
            lock.direction_legend.iter().take(4).collect();
        out.push(legend_entries.len() as u8);
        for (color, dir) in legend_entries {
            let cb = color.as_bytes();
            let cl = cb.len().min(32);
            out.push(cl as u8);
            out.extend_from_slice(&cb[..cl]);
            out.push(dir.as_bytes().first().copied().unwrap_or(b'U'));
        }
        out
    }

    /// Exports an AES-256-GCM sealed compact binary snapshot (`HB03`) wrapped with the
    /// hardware-bound Keystore KEK so the enclave auto-unseals into SRAM on reboot without
    /// ever asking the user to disclose their 1P* passphrase.
    pub fn export_compact_state_with_kek(&self, kek: &[u8; 32]) -> Vec<u8> {
        let kek_pass = hex::encode(kek);
        let mut lock = self.signer.inner.lock().expect("signer mutex poisoned");
        let mut out = Vec::with_capacity(320);
        out.extend_from_slice(b"HB03");
        out.push(u8::from(lock.onboarded));
        out.push(u8::from(lock.enclave.tamper.is_tampered()));
        out.push(u8::from(lock.decoy_rounds_enabled));
        out.push(lock.ssh_profile.min_rounds.min(30) as u8);
        out.push(lock.admin_profile.min_rounds.min(30) as u8);
        out.push(lock.custom_rounds.unwrap_or(0).min(30) as u8);
        out.push(lock.round_timeout_secs.clamp(10, 60) as u8);
        out.extend_from_slice(
            &(lock.throttle_ssh.recent_failures().min(u16::MAX as u32) as u16).to_le_bytes(),
        );
        out.extend_from_slice(
            &(lock.throttle_admin.recent_failures().min(u16::MAX as u32) as u16).to_le_bytes(),
        );
        out.extend_from_slice(&lock.enclave.owc.get().to_le_bytes());

        let active_key = lock
            .keys
            .get(lock.active_key_index)
            .or_else(|| lock.keys.first());

        let mut nonce = [0u8; 12];
        fill_trng_bytes(&lock.enclave.trng, &mut nonce);

        let (pub_bytes, comment_str, sealed) = if let Some(k) = active_key {
            let mut seed = zeroize::Zeroizing::new(k.signing_key.to_bytes());
            let sealed = seal_seed(&seed, &kek_pass, &self.chip_unique_salt, &nonce)
                .expect("AES-256-GCM HB03 vault seal");
            seed.zeroize();
            (
                k.signing_key.verifying_key().to_bytes(),
                k.comment.clone(),
                sealed,
            )
        } else {
            let zero_seed = [0u8; 32];
            let sealed = seal_seed(&zero_seed, &kek_pass, &self.chip_unique_salt, &nonce)
                .expect("AES-256-GCM HB03 vault seal");
            (self.public_key_bytes, self.key_comment.clone(), sealed)
        };

        out.extend_from_slice(&pub_bytes);
        out.extend_from_slice(&sealed.salt);
        out.extend_from_slice(&sealed.nonce);
        out.extend_from_slice(&sealed.pw_verifier);
        out.extend_from_slice(&sealed.ciphertext_and_tag);

        let comment = comment_str.as_bytes();
        let comment_len = comment.len().min(64);
        out.push(comment_len as u8);
        out.extend_from_slice(&comment[..comment_len]);

        let legend_entries: Vec<(&String, &String)> =
            lock.direction_legend.iter().take(4).collect();
        out.push(legend_entries.len() as u8);
        for (color, dir) in legend_entries {
            let cb = color.as_bytes();
            let cl = cb.len().min(32);
            out.push(cl as u8);
            out.extend_from_slice(&cb[..cl]);
            out.push(dir.as_bytes().first().copied().unwrap_or(b'U'));
        }

        let pw: String = lock.password.iter().collect();
        let pw_key = derive_hb03_pw_key(kek, &sealed.salt);
        let cipher = Aes256Gcm::new_from_slice(&pw_key).expect("AES-256-GCM key");
        let pw_ct = cipher
            .encrypt(Nonce::from_slice(&sealed.nonce), pw.as_bytes())
            .expect("AES-256-GCM pw seal");
        out.extend_from_slice(&(pw_ct.len() as u16).to_le_bytes());
        out.extend_from_slice(&pw_ct);
        out
    }

    /// Restores `DabaoConsoleEnclave` from `HB03` (auto-unsealed via Keystore KEK), `HB02`, or `HB01`.
    pub fn from_compact_state_with_kek(
        bytes: &[u8],
        hw_entropy_words: &[u32],
        kek: &[u8; 32],
    ) -> Result<Self, String> {
        if bytes.len() >= 4 && &bytes[0..4] == b"HB03" {
            return Self::from_compact_state_hb03(bytes, hw_entropy_words, kek);
        }
        Self::from_compact_state(bytes, hw_entropy_words)
    }

    /// Restores `DabaoConsoleEnclave` from a compact binary RRAM snapshot (`HB02` sealed or legacy `HB01`).
    pub fn from_compact_state(bytes: &[u8], hw_entropy_words: &[u32]) -> Result<Self, String> {
        if bytes.len() >= 4 && &bytes[0..4] == b"HB02" {
            return Self::from_compact_state_hb02(bytes, hw_entropy_words);
        }
        Self::from_compact_state_hb01(bytes, hw_entropy_words)
    }

    fn from_compact_state_hb02(bytes: &[u8], hw_entropy_words: &[u32]) -> Result<Self, String> {
        // 4 ("HB02") + 19 (policy/owc) + 32 (pub) + 16 (salt) + 12 (nonce) + 32 (verifier) + 48 (ct) + 2 (lens)
        if bytes.len() < 4 + 19 + 32 + 16 + 12 + 32 + 48 + 2 {
            return Err("Invalid HB02 compact state length".to_string());
        }
        let mut pos = 4;
        let onboarded = bytes[pos] != 0;
        let tampered = bytes[pos + 1] != 0;
        let decoy_rounds_enabled = bytes[pos + 2] != 0;
        let ssh_min_rounds = (bytes[pos + 3] as u32).clamp(2, 30);
        let admin_min_rounds = (bytes[pos + 4] as u32).clamp(6, 30);
        let custom_rounds = if bytes[pos + 5] == 0 {
            None
        } else {
            Some((bytes[pos + 5] as u32).clamp(1, 30))
        };
        let round_timeout_secs = (bytes[pos + 6] as u64).clamp(10, 60);
        pos += 7;

        let ssh_recent_failures = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]) as u32;
        let admin_recent_failures = u16::from_le_bytes([bytes[pos + 2], bytes[pos + 3]]) as u32;
        pos += 4;

        let owc = u64::from_le_bytes(bytes[pos..pos + 8].try_into().map_err(|_| "bad owc")?);
        pos += 8;

        let mut public_key_bytes = [0u8; 32];
        public_key_bytes.copy_from_slice(&bytes[pos..pos + 32]);
        pos += 32;

        let mut salt = [0u8; 16];
        salt.copy_from_slice(&bytes[pos..pos + 16]);
        pos += 16;

        let mut nonce = [0u8; 12];
        nonce.copy_from_slice(&bytes[pos..pos + 12]);
        pos += 12;

        let mut pw_verifier = [0u8; 32];
        pw_verifier.copy_from_slice(&bytes[pos..pos + 32]);
        pos += 32;

        let mut ciphertext_and_tag = [0u8; 48];
        ciphertext_and_tag.copy_from_slice(&bytes[pos..pos + 48]);
        pos += 48;

        let comment_len = bytes[pos] as usize;
        pos += 1;
        if pos + comment_len > bytes.len() {
            return Err("Truncated HB02 comment".to_string());
        }
        let comment = std::str::from_utf8(&bytes[pos..pos + comment_len])
            .unwrap_or("dabao@humbled-chip")
            .to_string();
        pos += comment_len;

        if pos >= bytes.len() {
            return Err("Truncated HB02 legend".to_string());
        }
        let legend_count = bytes[pos] as usize;
        pos += 1;
        let mut legend = HashMap::new();
        for _ in 0..legend_count {
            if pos >= bytes.len() {
                return Err("Truncated HB02 legend entry".to_string());
            }
            let cl = bytes[pos] as usize;
            pos += 1;
            if pos + cl + 1 > bytes.len() {
                return Err("Truncated HB02 legend color".to_string());
            }
            let color = std::str::from_utf8(&bytes[pos..pos + cl])
                .unwrap_or("CRIMSON")
                .to_string();
            pos += cl;
            let dir = (bytes[pos] as char).to_string();
            pos += 1;
            legend.insert(color, dir);
        }

        // Start with volatile SRAM locked: SigningKey is NOT loaded into RAM until unlock_vault().
        let signer = SignerService::empty();
        {
            let mut lock = signer.inner.lock().map_err(|e| e.to_string())?;
            if !hw_entropy_words.is_empty() {
                lock.enclave.trng.mix_hardware_entropy(hw_entropy_words);
            }
            lock.onboarded = onboarded;
            if !legend.is_empty() {
                lock.direction_legend = legend;
            }
            lock.ssh_profile.min_rounds = ssh_min_rounds;
            lock.admin_profile.min_rounds = admin_min_rounds;
            lock.custom_rounds = custom_rounds;
            lock.round_timeout_secs = round_timeout_secs;
            lock.decoy_rounds_enabled = decoy_rounds_enabled;
            lock.throttle_ssh.set_recent_failures(ssh_recent_failures);
            lock.throttle_admin
                .set_recent_failures(admin_recent_failures);
            lock.enclave.owc.reset(owc);
            if tampered {
                lock.enclave
                    .tamper
                    .trigger_tamper("Restored tampered latch from RRAM");
                lock.keys.clear();
            }
        }

        let sealed_vault = if tampered {
            None
        } else {
            Some(SealedSeedVault {
                salt,
                nonce,
                pw_verifier,
                ciphertext_and_tag,
            })
        };

        Ok(Self {
            signer,
            staged_rx: Vec::new(),
            staged_tx: String::new(),
            dirty: false,
            chip_unique_salt: salt,
            sealed_vault,
            volatile_locked: true,
            public_key_bytes,
            key_comment: comment,
        })
    }

    fn from_compact_state_hb03(
        bytes: &[u8],
        hw_entropy_words: &[u32],
        kek: &[u8; 32],
    ) -> Result<Self, String> {
        if bytes.len() < 4 + 19 + 32 + 16 + 12 + 32 + 48 + 4 {
            return Err("Invalid HB03 compact state length".to_string());
        }
        let mut pos = 4;
        let onboarded = bytes[pos] != 0;
        let tampered = bytes[pos + 1] != 0;
        let decoy_rounds_enabled = bytes[pos + 2] != 0;
        let ssh_min_rounds = (bytes[pos + 3] as u32).clamp(2, 30);
        let admin_min_rounds = (bytes[pos + 4] as u32).clamp(6, 30);
        let custom_rounds = if bytes[pos + 5] == 0 {
            None
        } else {
            Some((bytes[pos + 5] as u32).clamp(1, 30))
        };
        let round_timeout_secs = (bytes[pos + 6] as u64).clamp(10, 60);
        pos += 7;

        let ssh_recent_failures = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]) as u32;
        let admin_recent_failures = u16::from_le_bytes([bytes[pos + 2], bytes[pos + 3]]) as u32;
        pos += 4;

        let owc = u64::from_le_bytes(bytes[pos..pos + 8].try_into().map_err(|_| "bad owc")?);
        pos += 8;

        let mut public_key_bytes = [0u8; 32];
        public_key_bytes.copy_from_slice(&bytes[pos..pos + 32]);
        pos += 32;

        let mut salt = [0u8; 16];
        salt.copy_from_slice(&bytes[pos..pos + 16]);
        pos += 16;

        let mut nonce = [0u8; 12];
        nonce.copy_from_slice(&bytes[pos..pos + 12]);
        pos += 12;

        let mut pw_verifier = [0u8; 32];
        pw_verifier.copy_from_slice(&bytes[pos..pos + 32]);
        pos += 32;

        let mut ciphertext_and_tag = [0u8; 48];
        ciphertext_and_tag.copy_from_slice(&bytes[pos..pos + 48]);
        pos += 48;

        let comment_len = bytes[pos] as usize;
        pos += 1;
        if pos + comment_len > bytes.len() {
            return Err("Truncated HB03 comment".to_string());
        }
        let comment = std::str::from_utf8(&bytes[pos..pos + comment_len])
            .unwrap_or("dabao@humbled-chip")
            .to_string();
        pos += comment_len;

        if pos >= bytes.len() {
            return Err("Truncated HB03 legend".to_string());
        }
        let legend_count = bytes[pos] as usize;
        pos += 1;
        let mut legend = HashMap::new();
        for _ in 0..legend_count {
            if pos >= bytes.len() {
                return Err("Truncated HB03 legend entry".to_string());
            }
            let cl = bytes[pos] as usize;
            pos += 1;
            if pos + cl + 1 > bytes.len() {
                return Err("Truncated HB03 legend color".to_string());
            }
            let color = std::str::from_utf8(&bytes[pos..pos + cl])
                .unwrap_or("CRIMSON")
                .to_string();
            pos += cl;
            let dir = (bytes[pos] as char).to_string();
            pos += 1;
            legend.insert(color, dir);
        }

        if pos + 2 > bytes.len() {
            return Err("Truncated HB03 pw length".to_string());
        }
        let pw_ct_len = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]) as usize;
        pos += 2;
        if pos + pw_ct_len > bytes.len() {
            return Err("Truncated HB03 pw ciphertext".to_string());
        }
        let pw_ct = &bytes[pos..pos + pw_ct_len];

        let sealed = SealedSeedVault {
            salt,
            nonce,
            pw_verifier,
            ciphertext_and_tag,
        };

        let signer = SignerService::empty();
        let volatile_locked = if tampered {
            if let Ok(mut lock) = signer.inner.lock() {
                lock.enclave
                    .tamper
                    .trigger_tamper("Restored tampered latch from RRAM");
                lock.keys.clear();
            }
            true
        } else {
            let kek_pass = hex::encode(kek);
            let seed = unseal_seed(&sealed, &kek_pass)?;
            let pw_key = derive_hb03_pw_key(kek, &salt);
            let cipher = Aes256Gcm::new_from_slice(&pw_key).map_err(|e| format!("aes: {e}"))?;
            let pw_bytes = cipher
                .decrypt(Nonce::from_slice(&nonce), pw_ct)
                .map_err(|_| "HB03 pw decrypt failed".to_string())?;
            let pw_str =
                std::str::from_utf8(&pw_bytes).map_err(|_| "HB03 invalid utf8 pw".to_string())?;
            signer
                .load_from_seed(*seed, &comment)
                .map_err(|e| e.to_string())?;
            if let Ok(mut lock) = signer.inner.lock() {
                lock.password = pw_str.chars().collect();
            }
            false
        };

        if let Ok(mut lock) = signer.inner.lock() {
            if !hw_entropy_words.is_empty() {
                lock.enclave.trng.mix_hardware_entropy(hw_entropy_words);
            }
            lock.onboarded = onboarded;
            if !legend.is_empty() {
                lock.direction_legend = legend;
            }
            lock.ssh_profile.min_rounds = ssh_min_rounds;
            lock.admin_profile.min_rounds = admin_min_rounds;
            lock.custom_rounds = custom_rounds;
            lock.round_timeout_secs = round_timeout_secs;
            lock.decoy_rounds_enabled = decoy_rounds_enabled;
            lock.throttle_ssh.set_recent_failures(ssh_recent_failures);
            lock.throttle_admin
                .set_recent_failures(admin_recent_failures);
            lock.enclave.owc.reset(owc);
        }

        Ok(Self {
            signer,
            staged_rx: Vec::new(),
            staged_tx: String::new(),
            dirty: false,
            chip_unique_salt: salt,
            sealed_vault: if tampered { None } else { Some(sealed) },
            volatile_locked,
            public_key_bytes,
            key_comment: comment,
        })
    }

    fn from_compact_state_hb01(bytes: &[u8], hw_entropy_words: &[u32]) -> Result<Self, String> {
        if bytes.len() < 4 + 19 + 32 + 3 || &bytes[0..4] != b"HB01" {
            return Err("Invalid compact state header".to_string());
        }
        let mut pos = 4;
        let onboarded = bytes[pos] != 0;
        let tampered = bytes[pos + 1] != 0;
        let decoy_rounds_enabled = bytes[pos + 2] != 0;
        let ssh_min_rounds = (bytes[pos + 3] as u32).clamp(2, 30);
        let admin_min_rounds = (bytes[pos + 4] as u32).clamp(6, 30);
        let custom_rounds = if bytes[pos + 5] == 0 {
            None
        } else {
            Some((bytes[pos + 5] as u32).clamp(1, 30))
        };
        let round_timeout_secs = (bytes[pos + 6] as u64).clamp(10, 60);
        pos += 7;

        let ssh_recent_failures = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]) as u32;
        let admin_recent_failures = u16::from_le_bytes([bytes[pos + 2], bytes[pos + 3]]) as u32;
        pos += 4;

        let owc = u64::from_le_bytes(bytes[pos..pos + 8].try_into().map_err(|_| "bad owc")?);
        pos += 8;

        let mut seed = [0u8; 32];
        seed.copy_from_slice(&bytes[pos..pos + 32]);
        pos += 32;

        let comment_len = bytes[pos] as usize;
        pos += 1;
        if pos + comment_len > bytes.len() {
            return Err("Truncated comment".to_string());
        }
        let comment = std::str::from_utf8(&bytes[pos..pos + comment_len])
            .unwrap_or("dabao@humbled-chip")
            .to_string();
        pos += comment_len;

        if pos >= bytes.len() {
            return Err("Truncated password".to_string());
        }
        let pw_len = bytes[pos] as usize;
        pos += 1;
        if pos + pw_len > bytes.len() {
            return Err("Truncated password body".to_string());
        }
        let password = std::str::from_utf8(&bytes[pos..pos + pw_len])
            .unwrap_or("ha")
            .to_string();
        pos += pw_len;

        if pos >= bytes.len() {
            return Err("Truncated legend".to_string());
        }
        let legend_count = bytes[pos] as usize;
        pos += 1;
        let mut legend = HashMap::new();
        for _ in 0..legend_count {
            if pos >= bytes.len() {
                return Err("Truncated legend entry".to_string());
            }
            let cl = bytes[pos] as usize;
            pos += 1;
            if pos + cl + 1 > bytes.len() {
                return Err("Truncated legend color".to_string());
            }
            let color = std::str::from_utf8(&bytes[pos..pos + cl])
                .unwrap_or("CRIMSON")
                .to_string();
            pos += cl;
            let dir = (bytes[pos] as char).to_string();
            pos += 1;
            legend.insert(color, dir);
        }

        let signer = SignerService::with_seed(seed, &comment);
        {
            let mut lock = signer.inner.lock().map_err(|e| e.to_string())?;
            if !hw_entropy_words.is_empty() {
                lock.enclave.trng.mix_hardware_entropy(hw_entropy_words);
            }
            lock.onboarded = onboarded;
            lock.password = password.chars().collect();
            if !legend.is_empty() {
                lock.direction_legend = legend;
            }
            lock.ssh_profile.min_rounds = ssh_min_rounds;
            lock.admin_profile.min_rounds = admin_min_rounds;
            lock.custom_rounds = custom_rounds;
            lock.round_timeout_secs = round_timeout_secs;
            lock.decoy_rounds_enabled = decoy_rounds_enabled;
            lock.throttle_ssh.set_recent_failures(ssh_recent_failures);
            lock.throttle_admin
                .set_recent_failures(admin_recent_failures);
            lock.enclave.owc.reset(owc);
            if tampered {
                lock.enclave
                    .tamper
                    .trigger_tamper("Restored tampered latch from RRAM");
                lock.keys.clear();
            }
        }
        let mut chip_unique_salt = [0u8; 16];
        draw_trng_bytes(&signer, &mut chip_unique_salt);
        let (public_key_bytes, key_comment) = extract_active_pub_and_comment(&signer);
        Ok(Self {
            signer,
            staged_rx: Vec::new(),
            staged_tx: String::new(),
            dirty: false,
            chip_unique_salt,
            sealed_vault: None,
            volatile_locked: false,
            public_key_bytes,
            key_comment,
        })
    }
    pub fn export_persistent_state(&self) -> Vec<u8> {
        let mut lock = self.signer.inner.lock().expect("signer mutex poisoned");
        let ssh_recent_failures = lock.throttle_ssh.recent_failures();
        let admin_recent_failures = lock.throttle_admin.recent_failures();
        let keys = lock
            .keys
            .iter()
            .map(|k| PersistentKeyRecord {
                seed: k.signing_key.to_bytes(),
                comment: k.comment.clone(),
                is_hardcoded: k.is_hardcoded,
                created_at: k.created_at,
            })
            .collect();
        let state = PersistentEnclaveState {
            version: 1,
            onboarded: lock.onboarded,
            password: lock.password.iter().collect(),
            direction_legend: lock.direction_legend.clone(),
            palette_colors: lock.palette_colors.clone(),
            ssh_min_rounds: lock.ssh_profile.min_rounds,
            admin_min_rounds: lock.admin_profile.min_rounds,
            custom_rounds: lock.custom_rounds,
            round_timeout_secs: lock.round_timeout_secs,
            decoy_rounds_enabled: lock.decoy_rounds_enabled,
            ssh_recent_failures,
            admin_recent_failures,
            owc: lock.enclave.owc.get(),
            tampered: lock.enclave.tamper.is_tampered(),
            keys,
            active_key_index: lock.active_key_index,
        };
        serde_json::to_vec(&state).unwrap_or_default()
    }

    /// Restores a previously persisted `1P*` enclave state from RRAM bytes.
    pub fn from_persistent_state(bytes: &[u8], hw_entropy_words: &[u32]) -> Result<Self, String> {
        let state: PersistentEnclaveState =
            serde_json::from_slice(bytes).map_err(|e| format!("Invalid persisted state: {e}"))?;
        if state.version != 1 {
            return Err(format!(
                "Unsupported persisted state version: {}",
                state.version
            ));
        }
        let seed = state.keys.first().map(|k| k.seed);
        let comment = state
            .keys
            .first()
            .map(|k| k.comment.as_str())
            .unwrap_or("dabao@humbled-chip");
        let signer = match seed {
            Some(s) => SignerService::with_seed(s, comment),
            None => SignerService::with_ephemeral_identity(comment),
        };
        {
            let mut lock = signer.inner.lock().map_err(|e| e.to_string())?;
            if !hw_entropy_words.is_empty() {
                lock.enclave.trng.mix_hardware_entropy(hw_entropy_words);
            }
            lock.onboarded = state.onboarded;
            lock.password = state.password.chars().collect();
            lock.direction_legend = state.direction_legend;
            lock.palette_colors = state.palette_colors;
            lock.ssh_profile.min_rounds = state.ssh_min_rounds.clamp(2, 30);
            lock.admin_profile.min_rounds = state.admin_min_rounds.clamp(6, 30);
            lock.custom_rounds = state.custom_rounds;
            lock.round_timeout_secs = state.round_timeout_secs.clamp(10, 60);
            lock.decoy_rounds_enabled = state.decoy_rounds_enabled;
            lock.throttle_ssh
                .set_recent_failures(state.ssh_recent_failures);
            lock.throttle_admin
                .set_recent_failures(state.admin_recent_failures);
            lock.enclave.owc.reset(state.owc);
            if state.tampered {
                lock.enclave
                    .tamper
                    .trigger_tamper("Restored tampered latch from RRAM");
                lock.keys.clear();
            } else if !state.keys.is_empty() {
                lock.keys.clear();
                for rec in state.keys {
                    let sk = SigningKey::from_bytes(&rec.seed);
                    let mut mk =
                        SignerService::create_managed_key(sk, &rec.comment, rec.is_hardcoded);
                    mk.created_at = rec.created_at;
                    lock.keys.push(mk);
                }
                lock.active_key_index = state
                    .active_key_index
                    .min(lock.keys.len().saturating_sub(1));
            }
        }
        let mut chip_unique_salt = [0u8; 16];
        draw_trng_bytes(&signer, &mut chip_unique_salt);
        let (public_key_bytes, key_comment) = extract_active_pub_and_comment(&signer);
        Ok(Self {
            signer,
            staged_rx: Vec::new(),
            staged_tx: String::new(),
            dirty: false,
            chip_unique_salt,
            sealed_vault: None,
            volatile_locked: false,
            public_key_bytes,
            key_comment,
        })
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
                self.dirty = true;
                "HUMBLED_TAMPER:zeroized".to_string()
            }
            "reset" => match self.signer.reset_enclave() {
                Ok(_) => {
                    self.staged_rx.clear();
                    self.staged_tx.clear();
                    self.dirty = true;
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

    /// Dispatches a complete binary `HMBL` request frame and returns the encoded `HMBL` response bytes.
    pub fn dispatch_raw_hmbl(&mut self, frame: &[u8]) -> Result<Vec<u8>, String> {
        let mut cursor = Cursor::new(frame);
        let req = Request::read_from(&mut cursor).map_err(|e| format!("invalid_hmbl:{e}"))?;
        let op = req.op;

        if op == Opcode::UnlockVault {
            #[derive(serde::Deserialize)]
            struct UnlockReq {
                password: String,
            }
            let resp = match serde_json::from_slice::<UnlockReq>(&req.payload) {
                Ok(p) => match self.unlock_vault(&p.password) {
                    Ok(()) => Response::ok(req.req_id, br#"{"unlocked":true}"#.to_vec())
                        .unwrap_or_else(|e| Response::error(req.req_id, &e.to_string())),
                    Err(e) => Response::error(req.req_id, &e),
                },
                Err(e) => Response::error(req.req_id, &format!("Invalid unlock json: {e}")),
            };
            let mut out = Vec::new();
            resp.write_to(&mut out)
                .map_err(|e| format!("encode_hmbl:{e}"))?;
            return Ok(out);
        }

        // If booted from HB02 in sealed/locked state:
        // - GetPublicKey returns the non-secret public key without decrypting SigningKey into SRAM.
        // - Un-onboarded dev mode auto-unlocks with default "ha" on BeginSigningRequest.
        // - Onboarded mode fails closed on BeginSigningRequest/Sign until unlock_vault(passphrase) succeeds.
        if self.volatile_locked {
            match op {
                Opcode::GetPublicKey => {
                    if let Ok((pub_info, _)) = SignerService::build_external_pubkey_entry(
                        self.public_key_bytes,
                        &self.key_comment,
                    ) {
                        let payload = serde_json::to_vec(&pub_info).unwrap_or_default();
                        let resp = Response::ok(req.req_id, payload)
                            .unwrap_or_else(|e| Response::error(req.req_id, &e.to_string()));
                        let mut out = Vec::new();
                        resp.write_to(&mut out)
                            .map_err(|e| format!("encode_hmbl:{e}"))?;
                        return Ok(out);
                    }
                }
                Opcode::BeginSigningRequest => {
                    let is_onboarded = self
                        .signer
                        .inner
                        .lock()
                        .map(|l| l.onboarded)
                        .unwrap_or(true);
                    if !is_onboarded {
                        let _ = self.unlock_vault("ha");
                    } else {
                        let resp = Response::error(req.req_id, "VAULT_LOCKED_PASS_REQUIRED");
                        let mut out = Vec::new();
                        resp.write_to(&mut out)
                            .map_err(|e| format!("encode_hmbl:{e}"))?;
                        return Ok(out);
                    }
                }
                Opcode::Sign => {
                    let resp = Response::error(req.req_id, "VAULT_LOCKED_PASS_REQUIRED");
                    let mut out = Vec::new();
                    resp.write_to(&mut out)
                        .map_err(|e| format!("encode_hmbl:{e}"))?;
                    return Ok(out);
                }
                _ => {}
            }
        }

        let resp = self.signer.dispatch(&req);
        if op == Opcode::TriggerTamper {
            self.lock_vault();
            self.sealed_vault = None;
            self.chip_unique_salt.zeroize();
        } else if matches!(
            op,
            Opcode::CompleteOnboarding | Opcode::GenerateKey | Opcode::ResetEnclave
        ) {
            let (pub_bytes, comment) = extract_active_pub_and_comment(&self.signer);
            if pub_bytes != [0u8; 32] {
                self.public_key_bytes = pub_bytes;
                self.key_comment = comment;
            }
        }
        if matches!(
            op,
            Opcode::CompleteOnboarding
                | Opcode::SubmitResponse
                | Opcode::UpdateAuthPolicy
                | Opcode::GenerateKey
                | Opcode::SetActiveKey
                | Opcode::DeleteKey
                | Opcode::ResetEnclave
                | Opcode::TriggerTamper
                | Opcode::Sign
        ) {
            self.dirty = true;
        }
        let mut out = Vec::new();
        resp.write_to(&mut out)
            .map_err(|e| format!("encode_hmbl:{e}"))?;
        Ok(out)
    }

    fn handle_hmbl_exec(&mut self) -> String {
        let frame = std::mem::take(&mut self.staged_rx);
        let out = match self.dispatch_raw_hmbl(&frame) {
            Ok(bytes) => bytes,
            Err(e) => return format!("HUMBLED_ERR:{e}"),
        };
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

    #[test]
    fn test_hb02_at_rest_rram_encryption_and_volatile_sram_zeroization() {
        let secret_seed = [0x99u8; 32];
        let enclave =
            DabaoConsoleEnclave::with_seed_or_ephemeral(Some(secret_seed), &[0x1234_5678]);
        enclave
            .signer()
            .set_1p_star_credentials("kdfvault", Some(2), None, true);
        {
            let mut lock = enclave.signer().inner.lock().unwrap();
            lock.onboarded = true;
        }

        let snapshot = enclave.export_compact_state();
        assert_eq!(&snapshot[0..4], b"HB02");
        // Plaintext Ed25519 seed and user passphrase MUST NOT appear anywhere in RRAM snapshot
        assert!(!snapshot.windows(32).any(|w| w == secret_seed));
        assert!(!snapshot.windows(8).any(|w| w == b"kdfvault"));

        // Restoring from HB02 starts with SigningKey locked / absent from volatile SRAM
        let mut restored =
            DabaoConsoleEnclave::from_compact_state(&snapshot, &[0xCAFE_BABE]).unwrap();
        assert!(restored.is_vault_locked());
        assert!(restored.signer().inner.lock().unwrap().keys.is_empty());

        // GetPublicKey still works while locked
        let mut pub_req = Vec::new();
        Request::new(Opcode::GetPublicKey, 1, vec![])
            .unwrap()
            .write_to(&mut pub_req)
            .unwrap();
        let pub_resp_bytes = restored.dispatch_raw_hmbl(&pub_req).unwrap();
        let pub_resp =
            humbled_protocol::Response::read_from(&mut Cursor::new(&pub_resp_bytes)).unwrap();
        assert_eq!(pub_resp.status, StatusCode::Ok);

        // Sign fails closed while locked
        let mut sign_req = Vec::new();
        Request::new(Opcode::Sign, 2, vec![])
            .unwrap()
            .write_to(&mut sign_req)
            .unwrap();
        let locked_sign_bytes = restored.dispatch_raw_hmbl(&sign_req).unwrap();
        let locked_sign =
            humbled_protocol::Response::read_from(&mut Cursor::new(&locked_sign_bytes)).unwrap();
        assert_eq!(locked_sign.status, StatusCode::Error);

        // Wrong passphrase fails closed
        assert!(restored.unlock_vault("wrong-pass").is_err());
        assert!(restored.is_vault_locked());

        // Correct passphrase decrypts SigningKey into volatile SRAM
        restored.unlock_vault("kdfvault").unwrap();
        assert!(!restored.is_vault_locked());
        assert_eq!(
            restored.signer().inner.lock().unwrap().keys[0]
                .signing_key
                .to_bytes(),
            secret_seed
        );

        // TriggerTamper wipes volatile SRAM and zeroizes vault
        let mut tamper_req = Vec::new();
        Request::new(Opcode::TriggerTamper, 3, vec![])
            .unwrap()
            .write_to(&mut tamper_req)
            .unwrap();
        let _ = restored.dispatch_raw_hmbl(&tamper_req).unwrap();
        assert!(restored.is_vault_locked());
        assert!(restored.signer().inner.lock().unwrap().keys.is_empty());
    }

    #[test]
    fn test_hb03_auto_unseal_without_passphrase_disclosure() {
        let kek = [0x42u8; 32];
        let enclave = DabaoConsoleEnclave::with_seed_or_ephemeral(None, &[0x1357_2468]);
        {
            let mut lock = enclave.signer().inner.lock().unwrap();
            lock.onboarded = true;
            lock.password = "secret-1p-pw".chars().collect();
        }
        let secret_seed = enclave.signer().inner.lock().unwrap().keys[0]
            .signing_key
            .to_bytes();

        let snapshot = enclave.export_compact_state_with_kek(&kek);
        assert_eq!(&snapshot[0..4], b"HB03");

        let mut restored =
            DabaoConsoleEnclave::from_compact_state_with_kek(&snapshot, &[0x9988_7766], &kek)
                .expect("HB03 restore");
        assert!(!restored.is_vault_locked());
        assert_eq!(
            restored.signer().inner.lock().unwrap().keys[0]
                .signing_key
                .to_bytes(),
            secret_seed
        );
        let restored_pw: String = restored
            .signer()
            .inner
            .lock()
            .unwrap()
            .password
            .iter()
            .collect();
        assert_eq!(restored_pw, "secret-1p-pw");

        // BeginSigningRequest must succeed immediately without ever calling unlock_vault()
        let begin_payload = serde_json::to_vec(&humbled_protocol::BeginSigningRequestPayload {
            payload_digest: "deadbeef".to_string(),
            payload_len: 32,
            timeout_secs: 30,
            key_fingerprint: None,
            key_type: "ssh".to_string(),
            correlation_id: None,
        })
        .unwrap();
        let mut req_bytes = Vec::new();
        Request::new(Opcode::BeginSigningRequest, 1, begin_payload)
            .unwrap()
            .write_to(&mut req_bytes)
            .unwrap();
        let resp_bytes = restored.dispatch_raw_hmbl(&req_bytes).unwrap();
        let resp = humbled_protocol::Response::read_from(&mut Cursor::new(&resp_bytes)).unwrap();
        assert_eq!(resp.status, StatusCode::Ok);
    }
}
