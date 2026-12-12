# Humbled Project Status & Release Acceptance Checklist

- **Updated:** 2026-12-13
- **Version:** v2.0 (Standalone Xous `humbled-enclave`, `HMBL-HID` v1, `HB03` KEK Auto-Unseal & ESP32 UART2)
- **Status:** **v2 Silicon USB HID, `HB03` RRAM Persistence & `dabao-emu` CI Verified (see [`V2_MIGRATION.md`](../../V2_MIGRATION.md))**

---

## Acceptance Gates Status Matrix

| Phase | Milestone / Gate | Status | Evidence / Verification |
|---|---|---|---|
| **Phase 0** | Host Environment Discovery | **PASS** | Documented in [environment.md](../dabao/environment.md); toolchain, MinGW GCC, Docker, OpenSSH recorded |
| **Phase 0** | Upstream Pinned Commits | **PASS** | Recorded in [tools/upstreams.lock](../../tools/upstreams.lock) (`bio-sim` @ `7e9c961`, `xous-core` @ `31fbe23`) |
| **Phase 1** | Unmodified BIO Smoke Test | **PASS** | APB self-test verified; trace captured in `tools/simulator/smoke-trace.fst` (45 KB) |
| **Phase 1** | Upstream Blink Simulation | **PASS** | `blink.bin` compiled and run; GPIO 21 toggling verified; `tools/simulator/blink-trace.fst` (114 KB) |
| **Phase 2** | Xous Hosted Bring-up | **PASS** | Xous hosted kernel built and tested; process key handshake & loopback IPC verified |
| **Phase 2** | Minimal Request/Reply Service | **PASS** | `Opcode::Ping` verified with sequence payload echo |
| **Phase 2** | Host-to-Xous Bridge | **PASS** | `humbled-xous-bridge` implemented; loopback TCP relay tested via `test-xous.ps1` |
| **Phase 3** | Signing Algorithm Selected | **PASS** | ADR recorded in [0001-signing-algorithm.md](../decisions/0001-signing-algorithm.md) (`ssh-ed25519`) |
| **Phase 3** | Ephemeral & Primary Identity | **PASS** | `Opcode::GenerateEphemeralIdentity` & `.env` `SignerService::primary()` key lifecycle verified |
| **Phase 3** | Public Key Export & Security | **PASS** | OpenSSH wire format, authorized_keys, SHA256 fingerprint verified; `SignerError::NotPermitted` blocks export |
| **Phase 4** | Native SSH-Agent Adapter | **PASS** | `humbled-agent` serves Windows Named Pipe (`\\.\pipe\humbled-ssh-agent`) & Unix socket (`/tmp/humbled-ssh-agent.sock`) |
| **Phase 5** | End-to-End SSH Authentication | **PASS** | Stock `ssh.exe` / `ssh` authenticates against `test_sshd.py` and fails closed when signer stopped or key mismatch |
| **Phase 6** | Portable Tooling & Doctor | **PASS** | Portable PowerShell entry points, `justfile`, `Taskfile.yml`, `doctor.ps1` (17/17 checks) |
| **v0.2** | Visual Challenge State Machine | **PASS** | HMBL v1 binary framing (`0x00`–`0x16`), 18 scenarios in `v02_acceptance_tests.rs`, live GCP SSH (`34.11.170.5`) |
| **v0.3** | SvelteKit UI & BLE Simulator | **PASS** | `apps/web2` static & Cloudflare builds; `sim/esp32/runner.py` & `test_contract.py` |
| **Multi-P** | Cyclic Password & Unicode Domains | **PASS** | `(round - 1) % len` cyclic indexing, full UTF-8/Emoji/CJK challenge domains, proportional timeout (`rounds * 60s`) |
| **v0.5** | Automated TOTP Dual-Factor | **PASS** | RFC 6238 coordinator OTP injection, `replay_state.json`, 2s throttle, 19 scenarios in `v05_acceptance_tests.rs` |
| **v0.7** | Dabao Enclave Telemetry & Defense | **PASS** | `DabaoTrng` (NIST SP 800-90B RCT/APT), `DabaoRram` DPA chaff/nuisance masking, `DabaoOwc` anti-rollback, `DabaoTamper` zeroization & enclave reset |
| **v0.7** | Strict Port 9999 & Key Selection | **PASS** | Strict `127.0.0.1:9999` Web UI, Option A (`IdentityFile ~/.humbled/keys/demo.pub`) + Index-0 active key fallback + Windows `icacls` ACL lockdown |
| **v0.7** | Playwright E2E (Local + Live + CI) | **PASS** | `apps/web2` UI suite (10 Playwright specs), Live GCP Playwright E2E, Cross-platform CI Full-Stack Playwright + OpenSSH (`test_ci_fullstack_e2e.py`) |
| **v0.7** | GitHub Actions Full CI/CD | **PASS** | Multi-OS workflows (`ci.yml`: Linux/Windows/macOS Rust + doc + audit; `web-ci.yml`: TS contract + web2 + SPIFFS + Playwright; `e2e-fullstack.yml`; `release.yml`) |
| **v2.0** | Standalone `humbled-enclave` + `dabao-emu` | **PASS** | Extracted from `dabao-console` (`~1.2 MB` `apps.uf2`); `build-dabao-xous.yml` + `test_hosted_dabao_emu_hid_roundtrip` (`127.0.0.1:6197`) |
| **v2.0** | Physical Silicon USB HID & `HB03` RRAM | **PASS** | `HMBL-HID` v1 (`0x1D50:0x6197`) + 5 ms IN pacing; `2691/2691` blocks flashed, `HB03` KEK slot `199` auto-unseal (`41` `humbled-signer` tests), persistent across hardware `RESET` |
| **v2.0** | Physical ESP32 BLE ↔ Baochip UART2 | **PARTIAL** | Live `Ping`, `GetDabaoTelemetry`, and `GetPublicKey` verified over `Humbled-ESP32-BLE`; full multi-round `CompleteOnboarding` + `1P*` BLE signing & post-reset `ssh humbled` bench check tracked in `TODO.md` |

