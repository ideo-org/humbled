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
| **A: Host USB Direct + Built-in Bridge (Recommended Hardware-Light)** | `apps/web2` (SvelteKit 5) | `humbled-agent --http-listen 127.0.0.1:9999 --transport usb` | Physical Dabao USB Serial (`--hardware`) | **Supported (macOS / Linux)** |
| **B: Host Coordinator (Hybrid `/usb` + `/esp32`)** | `apps/web2` (SvelteKit 5) | `humbled-agent --http-listen` or `apps/web/server.py` on `127.0.0.1:9999` | Hosted Xous / Dabao Enclave (`127.0.0.1:44555`) | **Primary (Default)** |
| **C: Simulated ESP32 Bridge** | `apps/web2` (SvelteKit 5) | `sim/esp32/runner.py` (`< 1.5 MB SPIFFS`) | Hosted Xous / Dabao Enclave (`127.0.0.1:44555`) | **CI Verified** |
| **D: Physical ESP32 Board** | `apps/web2` (SvelteKit 5) | ESP32-WROOM-32 (`firmware/esp32-web-bridge/`) | Physical Baochip-1x / Dabao Silicon | Hardware Optional |
| **E: Legacy Web UI (Deprecated)** | `apps/web` (Vanilla JS) | Coordinator (`apps/web/server.py --client web --port 9999`) | Hosted Xous / Dabao Enclave (`127.0.0.1:44555`) | Deprecated |

---

## 3. Security Invariants Preserved Across All Profiles

1. **Zero Private Key Export:** No deployment target ever places signing keys on client disk or inside browsers.
2. **Strict Port 9999 UI Coordination:** All local desktop flows standardize on `http://127.0.0.1:9999/` with automatic default-browser launch.
3. **Fail-Closed Without Exception:** Backend outage, challenge rejection, timeout, or tamper lockdown returns `SSH_AGENT_FAILURE` / HTTP `502`, never falling back to local keys.
4. **Bounded Framing:** Payloads are strictly bounded to `65,536` bytes (`HMBL` v1) and `256 KB` (OpenSSH agent frames).
