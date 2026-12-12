# Audit v2-004: Timeout Penalty Bypass via `get_session_status` & Failed-Challenge Grid Regeneration

- **Report ID:** `HMB-AUD-v2-004`
- **Date:** 2026-12-13
- **Baseline Commit:** `ab967a3`
- **Status:** **Verified in Code • Mitigation Tracked in [`ROADMAP.md`](../../../ROADMAP.md)**

---

## 1. Executive Summary

Code inspection against baseline commit `ab967a3` confirms two related vulnerabilities in `services/signer/src/lib.rs` that allow an attacker to harvest fresh Round-1 `1P*` grids across timeouts and retries:

1. **Timeout Penalty Bypass via `get_session_status` (`HMB-v2-006`):**
   While `begin_signing_request`, `get_challenge`, `submit_response`, and `sign_with_key` call `record_bruteforce_failure` when expiring an active `SessionState::Challenging` session, **`get_session_status` (`services/signer/src/lib.rs:2327-2333`) transitions `session.state = SessionState::Expired` without calling `record_bruteforce_failure`**. Because `apps/web2` polls status continuously, a session that times out while polled becomes `SessionState::Expired` (terminal) before the next `begin_signing_request` call — causing `begin_signing_request` (`!is_terminal` check) to skip `record_bruteforce_failure` completely. (`begin_admin_session` likewise expires old sessions without recording a timeout failure.)
2. **Fresh Round-1 Grid Generation on Failed / Timed-Out Retries (`HMB-v2-007`):**
   Every call to `begin_signing_request` (`services/signer/src/lib.rs:1388`) invokes `generate_guarded_1p_star_round(...)` with fresh TRNG entropy, even if the previous session failed, timed out, or was cancelled after `GetChallenge`. An attacker who repeatedly initiates and times out (or fails) sessions can collect multiple independent Round-1 `ChallengeData` color-bucket samples for the first passphrase character `P[0]` and correlate candidates across attempts.

---

## 2. Verified Code Evidence (`ab967a3`)

| Issue | Exact Location | Observed Behavior |
|---|---|---|
| **Timeout Penalty Skipped on Poll** | [`services/signer/src/lib.rs:2327-2333`](../../../services/signer/src/lib.rs#L2327-L2333) (`get_session_status`) | Sets `session.state = SessionState::Expired` when `now >= session.expires_at`, without calling `record_bruteforce_failure`. Subsequent `begin_signing_request` sees `is_terminal == true` and skips escalation. |
| **Fresh Round-1 Grid Per Retry** | [`services/signer/src/lib.rs:1388`](../../../services/signer/src/lib.rs#L1388) (`begin_signing_request`) | Unconditionally calls `lock.generate_guarded_1p_star_round(...)` on every new session, issuing new `grid` and `color_buckets` layouts for `P[0]` after failures or timeouts. |

---

## 3. Recommended Mitigation (Tracked in `ROADMAP.md`)

1. **Always Escalate `Challenging` Timeouts:**
   In `get_session_status` and `begin_admin_session`, if `now >= session.expires_at && session.state == SessionState::Challenging`, call `lock.record_bruteforce_failure(&cid, purpose, "Challenge request timed out before completion")` before marking `SessionState::Expired`.
2. **Cache Failed / Timed-Out / `Challenging`-Cancelled Challenges Until Success:**
   - Cache the generated Round-1 `ChallengeData` (and `expected_answer` / `round_schedule` seed state) inside `SignerInner` (and persist its metadata across reboots if needed) whenever a `Challenging` session **fails, times out, or is cancelled**.
   - On subsequent `begin_signing_request` / `begin_admin_session` calls while the cache entry is active, replay the **exact same Round-1 `grid`, `color_buckets`, `colors`, and `expected_answer`** (re-binding only `session_id`, `challenge_id`, `payload_digest`, `total_rounds`, and `timeout_remaining_secs`) so retries, timeouts, and cancellations yield **zero** new color-bucket samples for `P[0]`.
   - **Discard immediately on genuine `Authorized` success** (and on `CompleteOnboarding`, `UpdateAuthPolicy`, and `ResetEnclave`) so legitimate users receive fresh TRNG-shuffled grids on their next login.
