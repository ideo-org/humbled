//! 1P* Exponential Verification Throttling, Persistent Escalation & Adaptive Lockout
//!
//! Replaces flat throttling with exponential backoff, non-decaying round escalation,
//! exponential step-down recovery on full authentication, and temporary/tamper lockouts:
//! - Base interval: 2s (SSH signing) / 4s (Admin/Config)
//! - Exponential backoff on consecutive failures: 2s -> 4s -> 8s -> 16s -> 32s -> 60s
//! - Persistent failure escalation: rounds NEVER reset on wall-clock timers (no 24h reset);
//!   each cleared full session steps escalation down exponentially (e.g. 30 -> 10 -> 5 -> 3 -> 2)
//! - Lockout after threshold consecutive failures (10 fails -> 15m SSH, 5 fails -> 30m Admin)
//! - High-abuse tamper lockout at 20 consecutive failures (1 hour)

#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};
use thiserror::Error;
#[cfg(target_arch = "wasm32")]
use web_time::{Duration, Instant};

pub const MIN_VERIFICATION_INTERVAL: Duration = Duration::from_millis(2000);
pub const MAX_ESCALATION_PENALTY: u32 = 30;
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
            lockout_until: None,
            lockout_threshold: lockout_threshold.max(1),
            lockout_duration,
            last_verified_round: None,
        }
    }

    /// Exponential step-down decay of escalated round penalty upon clearing a full valid session.
    /// Never resets to zero in one shot from heavy escalation (e.g. from +28 at base 2 -> 30 rounds:
    /// 30 -> 10 (+8) -> 5 (+3) -> 3 (+1) -> 2 (+0)).
    pub fn step_down_escalation(current: u32) -> u32 {
        match current {
            0 | 1 => 0,
            2..=5 => current / 2,
            6..=9 => (current + 1) / 3,
            n => (n * 3) / 10,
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

    /// Returns active failure-escalation penalty rounds.
    /// Does NOT decay or reset after 24 hours; only exponential step-down on valid auth reduces it.
    pub fn recent_failures(&mut self) -> u32 {
        self.recent_failures
    }

    pub fn set_recent_failures(&mut self, count: u32) {
        self.recent_failures = count;
    }

    /// Returns `true` when time-based throttling is explicitly disabled (test harnesses).
    pub fn is_zero_interval(&self) -> bool {
        self.base_interval.is_zero()
    }

    /// Returns `true` when failures reached the high-abuse tamper lockout threshold.
    pub fn is_tamper_lockout(&self) -> bool {
        self.consecutive_failures >= TAMPER_LOCKOUT_THRESHOLD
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

    /// Records a failed verification attempt, updating exponential backoff, persistent
    /// round escalation (capped at `MAX_ESCALATION_PENALTY`), and lockout state.
    pub fn record_failure(&mut self) -> bool {
        self.record_failure_with_cap(MAX_ESCALATION_PENALTY)
    }

    /// Records a failed verification attempt while capping persistent round escalation at
    /// `max_escalation` (so reaching the 30-round ceiling does not trap recovery above 30).
    /// Escalates round penalty exponentially (`0 -> 1 -> 3 -> 7 -> 15 -> 28`) so even a
    /// single-character password reaches the 30-round ceiling within 5 failures.
    /// Escalated rounds NEVER reset after 24 hours; only clearing sessions steps them down.
    /// Returns `true` if the tamper-level lockout threshold was reached.
    pub fn record_failure_with_cap(&mut self, max_escalation: u32) -> bool {
        let now = Instant::now();
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        self.last_verified_round = None;
        self.recent_failures = self
            .recent_failures
            .saturating_mul(2)
            .saturating_add(1)
            .min(max_escalation.min(MAX_ESCALATION_PENALTY));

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

    /// Clears temporary failure backoff/lockout and steps down round escalation exponentially
    /// upon full authentication success (`30 -> 10 -> 5 -> 3 -> 2` rounds at baseline 2).
    pub fn record_success(&mut self) {
        self.consecutive_failures = 0;
        self.recent_failures = Self::step_down_escalation(self.recent_failures);
        self.lockout_until = None;
        self.last_verified_round = None;
    }

    /// Resets attempt timer and all failure counters (for test fixtures only).
    pub fn reset_for_test(&mut self) {
        self.last_attempt = None;
        self.consecutive_failures = 0;
        self.recent_failures = 0;
        self.lockout_until = None;
        self.last_verified_round = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exponential_step_down_decay_from_max_escalation() {
        let mut throttle = ExponentialThrottle::new(Duration::ZERO);
        for _ in 0..50 {
            throttle.record_failure_with_cap(28); // saturates at 30 rounds for base=2
        }
        assert_eq!(throttle.recent_failures(), 28);

        // Clearing 30 rounds -> 10 (+8), clear 10 -> 5 (+3), clear 5 -> 3 (+1), clear 3 -> 2 (0)
        throttle.record_success();
        assert_eq!(throttle.recent_failures(), 8);
        throttle.record_success();
        assert_eq!(throttle.recent_failures(), 3);
        throttle.record_success();
        assert_eq!(throttle.recent_failures(), 1);
        throttle.record_success();
        assert_eq!(throttle.recent_failures(), 0);
    }

    #[test]
    fn test_exponential_failure_escalation_for_single_char_password() {
        let mut throttle = ExponentialThrottle::new(Duration::ZERO);
        // Base 2 rounds (1-char password): max escalation penalty is 28 (2 + 28 = 30 rounds)
        let expected = [1, 3, 7, 15, 28, 28];
        for exp in expected {
            throttle.record_failure_with_cap(28);
            assert_eq!(throttle.recent_failures(), exp);
        }
    }

    #[test]
    fn test_step_down_is_strictly_decreasing_and_monotonic() {
        let mut prev_next = 0;
        for p in 1..=30u32 {
            let next = ExponentialThrottle::step_down_escalation(p);
            assert!(next < p, "step_down({p}) = {next} must decrease");
            assert!(
                next >= prev_next,
                "step_down must be monotonic non-decreasing: {next} < {prev_next}"
            );
            prev_next = next;
        }
    }
}
