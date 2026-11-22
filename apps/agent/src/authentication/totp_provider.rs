//! Automatic TOTP code generator for the local Humbled coordinator (FR-04, FR-09)
//!
//! Generates 6-digit RFC 6238 TOTP codes immediately before final challenge submission.
//! Handles same-window scheduling (FR-09) so sequential authentications within the same
//! 30-second time step wait cleanly for the next step rather than submitting a known-consumed code.

use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use thiserror::Error;

use humbled_protocol::totp::{
    generate_totp, TotpError, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS,
};

#[derive(Error, Debug)]
pub enum ProviderError {
    #[error("TOTP generation error: {0}")]
    Generation(#[from] TotpError),
    #[error("Same-window conflict: step {0} already consumed, waiting disabled")]
    SameWindowConflict(u64),
}

#[derive(Debug, Clone)]
pub struct TotpProvider {
    seed: Vec<u8>,
    last_consumed_step: Option<u64>,
    pub auto_wait_same_window: bool,
}

impl TotpProvider {
    pub fn new(seed: Vec<u8>) -> Self {
        Self {
            seed,
            last_consumed_step: None,
            auto_wait_same_window: true,
        }
    }

    /// Returns the current step index based on standard Unix epoch and 30s step.
    pub fn current_step(&self) -> u64 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        now / DEFAULT_TOTP_STEP_SECS
    }

    /// Generates a fresh 6-digit TOTP code for the current moment.
    /// If the current step was already consumed for this enrollment, handles same-window
    /// pacing by either waiting for the step boundary or returning an error (FR-09).
    pub fn generate_current_code(&mut self) -> Result<String, ProviderError> {
        let mut now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let step = now / DEFAULT_TOTP_STEP_SECS;

        if let Some(last_step) = self.last_consumed_step {
            if last_step == step {
                if self.auto_wait_same_window {
                    let rem = DEFAULT_TOTP_STEP_SECS - (now % DEFAULT_TOTP_STEP_SECS) + 1;
                    println!(
                        "[HUMBLED TOTP] Step {} already consumed. Waiting {}s for next TOTP step window (FR-09)...",
                        step, rem
                    );
                    thread::sleep(Duration::from_secs(rem));
                    now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                } else {
                    return Err(ProviderError::SameWindowConflict(step));
                }
            }
        }

        let code = generate_totp(&self.seed, now, DEFAULT_TOTP_DIGITS, DEFAULT_TOTP_STEP_SECS)?;
        Ok(code)
    }

    /// Marks a specific step index as consumed upon successful authorization.
    pub fn record_consumed_step(&mut self, step: u64) {
        self.last_consumed_step = Some(step);
    }
}
