# Changelog

All notable milestones in the development of **Humbled** (*"Your laptop can ask. The chip decides."*) are documented here, charting the full progression from host-isolated signing PoC (`v0.1`) to the v2 standalone Xous enclave (`humbled-enclave`).

---

## [v2.0.0] — Standalone `humbled-enclave`, `HMBL-HID`, `HB03` KEK Auto-Unseal & ESP32 UART2

### Added
- **Standalone Xous OS Enclave (`lib/xous-core/apps-dabao/humbled-enclave`):** Extracted the `1P*` state machine out of `dabao-console` into a dedicated swapless Xous process (`~1.17–1.20 MB` `apps.uf2`) with `hardware_key_protection = true` on `target_os = "xous"`.
- **Binary 64-Byte USB HID (`HMBL-HID` v1) & Chrome WebHID:** Added `crates/protocol/src/hid.rs`, `services/signer/src/dabao_hid.rs`, and `apps/web2/src/lib/hid/transport.ts` (`VID=0x1D50`, `PID=0x6197`, `UsagePage=0xF1D0`), plus `5 ms` multi-packet IN report pacing on Xous and `--serial auto` HID-first probing.
- **At-Rest RRAM Sealing (`HMBLB001` + `HB02` → `HB03` KEK Auto-Unseal):** Persisted enclave state across RRAM slots `199..264`; evolved from passphrase-derived `HB02` (`Opcode::UnlockVault = 28`) to **`HB03`** sealing both Ed25519 seed and `1P*` passphrase under a hardware Keystore KEK (slot `199`) so users **never** re-enter their passphrase after reboot.
- **ESP32 BLE ↔ UART2 Listener & Virtual BLE Simulator:** Added `_humbled-enclave-uart2_` listener thread in Xous for `Humbled-ESP32-BLE`, wired `sim/esp32/runner.py` (`localhost:8080`) into `ConnectDeviceModal.svelte` (`BLE Sim`), and enabled BLE onboarding (`isBleBlocked = false`).
- **Xous Hosted Emulator (`dabao-emu`) & CI:** Added TCP HID bridge (`127.0.0.1:6197`), `.humbled_dabao_emu_rram.bin` persistence shim, `just setup-riscv` / `just bao-build` / `just bao-emu` / `just bao-reset` (HID `Opcode::ResetEnclave`), and `.github/workflows/build-dabao-xous.yml`.
- **1P\* Escalation, CVD-Safe & Agent Hardening:** Added exponential failure escalation (`0 -> 1 -> 3 -> 7 -> 15 -> 28`), challenge timeout escalation, `cvd_safe` challenge filtering, VIBGYOR + Black/White onboarding palette with manual-only direction mapping, `GetPublicKey` signing fallback in `apps/agent`, and skipped exporting `~/.ssh/humbled.pub` for un-onboarded `dabao@humbled-chip` dev keys.

See [`V2_MIGRATION.md`](V2_MIGRATION.md) and [`docs/audit/v2/`](docs/audit/README.md) for complete commit-by-commit details.

---

## [v0.7.0] — Native SSH Agent, Silicon Telemetry & Full-Stack CI (Current Pre-Hardware Freeze)

### Added
- **Cross-Platform CI & GitHub Actions Expansion:**
  - Upgraded `.github/workflows/ci.yml` to run formatting, Clippy (`-D warnings`), Rustdoc (`RUSTDOCFLAGS="-D warnings"`), release binaries, `cargo audit`, and full test suites across `ubuntu-latest`, `windows-latest`, and `macos-latest`.
  - Upgraded `.github/workflows/web-ci.yml` with `@humbled/client` TypeScript contract checks & `node --test` unit suite, SvelteKit diagnostics, ESP32 1.5 MB SPIFFS flash budget verification, and Playwright UI tests.
  - Added `.github/workflows/e2e-fullstack.yml` executing headless Playwright + live stock OpenSSH + `asyncssh` + TOTP + Dabao Tamper/Rollback tests on Linux & Windows runners alongside automated secret/hygiene/Markdown-link scanning.
  - Upgraded `.github/workflows/release.yml` with Apple Silicon (`aarch64-apple-darwin`) packaging, bundled `web2` static assets, and SHA-256 checksums.
- **Playwright Live E2E Challenge Suite:**
  - `tests/e2e/test_playwright_e2e_challenge.py` (verifies live GCP SSH host `34.11.170.5` with Option A pinned key & omitted-key fallback).
  - `tests/e2e/test_ci_fullstack_e2e.py` & `tests/e2e/test_ci_esp32_bridge.py` (zero-secrets cross-platform full-stack and ESP32 simulator suites).
