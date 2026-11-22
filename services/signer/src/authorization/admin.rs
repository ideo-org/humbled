//! Administrative Session Management (FR-06, FR-07, FR-13)
//!
//! Admin login requires the same combined authentication (visual + TOTP) as SSH signing,
//! but grants a bounded administrative session rather than an SSH signature authorization.
//! Success for one purpose must NOT silently grant the other.

use rand::RngCore;
use std::collections::HashMap;

pub const DEFAULT_ADMIN_SESSION_TTL_SECS: u64 = 900; // 15 minutes

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AdminSessionRecord {
    pub token: String,
    pub created_at: u64,
    pub expires_at: u64,
}

#[derive(Debug, Default)]
pub struct AdminSessionManager {
    sessions: HashMap<String, AdminSessionRecord>,
}

impl AdminSessionManager {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }

    /// Creates and registers a new bounded admin session token.
    pub fn create_session(&mut self, now: u64, ttl_secs: u64) -> AdminSessionRecord {
        let mut token_bytes = [0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut token_bytes);
        let token = format!("adm_{}", hex::encode(token_bytes));

        let ttl = if ttl_secs == 0 {
            DEFAULT_ADMIN_SESSION_TTL_SECS
        } else {
            ttl_secs
        };
        let record = AdminSessionRecord {
            token: token.clone(),
            created_at: now,
            expires_at: now + ttl,
        };

        self.sessions.insert(token, record.clone());
        self.cleanup_expired(now);
        record
    }

    /// Validates an administrative session token.
    pub fn validate_token(&mut self, token: &str, now: u64) -> Option<&AdminSessionRecord> {
        self.cleanup_expired(now);
        self.sessions.get(token).filter(|s| now < s.expires_at)
    }

    /// Revokes an administrative session token upon logout.
    pub fn revoke_token(&mut self, token: &str) -> bool {
        self.sessions.remove(token).is_some()
    }

    fn cleanup_expired(&mut self, now: u64) {
        self.sessions.retain(|_, s| now < s.expires_at);
    }
}
