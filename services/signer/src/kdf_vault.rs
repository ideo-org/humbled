//! On-Chip User-Secret Key Derivation (KDF) & AES-256-GCM RRAM Vault (`HMB-2026-011`, `HMB-2026-012`)
//!
//! - Never stores static encryption keys or salts in the binary.
//! - Derives `Key_wrap = HKDF-SHA256(PBKDF2-HMAC-SHA256(UserPassphrase, ChipUniqueSalt))`.
//! - Seals the persistent Ed25519 seed in RRAM with AES-256-GCM (`HB02-SEED-V1` AAD).
//! - Unseals the `SigningKey` strictly into `Zeroizing<[u8; 32]>` volatile SRAM on unlock.

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use pbkdf2::pbkdf2_hmac;
use sha2::Sha256;
use subtle::ConstantTimeEq;
use zeroize::{Zeroize, Zeroizing};

type HmacSha256 = Hmac<Sha256>;

/// PBKDF2 iteration count tuned for RV32IMAC on-chip derivation (~50ms on Baochip-1x).
pub const VAULT_KDF_ITERATIONS: u32 = 10_000;
const VAULT_HKDF_INFO: &[u8] = b"HUMBLED-RRAM-WRAP-V1";
const VAULT_PW_CHECK_INFO: &[u8] = b"HUMBLED-PW-CHECK-V1";
const VAULT_SEED_AAD: &[u8] = b"HB02-SEED-V1";

/// AES-256-GCM sealed Ed25519 seed + chip-unique salt + constant-time passphrase verifier.
#[derive(Clone, Debug)]
pub struct SealedSeedVault {
    pub salt: [u8; 16],
    pub nonce: [u8; 12],
    pub pw_verifier: [u8; 32],
    pub ciphertext_and_tag: [u8; 48], // 32-byte seed + 16-byte GCM tag
}

impl Drop for SealedSeedVault {
    fn drop(&mut self) {
        self.salt.zeroize();
        self.nonce.zeroize();
        self.pw_verifier.zeroize();
        self.ciphertext_and_tag.zeroize();
    }
}

/// Derives `Key_wrap = HKDF(PBKDF2(passphrase, salt))` into zeroizing volatile SRAM.
pub fn derive_wrap_key(passphrase: &str, salt: &[u8; 16]) -> Result<Zeroizing<[u8; 32]>, String> {
    let mut stretched = Zeroizing::new([0u8; 32]);
    pbkdf2_hmac::<Sha256>(
        passphrase.as_bytes(),
        salt,
        VAULT_KDF_ITERATIONS,
        &mut *stretched,
    );

    let hk = Hkdf::<Sha256>::new(Some(salt), &*stretched);
    let mut wrap_key = Zeroizing::new([0u8; 32]);
    hk.expand(VAULT_HKDF_INFO, &mut *wrap_key)
        .map_err(|e| format!("HKDF expand failed: {e}"))?;
    Ok(wrap_key)
}

fn compute_pw_verifier(wrap_key: &[u8; 32]) -> Result<[u8; 32], String> {
    let mut mac = <HmacSha256 as Mac>::new_from_slice(wrap_key)
        .map_err(|e| format!("HMAC init failed: {e}"))?;
    mac.update(VAULT_PW_CHECK_INFO);
    let out = mac.finalize().into_bytes();
    let mut verifier = [0u8; 32];
    verifier.copy_from_slice(&out);
    Ok(verifier)
}

/// Seals a 32-byte Ed25519 seed using AES-256-GCM with `Key_wrap` derived from `passphrase` and `salt`.
pub fn seal_seed(
    seed: &[u8; 32],
    passphrase: &str,
    salt: &[u8; 16],
    nonce: &[u8; 12],
) -> Result<SealedSeedVault, String> {
    let wrap_key = derive_wrap_key(passphrase, salt)?;
    let pw_verifier = compute_pw_verifier(&wrap_key)?;

    let cipher = Aes256Gcm::new_from_slice(&*wrap_key)
        .map_err(|e| format!("AES-256-GCM init failed: {e}"))?;
    let ct = cipher
        .encrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg: seed.as_slice(),
                aad: VAULT_SEED_AAD,
            },
        )
        .map_err(|e| format!("AES-256-GCM seal failed: {e}"))?;
    if ct.len() != 48 {
        return Err(format!("Unexpected sealed seed length: {}", ct.len()));
    }
    let mut ciphertext_and_tag = [0u8; 48];
    ciphertext_and_tag.copy_from_slice(&ct);

    Ok(SealedSeedVault {
        salt: *salt,
        nonce: *nonce,
        pw_verifier,
        ciphertext_and_tag,
    })
}

/// Unseals a 32-byte Ed25519 seed into `Zeroizing<[u8; 32]>` volatile SRAM after constant-time
/// passphrase verification and AES-256-GCM tag authentication.
pub fn unseal_seed(
    sealed: &SealedSeedVault,
    passphrase: &str,
) -> Result<Zeroizing<[u8; 32]>, String> {
    let wrap_key = derive_wrap_key(passphrase, &sealed.salt)?;
    let candidate_verifier = compute_pw_verifier(&wrap_key)?;
    if candidate_verifier.ct_eq(&sealed.pw_verifier).unwrap_u8() != 1 {
        return Err("VAULT_UNLOCK_FAILED: invalid passphrase".to_string());
    }

    let cipher = Aes256Gcm::new_from_slice(&*wrap_key)
        .map_err(|e| format!("AES-256-GCM init failed: {e}"))?;
    let pt = cipher
        .decrypt(
            Nonce::from_slice(&sealed.nonce),
            Payload {
                msg: sealed.ciphertext_and_tag.as_slice(),
                aad: VAULT_SEED_AAD,
            },
        )
        .map_err(|_| "VAULT_UNLOCK_FAILED: AES-GCM authentication failed".to_string())?;
    if pt.len() != 32 {
        return Err("VAULT_UNLOCK_FAILED: invalid unsealed seed length".to_string());
    }
    let mut seed = Zeroizing::new([0u8; 32]);
    seed.copy_from_slice(&pt);
    Ok(seed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_and_unseal_roundtrip_and_wrong_passphrase_rejected() {
        let seed = [0x42u8; 32];
        let salt = [0x11u8; 16];
        let nonce = [0x22u8; 12];

        let sealed = seal_seed(&seed, "correct-horse-battery", &salt, &nonce).unwrap();
        assert!(!sealed.ciphertext_and_tag.windows(32).any(|w| w == seed));

        let unsealed = unseal_seed(&sealed, "correct-horse-battery").unwrap();
        assert_eq!(*unsealed, seed);

        let err = unseal_seed(&sealed, "wrong-passphrase").unwrap_err();
        assert!(err.contains("VAULT_UNLOCK_FAILED"));
    }

    #[test]
    fn tampered_ciphertext_fails_gcm_auth() {
        let seed = [0x7Au8; 32];
        let salt = [0x33u8; 16];
        let nonce = [0x44u8; 12];

        let mut sealed = seal_seed(&seed, "secret", &salt, &nonce).unwrap();
        sealed.ciphertext_and_tag[0] ^= 0xFF;

        let err = unseal_seed(&sealed, "secret").unwrap_err();
        assert!(err.contains("VAULT_UNLOCK_FAILED"));
    }
}