- **Dabao Hardware Silicon Enclave Simulation (`services/signer/src/dabao_enclave.rs`):**
  - `DabaoTrng` ring-oscillator entropy pool with continuous NIST SP 800-90B RCT/APT health checks.
  - `DabaoRram` DPA side-channel masking via 16 chaff key slots and 8 nuisance slots.
  - `DabaoOwc` monotonic counter anti-rollback enforcement and `DabaoTamper` active shield zeroization + enclave reset (`Opcode::GetDabaoTelemetry` .. `Opcode::SimulateRollback`).
- **Live Hardware Console & Attack UI (`apps/web2`):**
  - 7-step Setup & Diagnostics Wizard, Correlated Event Timeline, Attack & Diagnostics Console, and SSH Key Manager.
- **Cross-Platform OpenSSH Agent IPC (`apps/agent`):**
  - Dual support for Windows Named Pipe (`\\.\pipe\humbled-ssh-agent`) and POSIX Unix domain sockets (`/tmp/humbled-ssh-agent.sock`).
  - Automatic active-key index-0 prioritization when `~/.ssh/config` omits `IdentityFile`, plus Option A pinned `demo.pub` / `default.pub` exports and automatic Windows `icacls` NTFS ACL lockdown.
  - Mutex-serialized signing queue, stale-session auto-healing, and direct Windows shell browser auto-launch.

### Changed & Fixed
- Enforced strict default Web UI port `http://127.0.0.1:9999` across `apps/web/server.py`, `humbled-agent`, `Taskfile.yml`, and startup scripts.
- Restored proportional base challenge timeout (`rounds * 60s`).
- Fixed `/api/diagnostics` in `apps/web/server.py` reading `trng_health_status` and detecting POSIX Unix domain socket paths (`/tmp/humbled-ssh-agent.sock`, `$SSH_AUTH_SOCK`).
- Eliminated hardcoded workspace paths across `tools/windows/*.ps1` and made `tests/client-contract/test_contract.py` cross-platform.
- Closed all v0.7 docs (`status.md`, `architecture.md`, `threat-model.md`, `deployment-matrix.md`, `demo.md`).

---

## [v0.5.0] — Automated Dual-Factor TOTP Augmentation & Multi-Key Manager

- Added RFC 6238 TOTP generator/verifier (`crates/protocol/src/totp.rs`, `services/signer/src/authorization/`) with `[T - 1, T]` tolerance, durable `replay_state.json`, 2.0s attempt throttling, and constant-time evaluation.
- Added bounded administrative sessions (`BeginAdminSession`, `ValidateAdminSession`, `AdminLogout`) strictly isolated from SSH signing.
- Implemented on-chip multi-key lifecycle (`ListKeys`, `GenerateKey`, `SetActiveKey`, `DeleteKey`) with uncommitted `.env` primary seed loading (`SignerService::primary()`).
- Added Multi-P cyclic password engine and full UTF-8 / Emoji / CJK dynamic Unicode 64-character challenge domains.

---

## [v0.3.0] — SvelteKit Console, Shared Contract & ESP32 SPIFFS Simulation

- Built static SvelteKit 5 web client (`apps/web2`) fitting strictly inside ESP32 1.5 MB SPIFFS flash bounds (`tools/package-esp32-assets/package.py`).
- Added shared TypeScript contract (`@humbled/client` in `packages/client`) and wire/REST validation suite (`tests/client-contract/test_contract.py`).
- Added ESP32-WROOM-32 desktop bridge simulator (`sim/esp32/runner.py`) and hardware C firmware (`firmware/esp32-web-bridge/`).

---

## [v0.2.0] — 1P Visual Challenge Authorization & State Machine

- Extended `HMBL` v1 wire protocol with interactive challenge opcodes (`0x06`–`0x0A`) and zero-knowledge 64-character quadrant buckets.
- Implemented atomic single-use session burning, payload digest binding (`PayloadMismatch`), and automatic browser trigger in `humbled-agent`.
- Verified live OpenSSH authentication over Windows Named Pipes and remote Linux cloud target (`point-llm`).

---

## [v0.1.0] — Phase 0–6 Hardware Enclave Simulation & Core PoC

- Established Baochip BIO simulation (`tools/simulator/smoke-trace.fst`, `blink-trace.fst`) and Xous hosted microkernel bridge (`integration/xous`).
- Built pure-Rust `ed25519-dalek` signing service (`services/signer`) prohibiting private key export and integrated with native Windows OpenSSH (`ssh.exe` / `ssh-add.exe`).
