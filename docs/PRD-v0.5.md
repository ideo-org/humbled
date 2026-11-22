# Humbled — Product Requirements Document v0.5
## Automated TOTP Augmentation for Owner Authentication

- **Status:** Approved / Implemented
- **Target Release:** v0.5-poc
- **Scope:** Local Development Environment & Hosted Microkernel Simulation

---

## 1. Executive Summary

Humbled protects Ed25519 SSH signing keys inside dedicated hardware enclave / microkernel boundaries. Prior releases (v0.2 & v0.3) established visual 1P challenge-response owner authentication via directional arrow mappings.

PRD v0.5 introduces **Automated TOTP Augmentation**:
1. **Dual-Factor Authentication:** Both visual challenge confirmation and a time-based one-time password (TOTP, RFC 6238) are evaluated together by the secure microkernel.
2. **Zero Developer Friction:** The local coordinator (`humbled-agent` / web server bridge) automatically generates and attaches the 6-digit TOTP from a local development seed (`~/.humbled/config.toml`). The developer never copies or types an OTP.
3. **Single Unified Mechanism:** One owner authentication mechanism protects both SSH signing (grants exactly 1 pending signature) and administrative sessions (grants bounded admin session). Neither grants the other.
4. **Authoritative Microkernel Verification:** The hardware microkernel authoritatively verifies both factors using constant-time comparison, atomic time-step consumption, replay prevention across restarts, and a minimum 2-second rate-limiting throttle.
5. **Strict Boundary Isolation:** The browser client NEVER receives, generates, or stores OTP secrets. It remains a pure visual-challenge interface.

---

## 2. Core Principles

- **P1: Absolute Secret Protection:** Private keys never leave the microkernel. TOTP seeds never touch the browser, frontend bundles, git history, or logs.
- **P2: Dual-Factor Conjunction:** Microkernel authorization requires:
  $$\text{Authorized} \iff \text{ValidSession} \land \text{VisualMatch} \land \text{TotpMatch} \land \text{AttemptPermitted}$$
- **P3: Purpose Binding:** An authorized SSH signing session cannot grant administrative access. An admin login cannot authorize an SSH signature.
- **P4: Generic Error Disclosure:** Failed verification returns `{"status": "Failed", "code": "AUTHENTICATION_FAILED"}` without disclosing which factor failed or whether a code was expired/replayed.
- **P5: Durable Replay Prevention:** Accepted TOTP time steps are committed to durable state (`replay_state.json`) so process restarts cannot enable step replay.

---

## 3. Threat Model & Security Posture

| Threat Vector | Mitigation Strategy |
| :--- | :--- |
| **Visual Shoulder Surfing / Screen Capture** | Attacker observing the screen cannot authenticate without the 20-byte TOTP seed on the laptop. |
| **Local Process Compromise / Key Theft** | Hardware Ed25519 private key cannot be exported over any protocol opcode. |
| **Step Replay Attack** | Microkernel tracks accepted step $T$; duplicate submissions within the 30s window are rejected. |
| **Timing Side-Channel Analysis** | Dual factors are evaluated in constant-time with boolean accumulation (`ct_eq`). |
| **Brute Force / Rapid Submission** | Microkernel enforces minimum 2-second interval between verification attempts. |
| **Process Restart Replay** | Replay history is persisted to `replay_state.json` and pruned after 24 hours. |
| **Cross-Purpose Privilege Escalation** | `SessionPurpose` is strictly checked: `SshSigning` vs `AdminAccess`. |

---

## 4. Functional Requirements

- **FR-01: Dual-Factor Verification Engine:** Authoritatively validates visual directional response and RFC 6238 TOTP together.
- **FR-02: Zero Manual OTP Entry:** Developer never types or views 6-digit codes during normal workflows.
- **FR-03: Unified Mechanism, Bounded Purpose:** Single owner authentication mechanism governs both SSH signing (single-use) and Admin sessions (bounded TTL, default 900s).
- **FR-04: TOTP Cryptographic Profile:** HMAC-SHA-1, 6 digits, 30-second time step, Unix epoch, tolerance window $[T-1, T]$.
- **FR-05: Strict Browser Boundary:** Web UI receives only challenge grids and returns only directional inputs.
- **FR-06: Plaintext Development Configuration:** Seed stored in `~/.humbled/config.toml` (0600 permissions, git-ignored).
- **FR-07: Timing Mitigation:** Constant-time verification logic with constant execution paths.
- **FR-08: Durable Replay State:** Microkernel persists consumed time steps to disk; survives restarts.
- **FR-09: Auto Same-Window Pacing:** Local coordinator paces consecutive requests across window boundaries.
- **FR-10: Generic Error Reporting:** Single generic error code `AUTHENTICATION_FAILED`.
- **FR-11: Atomic Acceptance:** Time step is consumed only when both visual and TOTP factors pass.
- **FR-12: Microkernel Throttling:** Minimum 2.0-second delay between consecutive verification attempts; max 1 pending session.
- **FR-13: Development Seed Provisioning:** `enroll.ps1` / `enroll.py` creates fresh 20-byte seed with non-consuming test.
- **FR-14: Development Seed Rotation:** `rotate.ps1` / `rotate.py` safely updates seed and invalidates prior session/replay state.

---

## 5. Protocol Extensions

### New Opcodes
- `Opcode::BeginAdminSession (11)`: Requests an administrative challenge session.
- `Opcode::ValidateAdminSession (12)`: Validates an admin token.
- `Opcode::AdminLogout (13)`: Revokes an active admin session token.

### Payload Enhancements
- `SubmitResponsePayload`: Optional `totp: Option<String>` field.
- `SubmitResponseResult`: Added `code: Option<String>` and `admin_token: Option<String>`.
- `SessionPurpose`: Enum distinguishing `SshSigning` from `AdminAccess`.

---

## 6. Acceptance Matrix Summary (19 Test Cases)

| Test ID | Description | Result |
| :--- | :--- | :--- |
| **TC-01** | Baseline SSH signing regression (visual-only mode) | **PASS** |
| **TC-02** | Valid visual + valid TOTP authorization | **PASS** |
| **TC-03** | Valid visual + invalid TOTP rejection | **PASS** |
| **TC-04** | Invalid visual + valid TOTP rejection | **PASS** |
| **TC-05** | Invalid visual + invalid TOTP generic rejection | **PASS** |
| **TC-06** | Missing TOTP in visual-plus-totp mode | **PASS** |
| **TC-07** | Replay current time step rejected | **PASS** |
| **TC-08** | Previous window step ($T-1$) accepted | **PASS** |
| **TC-09** | Older window step ($T-2$) rejected | **PASS** |
| **TC-10** | Future step ($T+1$) rejected | **PASS** |
| **TC-11** | Rapid successive authentications throttled | **PASS** |
| **TC-12** | Process restart mid-session & durable replay persistence | **PASS** |
| **TC-13** | Seed provisioning lifecycle (`enroll`) | **PASS** |
| **TC-14** | Seed rotation lifecycle (`rotate`) | **PASS** |
| **TC-15** | Microkernel rate limiting (2s attempt interval) | **PASS** |
| **TC-16** | Max 1 pending session returns Busy | **PASS** |
| **TC-17** | Admin session authentication & lifecycle | **PASS** |
| **TC-18** | Admin session cannot sign SSH (purpose binding) | **PASS** |
| **TC-19** | Zero secret exposure verification | **PASS** |
