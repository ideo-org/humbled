<p align="center">
  <img src="docs/humbled-logo-nobg.png" alt="Humbled Logo" width="160" />
</p>

# Humbled — Hardware-Enforced SSH Authentication

> *"Your laptop can ask. The chip decides."*
>
> *"Make stealing a key from a developer's laptop stop being enough."* — **[Why Humbled exists (`MOTIVATION.md`)](MOTIVATION.md)**

[![CI - Rust Backend](https://github.com/ideo-org/humbled/actions/workflows/ci.yml/badge.svg)](https://github.com/ideo-org/humbled/actions/workflows/ci.yml)
[![CI - Frontend & Contract](https://github.com/ideo-org/humbled/actions/workflows/web-ci.yml/badge.svg)](https://github.com/ideo-org/humbled/actions/workflows/web-ci.yml)
[![CI - Full-Stack E2E & Sim](https://github.com/ideo-org/humbled/actions/workflows/e2e-fullstack.yml/badge.svg)](https://github.com/ideo-org/humbled/actions/workflows/e2e-fullstack.yml)

**Ordinary OpenSSH in the terminal. Verifiable hardware-enforced human consent in the enclave.**

Humbled protects developer SSH credentials so compromised host processes, background scripts, or malware **never see private keys and never obtain silent signatures**. Stock OpenSSH (`ssh`, `ssh.exe`, `ssh-add`, `git`) talks natively over OS IPC (`\\.\pipe\humbled-ssh-agent` on Windows, Unix domain socket on macOS/Linux) to an isolated enclave signer (`humbled-signer`) that only releases single-use Ed25519 signatures after explicit visual-plus-TOTP human authorization.

---

## Why Humbled?

| Legacy Hardware Tokens / Software Agents | Humbled v0.7 |
|---|---|
| Custom CLI wrappers, PKCS#11 shims, or unlocked keys sitting in host RAM | **Zero wrapper binaries:** unmodified `ssh` / `ssh-add` / `git` via native `IdentityAgent` |
| Silent auto-signing or tap-any-key phishing ambiguity | **Zero-knowledge Visual 1P + Multi-P + Auto-TOTP:** payload digest bound to randomized quadrant challenges |
| Blind black-box signing hardware | **Visible Silicon Security Console:** live NIST SP 800-90B TRNG health, DPA chaff masking, monotonic OWC anti-rollback & active-mesh tamper zeroization |
| Desktop-only web apps | **Embedded-first static UI:** `apps/web2` builds to `434 KB` (`27.65%` of a `1.5 MB` ESP32 SPIFFS flash partition) |

---

## Architecture Overview (v0.7)

```
+-------------------------------------------------------------------------+
|                           HOST WORKSTATION                              |
|                                                                         |
|  +--------------------+        OpenSSH Agent Protocol                   |
|  | Stock OpenSSH      | <----------------------------------+            |
|  | (ssh / ssh-add)    |  Win Pipe: \\.\pipe\humbled-ssh-agent           |
|  +--------------------+  Unix Sock: /tmp/humbled-ssh-agent.sock         |
|                                                             |           |
|  +--------------------+   HTTP (http://127.0.0.1:9999)      v           |
|  | Visual Challenge   | <---> +--------------------------------------+  |
|  | & Silicon Console  |       | humbled-agent + Coordinator / ESP32  |  |
|  | (apps/web2)        |       | (Mutex queue, ACL lock, auto-TOTP)   |  |
|  +--------------------+       +--------------------------------------+  |
+-------------------------------------------|-----------------------------+
                                            | Loopback TCP (127.0.0.1:44555)
                                            | HMBL v1 Binary Framing (0x00–0x16)
+-------------------------------------------v-----------------------------+
|                   XOUS ENCLAVE / DABAO SIGNER MICROKERNEL               |
|                                                                         |
|  +----------------------+   +------------------+   +-----------------+  |
|  | Visual + TOTP Engine |   | Dabao Silicon    |   | Retained Keys   |  |
|  | (UTF-8 64-char grid) |   | TRNG / OWC / Mesh|   | (Never Exported)|  |
|  +----------------------+   +------------------+   +-----------------+  |
+-------------------------------------------------------------------------+
```

---

## Key Capabilities Delivered

1. **Zero-Wrapper Native OpenSSH Integration (`apps/agent`):**
   - Full OpenSSH agent protocol over Windows Named Pipes and POSIX Unix domain sockets.
   - **Option A Key Pinning + Active Fallback:** Exports `demo.pub`, `default.pub`, and named `.pub` keys into `~/.humbled/keys/` (with automatic Windows `icacls` owner-only ACL lockdown); if `IdentityFile` is omitted in `~/.ssh/config`, the active enclave key is prioritized at index `0`.
   - **Serialized & Self-Healing Queue:** `signing_lock` serializes parallel SSH requests cleanly, cancels stale abandoned sessions, and enforces proportional timeouts (`rounds * 60s`).
   - **Hardened Failure Semantics:** Rejects key-mutation/lock opcodes (`ADD_IDENTITY`, `REMOVE_IDENTITY`, `LOCK`, `UNLOCK`, etc.) and packets `> 256 KB` with `SSH_AGENT_FAILURE`.
2. **Zero-Knowledge Visual 1P\* + Auto-TOTP (`crates/protocol`, `services/signer`):**
   - Scrambled 64-character quadrant grid (**per-round TRNG-rotated color legend + color-neutral `U/D/L/R/S` keypad**, cyclic `1–64` char password support + decoy Skip rounds, full ASCII/Emoji/CJK Unicode support) engineered to resist CCTV/shoulder-surfing correlation and automated guessing (`docs/1p-star-protocol.md`).
   - Automatic coordinator RFC 6238 TOTP injection from `~/.humbled/config.toml`, constant-time dual-factor evaluation (`subtle::ConstantTimeEq`), exponential brute-force backoff + lockouts + adaptive round escalation, per-purpose difficulty (`SSH` vs. `/settings` Admin), and disk-backed replay protection (`replay_state.json`).
3. **Adversarial Dabao Silicon Enclave Simulation (`services/signer/src/dabao_enclave.rs`):**
   - `DabaoTrng`: Ring-oscillator entropy source with continuous NIST SP 800-90B RCT & APT health checks.
   - `DabaoRram`: DPA power-analysis masking via 16 chaff key slots and 8 nuisance slots.
   - `DabaoOwc`: Strictly non-decreasing monotonic counter rejecting flash-rollback attacks (`ROLLBACK_REJECTED`).
   - `DabaoTamper`: Active shield / glitch breach immediately zeroes all key slots (`0` remaining) and locks signing fail-closed until `ResetEnclave`.
4. **Embedded ESP32 SPIFFS Target (`apps/web2`, `firmware/esp32-web-bridge`, `sim/esp32`):**
   - Pre-rendered SvelteKit 5 + Tailwind v4 UI fits in **`434,888` bytes (`27.65%`)** of a `1.5 MB` SPIFFS flash partition with strict FR-08 `404` and `64 KB` bounds enforcement.

---

## Quickstart & 4-Act Hackathon Demo

### 1. Start the Full Stack
On Windows (PowerShell):
```powershell
powershell -ExecutionPolicy Bypass -File .\tools\windows\doctor.ps1
powershell -ExecutionPolicy Bypass -File .\tools\windows\start-humbled.ps1 -Primary -SecretChar 1
```
Cross-platform via [`Taskfile.yml`](Taskfile.yml):
```bash
task dev        # Clean, build Rust + web2, and start stack on port 9999
task status     # Inspect running processes & agent identities
task down       # Stop all services and clean state
```

### 2. Configure Stock OpenSSH (`~/.ssh/config`)
```ssh-config
Host humbled-target
    HostName <your-server-ip-or-host>
    User <ssh-user>
    # Windows Named Pipe (on macOS/Linux use /tmp/humbled-ssh-agent.sock)
    IdentityAgent //./pipe/humbled-ssh-agent
    IdentityFile ~/.humbled/keys/demo.pub
    IdentitiesOnly yes
```

### 3. Live 4-Act Hackathon Demo Flow
Follow [docs/HACKATHON_DEMO_SCRIPT_v0.7.md](docs/HACKATHON_DEMO_SCRIPT_v0.7.md) (plus UI at `http://127.0.0.1:9999/`):
- **Act 1 (Familiar CLI & Terminal PIN):** `ssh-add -l` enumerates the hardware key; `humbled ssh humbled-target` (or stock `ssh humbled-target`) requests signing and prints a **single-use 6-digit PIN** + `/oauth/device?code=XXXXXX` link inline.
- **Act 2 (Explicit Click-to-Burn Authorization):** Browser opens `http://127.0.0.1:9999/oauth/device?code=...` with the code pre-filled. Clicking **Connect & Authorize** atomically burns the PIN in Dabao OWC memory and opens the visual matrix (`Yellow=Up`, `Green=Down`, `Blue=Right`, `Red=Left`) with optional coordinator Auto-TOTP.
- **Act 3 (Hybrid `/esp32` + `/usb` or Strict USB Direct Only):** By default both `/usb` (direct MacBook/Linux USB-C CDC-ACM serial to Dabao — zero ESP32 LCD hardware required) and `/esp32` (embedded ESP32 SPIFFS bridge) are enabled; pass `--transport usb` or switch in `/settings` to disable `/esp32` and lock down purely to physical USB serial.
- **Act 4 (Replay, Rollback & Tamper Defense):** Reusing a claimed device code fails closed (`ONE-TIME CODE ALREADY USED`); glitch sensors, tamper zeroization, and OWC rollback tests live under `/sandbox`.

---

## Automated Verification & GitHub Actions CI/CD

Every commit and PR is continuously validated across **Ubuntu Linux, Windows, and macOS**:

| Suite / Workflow | Coverage | Verified Result |
|---|---|---|
| **[`.github/workflows/ci.yml`](.github/workflows/ci.yml)** | `cargo fmt`, `clippy -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc`, `cargo audit`, release builds & full Rust test matrix on **Linux + Windows + macOS** | **120 / 120 Rust tests PASS** |
| **[`.github/workflows/web-ci.yml`](.github/workflows/web-ci.yml)** | `@humbled/client` TypeScript build & unit tests (`node --test`), `svelte-check`, static `vite build`, 1.5 MB SPIFFS budget gate, Playwright UI specs | **10 UI + 6 TS tests PASS** |
| **[`.github/workflows/e2e-fullstack.yml`](.github/workflows/e2e-fullstack.yml)** | Repo hygiene & secret scan, `test_contract.py` (HMBL/REST), TOTP `enroll/rotate`, ESP32 bridge simulator (`FR-08` 404 & `502`), and **Headless Playwright + Live Stock OpenSSH + Dabao Attack E2E** on **Ubuntu & Windows** | **100% PASS** (Screenshots uploaded as CI artifacts) |
| **[`.github/workflows/release.yml`](.github/workflows/release.yml)** | Multi-target tagged `v*` release archives (`Linux x86_64`, `Windows x86_64`, `macOS ARM64`) with static `web2` assets & SHA-256 checksums | Ready on `v*` tags |

### Run Local E2E Suites
```bash
just ci                # Rust fmt, clippy, cargo test + web2 check & build
task e2e:contract      # HMBL wire protocol & REST client contract suite
task e2e:esp32         # ESP32 SPIFFS packaging (<= 1.5 MB) & simulator bridge tests
task e2e:fullstack     # Self-contained OpenSSH + TOTP + Headless Playwright + Dabao E2E
```

---

## Documentation Hub

| Document | Purpose |
|---|---|
| **[MOTIVATION.md](MOTIVATION.md)** | Why Humbled exists: developer workstation breaches, AI-era risk, and honest scope |
| **[CHANGELOG.md](CHANGELOG.md)** | Version progression from `v0.1` to `v0.7` |
| **[docs/status.md](docs/status.md)** | Acceptance checklist & verified test evidence across all pre-hardware gates |
| **[docs/architecture.md](docs/architecture.md)** | System topology, state machine, Key Option A/Fallback & `HMBL` opcode table (`0x00`–`0x19`) |
| **[docs/1p-star-protocol.md](docs/1p-star-protocol.md)** | **1P\*** hardened protocol specification (rotating legend, decoy rounds, adaptive escalation & `/api/admin/policy`) |
| **[docs/audit/README.md](docs/audit/README.md)** | Public security audit registry (`95f2142` baseline) & `1P*` remediation verification |
| **[docs/threat-model.md](docs/threat-model.md)** | Threat matrix, constant-time dual-factor proofs & hosted scope boundaries |
| **[docs/protocol.md](docs/protocol.md)** & **[docs/client-contract.md](docs/client-contract.md)** | Binary framing, JSON schemas, Multi-P cyclic indexing & REST contracts |
| **[docs/authentication-v0.5.md](docs/authentication-v0.5.md)** & **[docs/development-seed-setup.md](docs/development-seed-setup.md)** | RFC 6238 TOTP augmentation, replay state & seed provisioning/rotation |
| **[docs/HACKATHON_DEMO_SCRIPT_v0.7.md](docs/HACKATHON_DEMO_SCRIPT_v0.7.md)** & **[docs/demo.md](docs/demo.md)** | Narrated 4-act demo script & step-by-step reproduction runbook |
| **[docs/release-v0.7.md](docs/release-v0.7.md)** & **[docs/deployment-matrix.md](docs/deployment-matrix.md)** | v0.7 release summary & cross-platform / embedded target matrix |
| **[docs/esp32-simulation.md](docs/esp32-simulation.md)** & **[firmware/esp32-web-bridge/](firmware/esp32-web-bridge/README.md)** | ESP32 SPIFFS flash layout, simulator & physical board flashing path |
| **[docs/enterprise-firmware-customization.md](docs/enterprise-firmware-customization.md)** | Enterprise guide: fork the repo, build custom firmware, flash your own Dabao boards under GPLv3 |
| **[docs/environment.md](docs/environment.md)**, **[docs/simulator-bringup.md](docs/simulator-bringup.md)** & **[docs/hosted-development.md](docs/hosted-development.md)** | Upstream Baochip BIO simulation (`smoke-trace.fst`, `blink-trace.fst`) & Xous hosted IPC |
| **[docs/macos-dabao-setup.md](docs/macos-dabao-setup.md)** | macOS drivers, Homebrew/`uv`/Rust setup, UF2/serial flashing & UNIX socket SSH config for Baochip Dabao |
| **[docs/Humbled v0.7 — Native SSH Agent and Live Hardware.pdf](docs/Humbled%20v0.7%20—%20Native%20SSH%20Agent%20and%20Live%20Hardware.pdf)** | Full v0.7 specification document |

---

## Pre-Hardware Status & Physical Target Handoff

All host software, enclave simulation, OpenSSH IPC, Playwright E2E, documentation, and multi-OS CI gates are closed and passing. Connecting physical hardware requires only:
1. Flashing [`firmware/esp32-web-bridge/`](firmware/esp32-web-bridge/README.md) (`idf.py build && idf.py -p <PORT> flash`) to an ESP32-WROOM-32 board.
2. Deploying the Xous signer service (`services/signer`) onto physical **Baochip-1x / Dabao** silicon.

---

## Repository Layout

```text
.
├── apps/
│   ├── agent/                   # Native OpenSSH agent (Named Pipe & Unix domain socket)
│   ├── web/                     # Coordinator HTTP/HMBL bridge (:9999 -> :44555)
│   └── web2/                    # SvelteKit 5 Live Hardware Console & Visual Challenge UI
├── crates/
│   ├── protocol/                # HMBL v1 framing (0x00–0x16), UTF-8 1P/Multi-P, RFC 6238 TOTP
│   └── test-support/            # Independent Ed25519 & OpenSSH wire verification helpers
├── firmware/esp32-web-bridge/   # ESP-IDF C firmware serving web2 from 1.5 MB SPIFFS flash
├── integration/xous/            # Host-to-Xous client bridge & CLI
├── packages/client/             # Shared TypeScript contract package (@humbled/client)
├── services/signer/             # Signer enclave, Multi-P + TOTP engine & Dabao silicon model
├── sim/esp32/                   # Desktop ESP32 SPIFFS bridge simulator & Wokwi config
├── tests/
│   ├── client-contract/         # Wire & REST contract acceptance suite
│   ├── e2e/                     # CI Playwright + OpenSSH + ESP32 + Repo hygiene & Live GCP E2E
│   └── integration/             # 120-test Rust unit, protocol, multi-key & v0.2/v0.5/v0.7 suites
├── tools/
│   ├── development-enrollment/  # TOTP seed enrollment & rotation tooling
│   ├── package-esp32-assets/    # Static asset SPIFFS packer & 1.5 MB flash budget verifier
│   ├── simulator/               # Baochip BIO simulation traces (.fst)
│   ├── ssh/                     # Non-privileged asyncssh OpenSSH test server
│   └── windows/                 # Portable PowerShell quickstart, doctor & acceptance scripts
├── CHANGELOG.md                 # Full version changelog (v0.1 -> v0.7)
├── Taskfile.yml                 # Cross-platform background service & E2E pipelines
└── justfile                     # Fast developer tasks (`just ci`, `just check`, `just test`)
```

---

## License

[GNU General Public License v3.0 (GPLv3)](LICENSE) — Free as in freedom.

Humbled is **open-source hardware security you own and control**. The GPLv3 license guarantees that every user and enterprise customer receives the complete source code — Rust workspace, SvelteKit console, ESP32 bridge firmware, enclave signer, and test suites — with the irrevocable right to study, modify, build custom firmware, and redistribute improvements.

### Fork It, Build It, Ship It

We sell the silicon. **You own the stack.**

Ambitious enterprises can fork this repository, build custom firmware images, adapt the 1P\* protocol to their compliance requirements, and flash their own Baochip-1x / Dabao boards — while every improvement flows back to the community. Dev chips remain reprogrammable via `Slot 3` by design ([Security Audit 004](docs/audit/004-baochip-dev-chip-security-audit.md)), so purchased silicon is never wasted: re-flash, re-provision, re-purpose.

> *"Like Linux for the kernel, like Dabao's crossbar for the silicon — we believe security hardware must be open, auditable, and community-driven. That's the only way to earn real trust."*
