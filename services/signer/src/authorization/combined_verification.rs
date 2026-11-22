//! Combined Verification Engine (FR-07, FR-10, FR-11)
//!
//! Enforces dual-factor verification:
//! Valid session ∧ Visual verification passes ∧ TOTP verification passes ∧ Attempt permitted
//!
//! - Constant-time comparison to reduce timing leaks (FR-11)
//! - Generic failure response: does not disclose which factor failed (FR-10)
//! - Atomic acceptance: time step is consumed only when both factors pass

use super::replay_state::ReplayState;
use humbled_protocol::totp::{verify_totp, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS};
use humbled_protocol::verify_1p_response;
use subtle::ConstantTimeEq;

#[derive(Debug, PartialEq, Eq)]
pub enum CombinedVerificationOutcome {
    Success { step: Option<u64> },
    FailedGeneric,
}

/// Evaluates visual response and TOTP code together.
/// Reduces timing disclosure by avoiding early exits and evaluating both factors.
pub fn verify_combined_factors(
    expected_visual: &str,
    submitted_visual: &str,
    totp_seed: Option<&[u8]>,
    submitted_totp: Option<&str>,
    timestamp_secs: u64,
    replay_state: &ReplayState,
) -> CombinedVerificationOutcome {
    // 1. Evaluate Visual factor
    let visual_matches = verify_1p_response(expected_visual, submitted_visual);

    // 2. Evaluate TOTP factor (if seed configured)
    let (totp_matches, step_to_consume) = if let Some(seed) = totp_seed {
        if let Some(code) = submitted_totp {
            if let Some(step) = verify_totp(
                seed,
                code,
                timestamp_secs,
                DEFAULT_TOTP_DIGITS,
                DEFAULT_TOTP_STEP_SECS,
            ) {
                if replay_state.is_consumed(step) {
                    // Replayed step! Reject
                    (false, None)
                } else {
                    (true, Some(step))
                }
            } else {
                (false, None)
            }
        } else {
            // TOTP was required but omitted
            (false, None)
        }
    } else {
        // Visual-only legacy mode
        (true, None)
    };

    // Constant-time boolean check to prevent compiler branch prediction leaks
    let v_u8 = visual_matches as u8;
    let t_u8 = totp_matches as u8;
    let combined = (v_u8 & t_u8).ct_eq(&1u8);

    if bool::from(combined) {
        CombinedVerificationOutcome::Success {
            step: step_to_consume,
        }
    } else {
        CombinedVerificationOutcome::FailedGeneric
    }
}
