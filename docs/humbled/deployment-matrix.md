# Humbled Deployment & Runtime Matrix (v2)

**Version:** 2.0  
**Matrix Scope:** Supported host platforms, web UI clients, OpenSSH IPC transports, and authoritative backends.

---

## 1. Host Platforms & OpenSSH Agent Transports

| Host OS | OpenSSH Client | Agent IPC Transport | Startup Entrypoint | Status |
|---|---|---|---|---|
| **Windows 10 / 11 / Server 2022** | Stock `ssh.exe` / `ssh-add.exe` | Named Pipe (`\\.\pipe\humbled-ssh-agent`) + `icacls` ACL lock | `humbled start` / `task up` / `.\tools\windows\start-humbled.ps1 -Primary` | **Verified E2E** |
| **Linux (Ubuntu / Debian)** | Stock `ssh` / `ssh-add` | Unix Domain Socket (`/tmp/humbled-ssh-agent.sock`) | `humbled start` / `task up` / `humbled-agent --socket ...` | **CI Verified (E2E)** |
| **macOS (Apple Silicon / Intel)** | Stock `ssh` / `ssh-add` | Unix Domain Socket (`/tmp/humbled-ssh-agent.sock`) | `humbled start` / `just stack-up` / `task up:mac` | **Hardware & CI Verified** |

---

## 2. Client UI & Authoritative Backend Matrix

| Deployment Profile | Client UI | Static Hosting Target | Authoritative Backend | Status |
|---|---|---|---|---|
| **A: Direct USB-C HID (`HMBL-HID` v1) + `humbled-agent`** | `apps/web2` (SvelteKit 5) | `humbled-agent` (`127.0.0.1:44556` / `:9999`) or Cloudflare | Standalone Xous `humbled-enclave` on Baochip-1x/Dabao (`0x1D50:0x6197`, `HB03` KEK) | **Primary (v2 Silicon Verified)** |
| **B: Direct Browser Chrome WebHID** | `apps/web2` (`WebHidSession`) | Cloudflare (`https://app.humbled.ideomind.org`) or Local | Direct `0x1D50:0x6197` (`UsagePage=0xF1D0`) to `humbled-enclave` | **Supported (Onboarding / Direct)** |
| **C: Wireless BLE GATT + ESP32 UART2 Bridge** | `apps/web2` (SvelteKit 5) | Cloudflare (`https://app.humbled.ideomind.org`) | ESP32 BLE GATT (`firmware/esp32-ble-bridge/`) -> `_humbled-enclave-uart2_` | **Hardware Verified (Ping/Telemetry/Key)** |
| **D: Xous Hosted Emulator (`dabao-emu`)** | `apps/web2` / `humbled` | `127.0.0.1:44556` / `just bao-emu` | `usb-bao1x::main_hosted` TCP HID bridge (`127.0.0.1:6197`) -> `humbled-enclave` | **CI Verified (`build-dabao-xous.yml`)** |
| **E: Simulated ESP32 BLE Bridge (`BLE Sim`)** | `apps/web2` (`ConnectDeviceModal`) | Local / Vite Preview | `sim/esp32/runner.py` (`127.0.0.1:8080`) -> `humbled-signer` (`127.0.0.1:44555`) | **CI Verified** |
| **F: In-Browser Evaluation Sandbox (WASM)** | `apps/web2` (SvelteKit 5) | Cloudflare (`https://app.humbled.ideomind.org`) | Rust `crates/wasm-enclave` (Browser RAM) | **Sandbox / Eval** |
| **G: Legacy Web UI (Test Harness)** | `apps/web` (Vanilla JS) | Coordinator (`apps/web/server.py`) | Hosted Signer (`127.0.0.1:44555`) | Legacy E2E Harness |

---

## 3. Security Invariants Preserved Across All Profiles

1. **Zero Private Key Export & Zero Passphrase Re-Entry:** Signing keys stay in enclave silicon/memory, and `HB03` seals both seed and `1P*` secret under Keystore KEK (`slot 199`) so users never re-enter their passphrase after onboarding.
2. **Loopback UI Coordination:** `humbled start`/`simulator` serves on `http://127.0.0.1:44556` (`:44557` with `--ble`), while `task dev` / `just stack-up` serve on `http://127.0.0.1:9999/`.
3. **Fail-Closed Without Exception:** Backend outage, challenge rejection, timeout, or tamper lockdown returns `SSH_AGENT_FAILURE` / HTTP `502`, never falling back to local keys.
4. **Bounded Framing:** Payloads are strictly bounded to `65,536` bytes (`HMBL` v1 / `MAX_HID_FRAME_LEN = 65,550`) and `256 KB` (OpenSSH agent frames).
