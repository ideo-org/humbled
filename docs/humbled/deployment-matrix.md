# Humbled Deployment & Runtime Matrix (v0.7)

**Version:** 0.7.0  
**Matrix Scope:** Supported host platforms, web UI clients, OpenSSH IPC transports, and authoritative backends.

---

## 1. Host Platforms & OpenSSH Agent Transports

| Host OS | OpenSSH Client | Agent IPC Transport | Startup Entrypoint | Status |
|---|---|---|---|---|
| **Windows 10 / 11 / Server 2022** | Stock `ssh.exe` / `ssh-add.exe` | Named Pipe (`\\.\pipe\humbled-ssh-agent`) + `icacls` ACL lock | `task up` / `.\tools\windows\start-humbled.ps1 -Primary` | **Verified E2E** |
| **Linux (Ubuntu / Debian)** | Stock `ssh` / `ssh-add` | Unix Domain Socket (`/tmp/humbled-ssh-agent.sock`) | `task up` / `humbled-agent --socket ...` | **CI Verified (E2E)** |
| **macOS (Apple Silicon / Intel)** | Stock `ssh` / `ssh-add` | Unix Domain Socket (`/tmp/humbled-ssh-agent.sock`) | `task up:mac` | **CI Build & Unit Tested** |

---

## 2. Client UI & Authoritative Backend Matrix

| Deployment Profile | Client UI | Static Hosting Target | Authoritative Backend | Status |
|---|---|---|---|---|
| **A: Wireless BLE GATT + Cloudflare Web App (v1.1 Primary)** | `apps/web2` (SvelteKit 5) | Cloudflare (`https://app.humbled.ideomind.org`) | ESP32 BLE GATT (`firmware/esp32-ble-bridge/`) -> Baochip Dabao | **Primary (Wireless)** |
| **B: Host USB Direct + Built-in Bridge** | `apps/web2` (SvelteKit 5) | `humbled-agent` (`127.0.0.1:9999`) | Physical Dabao USB Serial (`--hardware`) | **Supported (macOS / Linux)** |
| **C: In-Browser Evaluation Sandbox (WASM)** | `apps/web2` (SvelteKit 5) | Cloudflare (`https://app.humbled.ideomind.org`) | Rust `crates/wasm-enclave` (Browser RAM) | **Sandbox / Eval** |
| **D: Simulated ESP32 BLE Bridge** | `apps/web2` (SvelteKit 5) | Local / Vite Preview | `sim/esp32/runner.py` -> `humbled-signer` (`127.0.0.1:44555`) | **CI Verified** |
| **E: Legacy Web UI (Test Harness)** | `apps/web` (Vanilla JS) | Coordinator (`apps/web/server.py`) | Hosted Signer (`127.0.0.1:44555`) | Legacy E2E Harness |

---

## 3. Security Invariants Preserved Across All Profiles

1. **Zero Private Key Export:** No deployment target ever places signing keys on client disk or inside browsers.
2. **Strict Port 9999 UI Coordination:** All local desktop flows standardize on `http://127.0.0.1:9999/` with automatic default-browser launch.
3. **Fail-Closed Without Exception:** Backend outage, challenge rejection, timeout, or tamper lockdown returns `SSH_AGENT_FAILURE` / HTTP `502`, never falling back to local keys.
4. **Bounded Framing:** Payloads are strictly bounded to `65,536` bytes (`HMBL` v1) and `256 KB` (OpenSSH agent frames).
