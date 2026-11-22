//! Backend Verification Throttling (FR-12)
//!
//! Enforces basic backend-enforced attempt pacing to prevent high-speed automated guessing:
//! - Pending authentication sessions: 1
//! - Concurrent combined verifications: 1
//! - Minimum interval between verification attempts: 2 seconds
//! - Permanent lockout: None
//! - Limit scope: Owner-wide, across clients and purposes

use std::time::{Duration, Instant};
use thiserror::Error;

pub const MIN_VERIFICATION_INTERVAL: Duration = Duration::from_millis(2000);

#[derive(Error, Debug, PartialEq, Eq)]
pub enum ThrottleError {
    #[error("Verification throttled: must wait at least 2 seconds between attempts (FR-12)")]
    RateLimited,
}

#[derive(Debug, Clone)]
pub struct BackendThrottle {
    last_attempt: Option<Instant>,
    min_interval: Duration,
}

impl Default for BackendThrottle {
    fn default() -> Self {
        Self::new(MIN_VERIFICATION_INTERVAL)
    }
}

impl BackendThrottle {
    pub fn new(min_interval: Duration) -> Self {
        Self {
            last_attempt: None,
            min_interval,
        }
    }

    /// Admission check performed strictly BEFORE factor validation.
    /// Returns `Err(ThrottleError::RateLimited)` if called within `min_interval` of previous attempt.
    pub fn check_admission(&mut self) -> Result<(), ThrottleError> {
        let now = Instant::now();
        if let Some(last) = self.last_attempt {
            let elapsed = now.duration_since(last);
            if elapsed < self.min_interval {
                return Err(ThrottleError::RateLimited);
            }
        }
        self.last_attempt = Some(now);
        Ok(())
    }

    /// Resets attempt timer (for test fixtures only)
    pub fn reset_for_test(&mut self) {
        self.last_attempt = None;
    }
}
