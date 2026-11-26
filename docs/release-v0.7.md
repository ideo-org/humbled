# Humbled v0.7 Release Report & Verification Evidence
**Release Theme: "Ordinary SSH. Visible Hardware Security."**

---

## 1. Executive Summary
Humbled v0.7 achieves full stock OpenSSH compatibility (`ssh.exe` on Windows and OpenBSD `ssh` on POSIX) through a native SSH agent implementation (`humbled-agent`). Developers interact with standard OpenSSH and Git-over-SSH using `IdentityAgent \\.\pipe\humbled-ssh-agent` without wrapper binaries. All cryptographic signing decisions remain strictly authoritative within the Dabao enclave microkernel, secured by zero-knowledge visual-plus-TOTP authorization and real-time hardware telemetry.

---

## 2. Key Accomplishments

### 2.1 Native OpenSSH Agent (`apps/agent`)
- Implements standard SSH agent wire protocol (RFC draft / OpenSSH protocol).
- Communicates via Windows Named Pipe `\\.\pipe\humbled-ssh-agent` and POSIX Unix domain socket (`/tmp/humbled-ssh-agent.sock`).
- Mutex-serialized signing request queue (`signing_lock`) with automatic stale-session cleanup (`cancel_request("")`) and proportional timeout handling (`rounds * 60s`).
- Bounds checking (max message size <= 256KB) and rejection of unsupported flags (`SSH_AGENT_OLD_SIGNATURE`).
- Strict rejection of unsupported key-mutation opcodes (`SSH_AGENTC_ADD_IDENTITY`, `SSH_AGENTC_REMOVE_IDENTITY`, `SSH_AGENTC_LOCK`, etc.) with `SSH_AGENT_FAILURE` to preserve enclave sovereignty.
- Auto-exports `demo.pub`, `default.pub`, and named `.pub` keys to `~/.humbled/keys/` with automatic Windows `icacls` NTFS ACL lockdown, and prioritizes active key at index 0 for seamless fallback when `IdentityFile` is omitted.
- Standardized UI URL at `http://127.0.0.1:9999` with direct Windows shell browser auto-launch (`explorer.exe`).

### 2.2 Dabao Enclave & Hardware Telemetry (`services/signer`)
- Ring buffer event logging with correlation IDs (`req-...`) and strict provenance labeling:
  - `[APPLICATION EVENT]`: Host agent requests, user challenge submissions.
  - `[SIMULATED HARDWARE EVENT]`: Enclave RRAM key retrieval, TRNG entropy, OWC increment, Ed25519 signing.
  - `[DERIVED VISUALIZATION]`: Frontend telemetry aggregation.
- Replay prevention and monotonic rollback protection (Dabao Monotonic One-Way Counter).
- Physical tamper modeling (active shield mesh breach and voltage glitching) triggering hardware zeroization of active key slots.
- Controlled Enclave Reset and Reprovisioning endpoint (`OP_RESET_ENCLAVE`).

### 2.3 Live Hardware Console & Attack Console (`apps/web2`)
- **Setup & Diagnostics Wizard:** 7-step guided setup with 6-point live diagnostics.
- **Correlated Event Timeline:** Real-time event feed filterable by correlation ID with provenance badges.
- **Attack Console:** Interactive adversarial tests for Replay rejection, Rollback counter violation, Tamper zeroization lockdown, and Enclave Reset.
- **Key Management:** Enclave key slot inspection and copyable public key / OpenSSH config snippets.
- Successfully built and packaged into ESP32 SPIFFS flash budget (`434,888` bytes / `1,572,864` bytes, `27.65%` utilization).

---

## 3. Master Acceptance Verification Matrix

| Suite | Scope | Target | Result |
| :--- | :--- | :--- | :--- |
| **Suite 1** | Full Rust Workspace Unit & Integration Tests | Cargo Workspace | **100% PASS (120 tests)** |
| **Suite 2** | PRD v0.7 Acceptance Matrix | `v07_acceptance_tests.rs` | **100% PASS (9/9 tests)** |
| **Suite 3** | Stock OpenSSH Client Native Integration | `ssh-add` & `ssh` on IPC | **100% PASS** |
| **Suite 4** | Adversarial Silicon Defense Demos | Replay, Rollback, Tamper | **100% PASS** |
| **Suite 5** | Event Correlation & Provenance Audit | Log inspection & tags | **100% PASS** |
| **Web2 & Contract** | Playwright UI (10 specs), `@humbled/client` (6 tests), `test_contract.py` (6 checks) | SvelteKit + TS + HMBL | **100% PASS** |
| **CI Full-Stack E2E** | Headless Playwright + Stock OpenSSH + TOTP + ESP32 Sim + Repo Hygiene | `ubuntu-latest` & `windows-latest` | **100% PASS** |

---

## 4. Verification Execution Log Reference
- **Master v0.7 Verification Script:** `tools/windows/test-v07.ps1`
- **Clippy Quality Verification:** `cargo clippy --all-targets -- -D warnings` (Clean, 0 warnings)
- **Formatting Verification:** `cargo fmt --all -- --check` (Clean)
