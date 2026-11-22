# Humbled Release Notes — v0.5-poc
## Automated TOTP Augmentation for Owner Authentication

- **Release Date:** November 22, 2026
- **Git Tag:** `v0.5-poc`
- **Specification:** [PRD-v0.5.md](file:///n:/hack/humbled/docs/PRD-v0.5.md)
- **Architecture:** [authentication-v0.5.md](file:///n:/hack/humbled/docs/authentication-v0.5.md)

---

## 🚀 Key Highlights & New Capabilities

### 1. Dual-Factor Owner Authentication
Owner authentication now requires both visual challenge confirmation and a time-based one-time password (TOTP, RFC 6238). Even if an adversary captures the screen or observes the visual directional mapping, they cannot authenticate without the 20-byte development seed stored on the developer's workstation.

### 2. Zero-Friction Developer Experience
- **Zero Manual Copy-Pasting:** Developers never type or copy 6-digit OTP codes.
- **Automated Local Coordinator Injection:** `humbled-agent` and the local web server bridge detect challenge submissions, generate the RFC 6238 TOTP using the local seed, and attach it to the verification payload sent to the microkernel.
- **Strict Boundary Isolation:** The browser client NEVER receives, generates, or stores OTP secrets.

### 3. Unified Authentication Mechanism with Strict Purpose Binding
One owner authentication mechanism protects both:
- **SSH Signing:** Grants exactly **one** pending Ed25519 signature release.
- **Administrative Access:** Grants a bounded session token (default 900s TTL).

**Purpose Isolation:**
An authorized SSH signing session cannot grant an admin session; an active admin login cannot authorize an SSH signature (`SignerError::SessionPurposeMismatch`).

### 4. Authoritative Microkernel Verification
- **Constant-Time Verification:** Visual response and TOTP codes are evaluated in constant-time with boolean accumulation (`ct_eq`) to mitigate timing side-channel disclosures.
- **Generic Failure Response:** Verification failures return `AUTHENTICATION_FAILED` without disclosing which factor failed or whether a code was replayed.
- **Durable Replay Prevention:** Consumed TOTP steps are tracked in memory and persisted to disk (`replay_state.json`), preventing step replay across microkernel process restarts.
- **Attempt Throttling:** Enforces a minimum 2.0-second delay between consecutive verification submissions.

---

## 📦 Protocol Extensions

- **New Opcodes Added:**
  - `Opcode::BeginAdminSession (11)`
  - `Opcode::ValidateAdminSession (12)`
  - `Opcode::AdminLogout (13)`
- **Enhanced Structures:**
  - `SubmitResponsePayload`: Added `totp: Option<String>`.
  - `SubmitResponseResult`: Added `code: Option<String>` and `admin_token: Option<String>`.
  - `SessionPurpose`: Enum distinguishing `SshSigning` from `AdminAccess`.

---

## 🛠️ Tooling & Scripts

- `tools/development-enrollment/enroll.ps1` & `enroll.py`: Provisions fresh 20-byte seed to `~/.humbled/config.toml`.
- `tools/development-enrollment/rotate.ps1` & `rotate.py`: Rotates seed, invalidates sessions, and resets replay state.
- `tools/windows/test-v05.ps1`: One-click master acceptance suite verifying all 19 PRD Section 13 test cases.

---

## ✅ Master Acceptance Test Results (100% Green)

```text
================================================================================
   HUMBLED v0.5 MASTER ACCEPTANCE TEST SUITE
================================================================================
[PASS] Suite 1: Full Workspace Tests Passed (61 tests passed across all crates)
[PASS] Suite 2: All 19 PRD v0.5 Acceptance Tests Passed (tests/integration/tests/v05_acceptance_tests.rs)
  - test_tc01_baseline_visual_only_regression ... ok
  - test_tc02_valid_visual_plus_valid_totp ... ok
  - test_tc03_valid_visual_plus_invalid_totp ... ok
  - test_tc04_invalid_visual_plus_valid_totp ... ok
  - test_tc05_invalid_visual_plus_invalid_totp ... ok
  - test_tc06_missing_totp_in_visual_plus_totp_mode ... ok
  - test_tc07_replay_current_time_step_rejected ... ok
  - test_tc08_previous_window_step_accepted ... ok
  - test_tc09_older_window_step_rejected ... ok
  - test_tc10_future_step_rejected ... ok
  - test_tc11_rapid_successive_authentications_throttled ... ok
  - test_tc12_replay_state_persists_across_restart ... ok
  - test_tc13_seed_provisioning_lifecycle ... ok
  - test_tc14_seed_rotation_lifecycle ... ok
  - test_tc15_microkernel_rate_limiting ... ok
  - test_tc16_max_one_pending_session_returns_busy ... ok
  - test_tc17_admin_session_authentication ... ok
  - test_tc18_admin_session_cannot_sign_ssh ... ok
  - test_tc19_zero_secret_exposure ... ok
[PASS] Suite 3: Development Seed Provisioning & Rotation Lifecycle Passed!
================================================================================
   ALL HUMBLED v0.5 VERIFICATION SUITES PASSED (100% GREEN)!
================================================================================
```