---

## Verified Test Execution Summary

| Suite / Runner | Scope | Verified Result |
|---|---|---|
| **Cargo Workspace (`cargo test --workspace`)** | All 6 crates (`protocol`, `test-support`, `signer`, `xous`, `agent`, `integration`) | **120 passed, 0 failed** (7 + 4 + 3 + 3 + 3 + 18 + 19 + 9 + 27 + 25 + 2) |
| **Clippy & Formatting & Docs** | `cargo fmt`, `cargo clippy -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc` | **0 warnings, 0 errors** |
| **Frontend Diagnostics & Playwright UI (`apps/web2`)** | `svelte-check`, `vite build`, 10 Playwright UI specs (`dashboard`, `challenge`, `keyboard`) | **10 passed, 0 failed** |
| **Shared TypeScript Contract (`@humbled/client`)** | `tsc --noEmit`, `tsc`, `node --test` | **6 passed, 0 failed** |
| **Client Contract & HMBL Framing (`test_contract.py`)** | Ping, bad version/magic/64KB bounds, REST `/api/info` & negative `/api/response` | **6 passed, 0 failed** |
| **ESP32 BLE Bridge Simulator (`test_ci_esp32_bridge.py`)** | BLE GATT chunked HMBL RX/TX relay, `/api/esp32/diagnostics`, HTTP 502 fail-closed | **PASS** |
| **Full-Stack Cross-Platform CI E2E (`test_ci_fullstack_e2e.py`)** | TOTP enroll + Signer + Web2 (:9999) + Agent IPC + `ssh-add -l` + `ssh` + Headless Playwright (Pass & Wrong-Dir Fail) + Tamper/Rollback/Reset | **100% PASS** |
| **Live Remote GCP Playwright E2E (`test_playwright_e2e_challenge.py`)** | Stock `ssh.exe humbled whoami` -> `34.11.170.5` via Option A (`IdentityFile`) and omitted-`IdentityFile` fallback | **100% PASS** |

---

## Remaining Physical Bench Validation

Host-side, `dabao-emu`, `HB03` unit/silicon persistence, and physical USB HID (`Ping`, `GetPublicKey`, `GetDabaoTelemetry`, `ResetEnclave`, `CompleteOnboarding`) are verified. Remaining physical bench checks (tracked in [`TODO.md`](../../TODO.md) & [`V2_MIGRATION.md`](../../V2_MIGRATION.md)):
1. Tap physical `RESET` on `HB03`-onboarded Baochip and complete interactive `ssh humbled` → `/oauth/device` → `1P*` visual approval end-to-end (confirming zero passphrase prompt post-reboot).
2. Complete direct Chrome **WebHID** pairing/onboarding on silicon without `humbled-agent`.
3. Complete full multi-round `CompleteOnboarding` + `1P*` signing end-to-end over physical **ESP32 BLE ↔ UART2** in `apps/web2`.
