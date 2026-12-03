//! Durable TOTP Replay State Tracking (FR-08)
//!
//! Tracks accepted TOTP time steps across both SSH signing and administrative sessions.
//! Persists accepted steps to durable storage (`replay_state.json`) so a backend restart
//! cannot silently clear accepted state and enable replay attacks.

use std::collections::BTreeSet;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct ReplayStateData {
    pub last_accepted_step: Option<u64>,
    pub consumed_steps: BTreeSet<u64>,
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
