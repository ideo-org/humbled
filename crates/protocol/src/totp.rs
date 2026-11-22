//! RFC 6238 TOTP (Time-based One-Time Password) Implementation
//!
//! Provides HMAC-SHA-1 time-based one-time passwords adhering to RFC 6238 / RFC 4226.
//! Configured for Humbled v0.5 profile:
//! - Algorithm: HMAC-SHA-1
//! - Digits: 6 (preserves leading zeroes)
//! - Time step: 30 seconds
//! - Epoch: Unix epoch (1970-01-01T00:00:00Z)
//! - Acceptance window: Current step (0) and immediately previous step (-1)

use hmac::{Hmac, Mac};
use rand::RngCore;
use sha1::Sha1;
use subtle::ConstantTimeEq;
use thiserror::Error;

pub const DEFAULT_TOTP_STEP_SECS: u64 = 30;
pub const DEFAULT_TOTP_DIGITS: u32 = 6;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum TotpError {
    #[error("Invalid Base32 secret encoding: {0}")]
    InvalidBase32(String),
    #[error("Secret key is empty")]
    EmptySecret,
    #[error("HMAC initialization failed")]
    HmacError,
}

type HmacSha1 = Hmac<Sha1>;

/// Decodes a base32-encoded string (with or without padding, case-insensitive, ignores spaces/hyphens).
pub fn decode_base32_seed(encoded: &str) -> Result<Vec<u8>, TotpError> {
    let cleaned: String = encoded
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    let upper = cleaned.to_ascii_uppercase();

    if upper.is_empty() {
        return Err(TotpError::EmptySecret);
    }

    // Try without padding first, then with standard RFC4648 padding
    data_encoding::BASE32_NOPAD
        .decode(upper.trim_end_matches('=').as_bytes())
        .or_else(|_| data_encoding::BASE32.decode(upper.as_bytes()))
        .map_err(|e| TotpError::InvalidBase32(e.to_string()))
}

/// Generates a fresh cryptographically random 20-byte (160-bit) seed and returns (raw_bytes, base32_string).
pub fn generate_random_seed() -> (Vec<u8>, String) {
    let mut bytes = vec![0u8; 20];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let base32_str = data_encoding::BASE32_NOPAD.encode(&bytes);
    (bytes, base32_str)
}

/// Generates an RFC 6238 TOTP code for a given timestamp.
pub fn generate_totp(
    secret: &[u8],
    timestamp_secs: u64,
    digits: u32,
    step_secs: u64,
) -> Result<String, TotpError> {
    if secret.is_empty() {
        return Err(TotpError::EmptySecret);
    }
    let step = step_secs.max(1);
    let counter = timestamp_secs / step;
    generate_hotp(secret, counter, digits)
}

/// Computes HOTP for a specific 64-bit integer counter value (RFC 4226).
pub fn generate_hotp(secret: &[u8], counter: u64, digits: u32) -> Result<String, TotpError> {
    let counter_bytes = counter.to_be_bytes();
    let mut mac = HmacSha1::new_from_slice(secret).map_err(|_| TotpError::HmacError)?;
    mac.update(&counter_bytes);
    let result = mac.finalize().into_bytes();

    // Dynamic truncation (RFC 4226 section 5.4)
    let offset = (result[19] & 0x0f) as usize;
    let binary = ((result[offset] as u32 & 0x7f) << 24)
        | ((result[offset + 1] as u32 & 0xff) << 16)
        | ((result[offset + 2] as u32 & 0xff) << 8)
        | (result[offset + 3] as u32 & 0xff);

    let modulus = 10u32.pow(digits);
    let code = binary % modulus;
    Ok(format!("{:0width$}", code, width = digits as usize))
}

