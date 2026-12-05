//! Durable TOTP Replay State Tracking (FR-08)
//!
//! Tracks accepted TOTP time steps across both SSH signing and administrative sessions.
//! Persists accepted steps to durable storage (`replay_state.json`) so a backend restart
//! cannot silently clear accepted state and enable replay attacks.

use std::collections::{BTreeMap, BTreeSet};
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use humbled_protocol::{ActivityDayEntry, DifficultyPoint};

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct ReplayStateData {
    pub last_accepted_step: Option<u64>,
    pub consumed_steps: BTreeSet<u64>,
    #[serde(default)]
    pub activity_days: BTreeMap<String, ActivityDayEntry>,
    #[serde(default)]
    pub difficulty_history: Vec<DifficultyPoint>,
}

/// Converts Unix timestamp (seconds) into UTC `YYYY-MM-DD` without external date crates.
fn utc_date_from_epoch_secs(epoch_secs: u64) -> String {
    let z = (epoch_secs / 86400) as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!("{year:04}-{m:02}-{d:02}")
}

#[derive(Debug, Clone)]
pub struct ReplayState {
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    file_path: Option<PathBuf>,
    data: ReplayStateData,
}

impl ReplayState {
    pub fn memory_only() -> Self {
        Self {
            file_path: None,
            data: ReplayStateData::default(),
        }
    }

    /// Loads replay state from disk if exists, or creates new state targeting path.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_or_create(path: &Path) -> Self {
        let data = if path.exists() {
            fs::read_to_string(path)
                .ok()
                .and_then(|c| serde_json::from_str::<ReplayStateData>(&c).ok())
                .unwrap_or_default()
        } else {
            ReplayStateData::default()
        };

        Self {
            file_path: Some(path.to_path_buf()),
            data,
        }
    }

    /// In-memory fallback on wasm32 targets without filesystem access.
    #[cfg(target_arch = "wasm32")]
    pub fn load_or_create(_path: &Path) -> Self {
        Self::memory_only()
    }

    /// Checks if a given TOTP step index has already been consumed.
    pub fn is_consumed(&self, step: u64) -> bool {
        self.data.consumed_steps.contains(&step)
    }

    /// Records a step index as consumed and immediately persists to durable storage.
    pub fn record_consumed(&mut self, step: u64) -> io::Result<()> {
        self.data.last_accepted_step = Some(step);
        self.data.consumed_steps.insert(step);

        // Keep state bounded: retain consumed steps within last 2880 steps (~24 hours)
        let cutoff = step.saturating_sub(2880);
        self.data.consumed_steps.retain(|&s| s >= cutoff);

        self.persist()
    }

    /// Records an authentication attempt (success or failure) into the 366-day activity
    /// heatmap and difficulty history timeline, persisting immediately to durable storage.
    pub fn record_auth_attempt(
        &mut self,
        epoch_secs: u64,
        success: bool,
        rounds: u32,
        lockout: bool,
    ) -> io::Result<()> {
        let date = utc_date_from_epoch_secs(epoch_secs);
        let cutoff_date = utc_date_from_epoch_secs(epoch_secs.saturating_sub(366 * 86400));

        let entry = self
            .data
            .activity_days
            .entry(date.clone())
            .or_insert_with(|| ActivityDayEntry {
                date,
                success_count: 0,
                failed_count: 0,
                max_difficulty_rounds: rounds,
            });
        if success {
            entry.success_count = entry.success_count.saturating_add(1);
        } else {
            entry.failed_count = entry.failed_count.saturating_add(1);
        }
        if rounds > entry.max_difficulty_rounds {
            entry.max_difficulty_rounds = rounds;
        }
        self.data.activity_days.retain(|k, _| *k >= cutoff_date);

        let outcome = if success {
            "success"
        } else if lockout {
            "lockout"
        } else {
            "failed"
        };
        self.data.difficulty_history.push(DifficultyPoint {
            timestamp: epoch_secs,
            ssh_effective_rounds: rounds,
            outcome: outcome.to_string(),
        });
        if self.data.difficulty_history.len() > 256 {
            let excess = self.data.difficulty_history.len() - 256;
            self.data.difficulty_history.drain(0..excess);
        }

        self.persist()
    }

    pub fn activity_days(&self) -> Vec<ActivityDayEntry> {
        self.data.activity_days.values().cloned().collect()
    }

    pub fn difficulty_history(&self) -> Vec<DifficultyPoint> {
        self.data.difficulty_history.clone()
    }

    /// Clears replay state (e.g. during credential seed rotation, FR-14).
    pub fn clear(&mut self) -> io::Result<()> {
        self.data.last_accepted_step = None;
        self.data.consumed_steps.clear();
        self.persist()
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn persist(&self) -> io::Result<()> {
        if let Some(ref path) = self.file_path {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let json = serde_json::to_string_pretty(&self.data)
                .map_err(|e| io::Error::other(e.to_string()))?;
            fs::write(path, json)?;
        }
        Ok(())
    }

    #[cfg(target_arch = "wasm32")]
    fn persist(&self) -> io::Result<()> {
        Ok(())
    }
}
