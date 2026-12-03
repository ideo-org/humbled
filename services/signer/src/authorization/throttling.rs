//! 1P* Exponential Verification Throttling & Adaptive Lockout
//!
//! Replaces flat throttling with exponential backoff, 1-hour failure sliding window
//! (for adaptive round escalation), and temporary/tamper lockouts:
//! - Base interval: 2s (SSH signing) / 4s (Admin/Config)
//! - Exponential backoff on consecutive failures: 2s -> 4s -> 8s -> 16s -> 32s -> 60s
//! - Lockout after threshold consecutive failures (10 fails -> 15m SSH, 5 fails -> 30m Admin)
//! - High-abuse tamper lockout at 20 consecutive failures (1 hour)

#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};
use thiserror::Error;
#[cfg(target_arch = "wasm32")]
use web_time::{Duration, Instant};

pub const MIN_VERIFICATION_INTERVAL: Duration = Duration::from_millis(2000);
pub const SLIDING_WINDOW_SECS: u64 = 3600;
pub const MAX_BACKOFF_SECS: u64 = 60;
pub const TAMPER_LOCKOUT_THRESHOLD: u32 = 20;
pub const TAMPER_LOCKOUT_SECS: u64 = 3600;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum ThrottleError {
    #[error("Verification throttled: must wait before next attempt")]
    RateLimited,
    #[error("Authentication locked out for {remaining_secs}s due to repeated failures")]
    LockedOut {
        remaining_secs: u64,
        tamper_alert: bool,
    },
}

#[derive(Debug, Clone)]
pub struct ExponentialThrottle {
    last_attempt: Option<Instant>,
    base_interval: Duration,
    consecutive_failures: u32,
    recent_failures: u32,
    window_start: Option<Instant>,
    lockout_until: Option<Instant>,
    lockout_threshold: u32,
    lockout_duration: Duration,
    last_verified_round: Option<(String, u32)>,
}

pub type BackendThrottle = ExponentialThrottle;

impl Default for ExponentialThrottle {
    fn default() -> Self {
        Self::new(MIN_VERIFICATION_INTERVAL)
    }
}

impl ExponentialThrottle {
    pub fn new(base_interval: Duration) -> Self {
        Self::with_policy(base_interval, 10, Duration::from_secs(900))
    }

    pub fn with_policy(
        base_interval: Duration,
        lockout_threshold: u32,
        lockout_duration: Duration,
    ) -> Self {
        Self {
            last_attempt: None,
            base_interval,
            consecutive_failures: 0,
            recent_failures: 0,
            window_start: None,
            lockout_until: None,
            lockout_threshold: lockout_threshold.max(1),
            lockout_duration,
            last_verified_round: None,
        }
    }

    /// Computes required delay before the next attempt based on consecutive failures.
    pub fn compute_delay(&self) -> Duration {
        if self.base_interval.is_zero() {
            return Duration::ZERO;
        }
        if self.consecutive_failures == 0 {
            return self.base_interval;
        }
        let base_secs = self.base_interval.as_secs().max(1);
        let mult = 2u64.saturating_pow(self.consecutive_failures.min(6));
        Duration::from_secs(base_secs.saturating_mul(mult).min(MAX_BACKOFF_SECS))
    }

    /// Returns number of failures in the active 1-hour sliding window (used to escalate rounds).
    pub fn recent_failures(&mut self) -> u32 {
        if let Some(start) = self.window_start {
            if Instant::now().duration_since(start) >= Duration::from_secs(SLIDING_WINDOW_SECS) {
                self.recent_failures = 0;
                self.window_start = None;
            }
        }
        self.recent_failures
    }

    /// Returns remaining lockout seconds if currently locked out, else 0.
    pub fn lockout_remaining_secs(&mut self) -> u64 {
        if let Some(until) = self.lockout_until {
            let now = Instant::now();
            if now < until {
                return until.duration_since(now).as_secs().max(1);
            }
            self.lockout_until = None;
            self.consecutive_failures = 0;
        }
        0
    }

    /// Admission check performed strictly BEFORE factor validation.
    pub fn check_admission(&mut self) -> Result<(), ThrottleError> {
        self.check_admission_for_round("", 1)
    }

    /// Admission check aware of session round progression:
    /// - Enforces lockout unconditionally
    /// - Enforces exponential delay on round 1, after any failure, or on duplicate round attempts
    /// - Allows smooth round-to-round progression (>1) during an active clean session
    pub fn check_admission_for_round(
        &mut self,
        session_id: &str,
        round: u32,
    ) -> Result<(), ThrottleError> {
        let now = Instant::now();
        if let Some(until) = self.lockout_until {
            if now < until {
                let remaining_secs = until.duration_since(now).as_secs().max(1);
                return Err(ThrottleError::LockedOut {
                    remaining_secs,
                    tamper_alert: self.consecutive_failures >= TAMPER_LOCKOUT_THRESHOLD,
                });
            }
            self.lockout_until = None;
            self.consecutive_failures = 0;
        }

        let is_clean_round_advance = self.consecutive_failures == 0
            && round > 1
            && self
                .last_verified_round
                .as_ref()
                .is_some_and(|(sid, prev_r)| sid == session_id && round == *prev_r + 1);

        if !is_clean_round_advance {
            let delay = self.compute_delay();
            if !delay.is_zero() {
                if let Some(last) = self.last_attempt {
                    if now.duration_since(last) < delay {
                        return Err(ThrottleError::RateLimited);
                    }
                }
            }
        }

        self.last_attempt = Some(now);
        Ok(())
    }

    /// Records a clean round advance inside a multi-round session so the user isn't penalized
    /// between consecutive rounds when no failures occurred.
    pub fn record_round_advance(&mut self, session_id: &str, round: u32) {
        self.last_verified_round = Some((session_id.to_string(), round));
    }

    /// Records a failed verification attempt, updating exponential backoff, sliding window,
    /// and lockout state. Returns `true` if the tamper-level lockout threshold was reached.
    pub fn record_failure(&mut self) -> bool {
        let now = Instant::now();
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        self.last_verified_round = None;

        match self.window_start {
            Some(start) if now.duration_since(start) < Duration::from_secs(SLIDING_WINDOW_SECS) => {
                self.recent_failures = self.recent_failures.saturating_add(1);
            }
            _ => {
                self.window_start = Some(now);
                self.recent_failures = 1;
            }
        }

        if !self.base_interval.is_zero() {
            if self.consecutive_failures >= TAMPER_LOCKOUT_THRESHOLD {
                self.lockout_until = Some(now + Duration::from_secs(TAMPER_LOCKOUT_SECS));
                return true;
            }
            if self.consecutive_failures >= self.lockout_threshold {
                self.lockout_until = Some(now + self.lockout_duration);
            }
        }
        false
    }

    /// Resets failure counters upon full authentication success.
    pub fn record_success(&mut self) {
        self.consecutive_failures = 0;
        self.recent_failures = 0;
        self.window_start = None;
        self.lockout_until = None;
        self.last_verified_round = None;
    }

    /// Resets attempt timer and failure counters (for test fixtures only).
    pub fn reset_for_test(&mut self) {
        self.last_attempt = None;
        self.record_success();
    }
}