/// Verifies a candidate code against acceptance window $[T - 1, T]$ (current step and immediately previous step).
/// Uses constant-time string comparison to avoid early-exit timing leaks.
/// Returns `Some(accepted_step)` if valid, allowing caller to record step for replay prevention.
pub fn verify_totp(
    secret: &[u8],
    candidate_code: &str,
    timestamp_secs: u64,
    digits: u32,
    step_secs: u64,
) -> Option<u64> {
    if secret.is_empty() {
        return None;
    }
    let candidate = candidate_code.trim();
    if candidate.len() != digits as usize {
        return None;
    }

    let step = step_secs.max(1);
    let current_step = timestamp_secs / step;

    // Window: current step (0) and previous step (-1).
    let steps_to_check: [Option<u64>; 2] = [
        Some(current_step),
        if current_step > 0 {
            Some(current_step - 1)
        } else {
            None
        },
    ];

    let mut matched_step: Option<u64> = None;

    for opt_step in steps_to_check.into_iter().flatten() {
        if let Ok(expected) = generate_hotp(secret, opt_step, digits) {
            let matches = expected.as_bytes().ct_eq(candidate.as_bytes());
            if bool::from(matches) && matched_step.is_none() {
                matched_step = Some(opt_step);
            }
        }
    }

    matched_step
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rfc6238_appendix_b_test_vectors() {
        // RFC 6238 Appendix B uses the ASCII string "12345678901234567890" as the HMAC-SHA-1 key
        let key = b"12345678901234567890";

        // Table 1 gives 8-digit TOTPs; for 6 digits, it is modulo 10^6:
        // 59: 94287082 -> 287082
        // 1111111109: 07081804 -> 081804
        // 1111111111: 14050471 -> 050471
        // 1234567890: 89005924 -> 005924 (verifies leading zero!)
        // 2000000000: 69279037 -> 279037
        let cases_6digits = [
            (59u64, "287082"),
            (1111111109u64, "081804"),
            (1111111111u64, "050471"),
            (1234567890u64, "005924"),
            (2000000000u64, "279037"),
        ];

        for (time, expected) in cases_6digits {
            let code = generate_totp(key, time, 6, 30).expect("generate TOTP 6 digits");
            assert_eq!(code, expected, "Mismatch at timestamp {}", time);
        }

        // Also test 8 digits matches full RFC 6238 Table 1 directly
        let cases_8digits = [
            (59u64, "94287082"),
            (1111111109u64, "07081804"),
            (1111111111u64, "14050471"),
            (1234567890u64, "89005924"),
            (2000000000u64, "69279037"),
        ];

        for (time, expected) in cases_8digits {
            let code = generate_totp(key, time, 8, 30).expect("generate TOTP 8 digits");
            assert_eq!(code, expected, "8-digit mismatch at timestamp {}", time);
        }
    }

    #[test]
    fn test_verify_totp_current_and_previous_window() {
        let key = b"12345678901234567890";
        let now = 1000u64; // step = 1000 / 30 = 33
        let current_step = now / 30;

        let current_code = generate_totp(key, now, 6, 30).unwrap();
        let prev_code = generate_totp(key, now - 30, 6, 30).unwrap();
        let future_code = generate_totp(key, now + 30, 6, 30).unwrap();
        let old_code = generate_totp(key, now - 60, 6, 30).unwrap();

        // Current step matches and returns current_step
        assert_eq!(
            verify_totp(key, &current_code, now, 6, 30),
            Some(current_step)
        );

        // Immediately previous step matches and returns current_step - 1
        assert_eq!(
            verify_totp(key, &prev_code, now, 6, 30),
            Some(current_step - 1)
        );

        // Future step rejected (acceptance window is current and previous only)
        assert_eq!(verify_totp(key, &future_code, now, 6, 30), None);

        // Older step (> 1 step ago) rejected
        assert_eq!(verify_totp(key, &old_code, now, 6, 30), None);

        // Wrong code rejected
        assert_eq!(verify_totp(key, "000000", now, 6, 30), None);
    }

    #[test]
    fn test_base32_seed_decoding_and_generation() {
        let (raw, b32) = generate_random_seed();
        assert_eq!(raw.len(), 20);
        let decoded = decode_base32_seed(&b32).expect("decode base32");
        assert_eq!(raw, decoded);

        // Test with whitespace and hyphens
        let formatted = format!("{}-{} {}", &b32[0..4], &b32[4..8], &b32[8..]);
        let decoded_formatted = decode_base32_seed(&formatted).expect("decode formatted base32");
        assert_eq!(raw, decoded_formatted);
    }
}
