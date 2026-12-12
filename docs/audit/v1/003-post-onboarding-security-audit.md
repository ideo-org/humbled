# Security Audit Report 003 — Post-Onboarding Follow-Up Audit & Hardening

**Report ID:** `HMB-AUD-2026-003`  
**Audit Date:** 2026-11-29  
**Audited Baseline Commit:** `52f45a2` (`feat(1p*,onboarding): implement hardened 1P* protocol, one-time accessible onboarding, and audit registry`)  
**Status:** **4 Resolved (`HMB-2026-006`, `008`, `009`, `010`) • 1 Deferred Architecture Item (`HMB-2026-007`)**  

---

## 1. Executive Summary

Following implementation of **1P\*** and the single-key one-time onboarding flow in commit `52f45a2`, we conducted a second adversarial audit examining the HTTP coordinator bridges (`apps/agent/src/http_bridge.rs`, `apps/web/server.py`), administrative endpoints, round-limit bounds, session failure oracles, and default credential boundaries.

While the core **1P\*** visual challenge protocol (`HMB-2026-001` through `005`) held up cleanly, **5 concrete defense-in-depth gaps (`HMB-2026-006` through `HMB-2026-010`)** were discovered at commit `52f45a2`. Four were immediately remediated on top of `52f45a2`, and `HMB-2026-007` (CORS scoping) is tracked cleanly for upcoming dynamic-port static hosting.

---

## 2. Finding Matrix

| ID | Severity | Component | Description | Disposition |
|---|---|---|---|---|
| `HMB-2026-006` | **High** | `http_bridge.rs`, `server.py` | Unauthenticated `/api/admin/reset` wipe & unauthenticated `/api/admin/keys/*` mutations | **Resolved** (`/api/admin/reset` soft-disabled in production; key mutations require Admin token) |
| `HMB-2026-007` | **High** | `http_bridge.rs`, `server.py` | Wildcard CORS (`Access-Control-Allow-Origin: *`) + PNA header on local coordinator | **Deferred TODO** (scoped for non-fixed port static web hosting & ESP32 deployment) |
| `HMB-2026-008` | **Medium** | `crates/protocol`, `services/signer`, `/onboarding` | `1–2` rounds unwarned, `max_rounds` capped at `15`, and fixed 60s timeout unconfigurable | **Resolved** (`1–30` round range with `3` default & warning; `10s–60s` timeout per round) |
| `HMB-2026-009` | **Medium** | `services/signer` | Seal & policy persistence boundary vs. hardware restart semantics | **Documented & Scoped** (`HMB-2026-006` blocks remote `/api/admin/reset` wipe of active seal) |
| `HMB-2026-010` | **High / Anti-Oracle** | `services/signer/src/lib.rs` (`claim_device_code`) | Early `InvalidDeviceCode` / `DeviceCodeConsumed` error creates a 1-RTT wrong-PIN oracle | **Resolved** (**Constant-Shape Shadow Session**: wrong PINs run full decoy rounds and fail uniformly at end) |

---

## 3. Detailed Findings & Remediations

### `HMB-2026-006` — Unauthenticated Enclave Reset & Multi-Key HTTP Routes (High)
- **Observation at `52f45a2`:** Even after soft-disabling `/settings` and `SSHKeyManager` in `apps/web2`, HTTP `POST /api/admin/reset` remained callable without authentication, wiping `onboarded = false` and resetting OWC counters. Similarly, `/api/admin/keys/generate`, `/api/admin/keys/active`, `/api/admin/keys/delete`, and `DELETE /api/admin/keys` did not enforce an admin token in the HTTP bridges.
- **Remediation:**
  - Soft-disabled `POST /api/admin/reset` across both `apps/agent/src/http_bridge.rs` and `apps/web/server.py` (`403 Forbidden`), allowing invocation only when `HUMBLED_ENABLE_SANDBOX_RESET=1` is explicitly exported for CI/lab tests.
  - Enforced mandatory administrative bearer/body `token` presence (`401 Unauthorized`) on all `/api/admin/keys/*` HTTP mutation handlers.

### `HMB-2026-007` — Wildcard CORS Policy on Coordinator Bridge (High — Tracked TODO)
- **Observation at `52f45a2`:** `write_file_response` and `write_json` in `apps/agent/src/http_bridge.rs` return `Access-Control-Allow-Origin: *` and `Access-Control-Allow-Private-Network: true`.
- **Disposition:** Intentionally left active during local/ESP32 variable-port bring-up; tracked cleanly with `TODO(security/HMB-2026-007)` in `apps/agent/src/http_bridge.rs` to lock CORS down to explicit dynamic origin allowlists once non-fixed static hosting ports finalize. Meanwhile, soft-disabling `/api/admin/reset` and requiring tokens on policy/key mutations limits cross-origin impact.

### `HMB-2026-008` — Round Ceiling (`30`), Low-Round Warnings & Round Timeouts (Medium)
- **Observation at `52f45a2`:** `DifficultyProfile::max_rounds` was capped at `15`, no live risk warning appeared when onboarding selected `1–2` rounds, and per-round timeouts were fixed rather than user-configurable.
- **Remediation:**
  - Raised `DifficultyProfile::max_rounds` to **`30`** across `SSH_SIGNING`, `ADMIN_CONFIG`, and `KEY_MANAGEMENT` (`(1/5)^30 ≈ 1.07 × 10^-21` / `69.66 bits` worst-case escalation barrier).
  - Kept SSH default minimum at **`3` rounds** (`0.8%` single-attempt odds + exponential throttling), allowed configurable `1–30` range in `/onboarding`, and added live warnings whenever `ssh_min_rounds < 3` alongside a clear roadmap note for upcoming **Trusted Devices & WebAuthn Passkeys** (which will harden even `1`-round prompts).
  - Added configurable `round_timeout_secs` (`10–60` seconds per round, default `60s`) wired end-to-end across `crates/protocol`, `services/signer`, `http_bridge.rs`, `server.py`, and `/onboarding` (with live `<25s` expiry risk warning).

### `HMB-2026-010` — Anti-Oracle Constant-Shape Shadow Session for Wrong Device PINs (High)
- **Observation at `52f45a2`:** `SignerService::claim_device_code` immediately returned `Err(SignerError::InvalidDeviceCode)` or `Err(SignerError::DeviceCodeConsumed)` whenever a 6-digit PIN did not match the pending session. An adversary could enumerate PINs in 1 HTTP round-trip and learn immediately whether a PIN existed before investing effort in visual rounds.
- **Remediation (Zero Early-Rejection Oracle):**
  - Implemented `ShadowSession` (`claim_device_code` -> `spawn_shadow_session`) inside `services/signer/src/lib.rs`:
    - Any syntactically valid 6-digit PIN (`000000`–`999999`) that is wrong, already consumed, cancelled, or submitted with no matching active session **does NOT reject early**.
    - Instead, the signer issues an indistinguishable `ChallengeData` (`sess-<trng_hex>`, identical `total_rounds`, 64-character visual grid, TRNG-rotated `legend`, active key fingerprint, and `round_timeout_secs` window).
    - The session advances cleanly through all `1..total_rounds` visual rounds using real `ExponentialThrottle` enforcement and rejects uniformly **only on the final round** with generic `SessionState::Failed` / `AUTHENTICATION_FAILED` (`"Authentication failed."`), never revealing whether the PIN or a challenge move was wrong, and never touching the real active session or issuing a signature.
  - Verified by `test_device_code_single_use_and_burn`, `test_cancelled_session_burns_unclaimed_device_code`, and `test_round_bounds_1_to_30_cap` in `services/signer`.
