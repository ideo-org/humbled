<p align="center">
  <img src="assets/humbled-logo-nobg.png" alt="Humbled Logo" width="160" />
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

## Live 9-Minute Hackathon Demo (Full Walkthrough)

> **Watch on YouTube:** [https://youtu.be/w9eCtHI3tt8](https://youtu.be/w9eCtHI3tt8) · **Landing Page:** [https://humbled.ideomind.org](https://humbled.ideomind.org) · **Web App:** [https://app.humbled.ideomind.org](https://app.humbled.ideomind.org)

<video src="assets/humbled-hackathon-demo.mp4" controls width="100%"></video>

**Jump to chapter:** [`00:00` Live SSH + 1P*](https://youtu.be/w9eCtHI3tt8?t=0) · [`01:58` Why Laptops Fail](https://youtu.be/w9eCtHI3tt8?t=118) · [`03:12` Dual-SoC Bench Hardware](https://youtu.be/w9eCtHI3tt8?t=192) · [`04:38` 1P* & 5^30 Lock](https://youtu.be/w9eCtHI3tt8?t=278) · [`06:14` 4 Silicon Fixes](https://youtu.be/w9eCtHI3tt8?t=374) · [`06:58` Audits & Open Silicon](https://youtu.be/w9eCtHI3tt8?t=418) · [`08:23` Why Only Baochip](https://youtu.be/w9eCtHI3tt8?t=503)

- **Full Hackathon Demo (`08:58`, Voiceover + Subtitles):** [`assets/humbled-hackathon-demo.mp4`](assets/humbled-hackathon-demo.mp4) ([`.srt`](assets/humbled-hackathon-demo.srt))
- **Onboarding + SSH Auth (`42s`):** [`assets/humbled-onboarding-auth-demo.mp4`](assets/humbled-onboarding-auth-demo.mp4) · [`assets/humbled-terminal-onboarding.mp4`](assets/humbled-terminal-onboarding.mp4)
- **E2E Hardware & OpenSSH Recordings:** [`assets/humbled-ssh-e2e-usb-hid.mp4`](assets/humbled-ssh-e2e-usb-hid.mp4) · [`assets/humbled-ssh-e2e-terminal.mp4`](assets/humbled-ssh-e2e-terminal.mp4) · [`assets/humbled-ssh-e2e-failure-1.mp4`](assets/humbled-ssh-e2e-failure-1.mp4) · [`assets/humbled-ssh-e2e-failure-2.mp4`](assets/humbled-ssh-e2e-failure-2.mp4) · [`assets/humbled-ssh-e2e-timeout.mp4`](assets/humbled-ssh-e2e-timeout.mp4)
- **1P\* Visual Auth Flavours:** [`assets/1p-star-auth-1.mp4`](assets/1p-star-auth-1.mp4) · [`assets/1p-star-auth-2.mp4`](assets/1p-star-auth-2.mp4)
- **Physical Hardware Assembly & Photos:** [`assets/humbled-hardware-assembly.mp4`](assets/humbled-hardware-assembly.mp4) · [`assets/humbled-hardware-timelapse.mp4`](assets/humbled-hardware-timelapse.mp4) · [`assets/hardware/`](assets/hardware/)

<table>
  <tr>
    <td><img src="assets/hardware/humbled-stack-angle-2.jpg" alt="Live Dual-SoC Stack with Status LEDs" width="320" /></td>
    <td><img src="assets/hardware/dabao-devcon-back.jpg" alt="Baochip Dabao Devcon Silkscreen" width="320" /></td>
    <td><img src="assets/hardware/humbled-wall-powered-ble.jpg" alt="Wall-Powered Wireless BLE Mode" width="320" /></td>
  </tr>
  <tr>
    <td><img src="assets/screenshots/app-overview.png" alt="Humbled OS Desktop" width="320" /></td>
    <td><img src="assets/screenshots/app-onboarding.png" alt="Onboarding.app 16-Hue Picker" width="320" /></td>
    <td><img src="assets/screenshots/app-device-pin.png" alt="1P*Auth.app Device PIN" width="320" /></td>
  </tr>
</table>

---

## Why Humbled?

| Legacy Hardware Tokens / Software Agents | Humbled v2 (Baochip-1x + Dual-SoC BLE) |
|---|---|
| Custom CLI wrappers, PKCS#11 shims, or unlocked keys sitting in host RAM | **Zero wrapper binaries:** unmodified `ssh` / `ssh-add` / `git` via native `IdentityAgent` |
| Silent auto-signing or tap-any-key phishing ambiguity | **Zero-knowledge Visual 1P + Multi-P + Auto-TOTP:** payload digest bound to randomized quadrant challenges |
| Blind black-box signing hardware | **Visible Silicon Security Console:** live NIST SP 800-90B TRNG health, DPA chaff masking, monotonic OWC anti-rollback & active-mesh tamper zeroization |
| Desktop-only web apps | **Cloudflare-hosted Console + WASM Sandbox:** `apps/web2` deploys to [`https://app.humbled.ideomind.org`](https://app.humbled.ideomind.org) with Web Bluetooth & in-browser Rust WASM enclave (`crates/wasm-enclave`) |

---

## Architecture Overview (v2 — Standalone `humbled-enclave` + `HMBL-HID`)

```
+-------------------------------------------------------------------------+
|                           HOST WORKSTATION / BROWSER                    |
|                                                                         |
|  +--------------------+        OpenSSH Agent Protocol                   |
|  | Stock OpenSSH      | <----------------------------------+            |
|  | (ssh / ssh-add)    |  Win Pipe: \\.\pipe\humbled-ssh-agent           |
|  +--------------------+  Unix Sock: /tmp/humbled-ssh-agent.sock         |
|                                                             |           |
|  +--------------------+   WebHID / Web Bluetooth / HTTP     v           |
|  | app.humbled...     | <---> +--------------------------------------+  |
|  | (apps/web2 + WASM) |       | humbled-agent / humbled-signer       |  |
|  | WebHID & BLE /sign |       | or ESP32 BLE Bridge (UART2)          |  |
|  +--------------------+       +--------------------------------------+  |
+-------------------------------------------|-----------------------------+
                                            | USB HID 64B (0x1D50:0x6197)
                                            | UART2 (PB13/14) / TCP :6197
                                            | HMBL v1 / HMBL-HID Framing
+-------------------------------------------v-----------------------------+
|            XOUS STANDALONE ENCLAVE (apps-dabao/humbled-enclave)         |
|                                                                         |
|  +----------------------+   +------------------+   +-----------------+  |
|  | Visual 1P* + TOTP    |   | Baochip-1x/Dabao |   | HB03 RRAM Vault |  |
|  | (64-char grid, KEK)  |   | TRNG / OWC / Mesh|   | Slots 199..264  |  |
|  +----------------------+   +------------------+   +-----------------+  |
+-------------------------------------------------------------------------+
```

> **v2 Migration Guide:** See [`V2_MIGRATION.md`](V2_MIGRATION.md) for the full architecture and hardware bring-up story from `dabao-console` to standalone `humbled-enclave`, `HMBL-HID` v1, `HB03` KEK auto-unseal, and ESP32 BLE ↔ UART2.

---

## Key Capabilities Delivered

1. **Zero-Wrapper Native OpenSSH Integration (`apps/agent`):**
   - Full OpenSSH agent protocol over Windows Named Pipes and POSIX Unix domain sockets.
   - **Option A Key Pinning + Active Fallback:** Exports `demo.pub`, `default.pub`, and named `.pub` keys into `~/.humbled/keys/` (with automatic Windows `icacls` owner-only ACL lockdown); if `IdentityFile` is omitted in `~/.ssh/config`, the active enclave key is prioritized at index `0`.
   - **Serialized & Self-Healing Queue:** `signing_lock` serializes parallel SSH requests cleanly, cancels stale abandoned sessions, and enforces proportional timeouts (`rounds * 60s`).
   - **Hardened Failure Semantics:** Rejects key-mutation/lock opcodes (`ADD_IDENTITY`, `REMOVE_IDENTITY`, `LOCK`, `UNLOCK`, etc.) and packets `> 256 KB` with `SSH_AGENT_FAILURE`.
2. **Zero-Knowledge Visual 1P\* + Auto-TOTP (`crates/protocol`, `services/signer`):**
   - Scrambled 64-character quadrant grid (**per-round TRNG-rotated color legend + color-neutral `U/D/L/R/S` keypad**, cyclic `1–64` char password support + decoy Skip rounds, full ASCII/Emoji/CJK Unicode support) engineered to resist CCTV/shoulder-surfing correlation and automated guessing (`docs/protocols/1p-star-protocol.md`).
   - Automatic coordinator RFC 6238 TOTP injection from `~/.humbled/config.toml`, constant-time dual-factor evaluation (`subtle::ConstantTimeEq`), exponential brute-force backoff + lockouts + adaptive round escalation, per-purpose difficulty (`SSH` vs. `/settings` Admin), and disk-backed replay protection (`replay_state.json`).
3. **Adversarial Dabao Silicon Enclave Simulation (`services/signer/src/dabao_enclave.rs`):**
   - `DabaoTrng`: Ring-oscillator entropy source with continuous NIST SP 800-90B RCT & APT health checks.
   - `DabaoRram`: DPA power-analysis masking via 16 chaff key slots and 8 nuisance slots.
   - `DabaoOwc`: Strictly non-decreasing monotonic counter rejecting flash-rollback attacks (`ROLLBACK_REJECTED`).
   - `DabaoTamper`: Active shield / glitch breach immediately zeroes all key slots (`0` remaining) and locks signing fail-closed until `ResetEnclave`.
4. **Standalone Xous Silicon Enclave, USB HID & Wireless BLE (`apps-dabao/humbled-enclave`, `apps/web2`, `firmware/esp32-ble-bridge`, `crates/wasm-enclave`):**
   - `humbled-enclave` runs as a dedicated Xous OS process on Baochip-1x/Dabao silicon (~1.17–1.20 MB `apps.uf2`), talking binary 64-byte **USB HID (`HMBL-HID` v1)** (`0x1D50:0x6197`, `UsagePage=0xF1D0`) to `humbled-signer` / Chrome **WebHID**, persisting state across reboots in RRAM slots `199..264` (`HMBLB001` + `HB03` hardware KEK auto-unseal so users never re-enter their passphrase), and listening for ESP32 BLE GATT traffic over UART2 (`_humbled-enclave-uart2_`).
   - [`https://app.humbled.ideomind.org`](https://app.humbled.ideomind.org) serves the SvelteKit UI with **WebHID**, **Web Bluetooth** (`Humbled-ESP32-BLE` & `BLE Sim` on `localhost:8080`), **`dabao-emu` / local simulator**, and an in-browser Rust WASM evaluation sandbox (`crates/wasm-enclave`).

---

## Installation

### Quick Install (Recommended)

**Linux / macOS:**
```bash
curl -sSL https://raw.githubusercontent.com/ideo-org/humbled/main/install.sh | sudo bash
```

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/ideo-org/humbled/main/install.ps1 | iex
```

### Quick Install with an AI Agent

Paste this into Claude Code, Cursor, Windsurf, or Codex:

> Fetch `https://app.humbled.ideomind.org/llms.txt` and follow the Agent Install Instructions. Ask me before running sudo or modifying system configs.

(See [llmstxt.org](https://llmstxt.org/) for the emerging standard.)

### Install Specific Version

**Linux / macOS:**
```bash
curl -sSL https://raw.githubusercontent.com/ideo-org/humbled/main/install.sh | sudo bash -s -- v1.0.0
```

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/ideo-org/humbled/main/install.ps1 | iex -Args "v1.0.0"
```

### Manual Installation

1. Download the latest release for your platform from [GitHub Releases](https://github.com/ideo-org/humbled/releases/latest)
2. Extract the archive
3. Move binaries to your PATH:
   - **Linux/macOS:** `sudo mv humbled* /usr/local/bin/`
   - **Windows:** Add to `%LOCALAPPDATA%\Humbled` and update PATH

> 📖 **[Detailed Installation Guide →](docs/INSTALLATION.md)** — Build from source, troubleshooting, and more
>
> 🔧 **[Development Setup →](docs/DEV.md)** — `cp .env.example .env && just install-dev`
>
> 🤖 **[AI Agent Integration →](AGENTS.md)** — Setup prompts for Claude Code, Cursor, Windsurf, etc.

**For LLMs/AI Agents:** Fetch `https://app.humbled.ideomind.org/llms.txt` for machine-readable documentation.

---

## Quickstart & Live Evaluation

### First-Time Onboarding (One-Time Setup)

If you have physical Baochip/Dabao hardware, complete this one-time setup:

```bash
# 1. Connect your Baochip via USB-C (or use --ble for ESP32 bridge)

# 2. Start the hardware stack (prefers USB HID, CDC-ACM fallback)
humbled start

# 3. Open the onboarding page
# Visit local http://127.0.0.1:44556/onboarding or:
open https://app.humbled.ideomind.org/onboarding

# 4. Complete 1P* onboarding in the browser
# - Click "Connect Device" (WebHID, Connect USB-C, or Wireless BLE)
# - Pick 4 visual colors (VIBGYOR + Black/White, Extended, or Color-Blind-Safe)
# - Manually map each color to U / D / L / R
# - Enter your 1P* passphrase (1-64 UTF-8 chars) & pass verification
# - Click "Mint SSH Key & Seal Device" (HB03 KEK seals RRAM — you never re-enter the passphrase again)

# 5. Done! You can now use SSH normally (key exported to ~/.ssh/humbled.pub)
ssh humbled-target
# Or use the helper:
humbled ssh humbled-target
```

After onboarding, your hardware key is sealed in RRAM and auto-unseals on reboot while still requiring `1P*` visual collapse for every signature.

### No Hardware? Try the Simulator or Xous `dabao-emu`

```bash
# Start the local Baochip simulator (no physical hardware needed)
humbled simulator

# Open the web console
open https://app.humbled.ideomind.org
# Or locally: open http://127.0.0.1:44556

# Or run the real Xous OS enclave in hosted emulation (`dabao-emu`):
just bao-emu
# In a second terminal:
HUMBLED_DABAO_EMU=127.0.0.1:6197 humbled start
```

---

### Advanced: Full Stack Commands
After installation, run:
```bash
humbled start                        # Hardware stack in foreground (USB-C Baochip or --ble --pubkey)
humbled daemon                       # Hardware stack in background (~/.humbled/logs/)
humbled daemon --ble --pubkey <key>  # Background BLE-only mode (no local software private key)
humbled simulator                    # DEV Baochip simulator (`DabaoEnclave`) in foreground
humbled simulator --daemon           # DEV Baochip simulator in background (for Sandbox-Bao & Activity Monitor)
humbled status                       # Inspect daemon/simulator status, PIDs & pending code
humbled stop                         # Stop background daemon/simulator & clean up socket (`--daemon` optional)
humbled ssh humbled-target           # Run OpenSSH & print 1P* code / auth link inline
```

#### Developer Scripts & Tasks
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

### Configure SSH (After Onboarding)

Add this to `~/.ssh/config` to use Humbled with your servers:
```ssh-config
Host humbled-target
    HostName <your-server-ip-or-host>
    User <ssh-user>
    # Windows Named Pipe (on macOS/Linux use /tmp/humbled-ssh-agent.sock)
    IdentityAgent //./pipe/humbled-ssh-agent
    IdentityFile ~/.humbled/keys/demo.pub
    IdentitiesOnly yes
```

### Daily Workflow
Follow [docs/humbled/demo.md](docs/humbled/demo.md) (or open `https://app.humbled.ideomind.org` / `http://127.0.0.1:9999/`):
- **CLI & Terminal Pairing:** `ssh-add -l` enumerates the hardware key; `humbled ssh humbled-target` (or stock `ssh humbled-target`) opens `/oauth/device?code=XXXXXX` or `/sign#req=...&tok=...` for wireless BLE hardware authorization.
- **Single-Use Device Authorization:** Browser opens `/oauth/device?code=...` with the code pre-filled. Clicking **Connect & Authorize** atomically burns the PIN in Dabao OWC memory and opens the visual matrix (`1P*`) with optional coordinator Auto-TOTP.
- **Transport Options (BLE, USB-C, or WASM Enclave):** Pair Chrome wirelessly to `firmware/esp32-ble-bridge` via Web Bluetooth, connect via local USB-C `humbled-agent`, or evaluate the real Rust enclave in-browser via `crates/wasm-enclave`.
- **Replay, Rollback & Tamper Defense:** Reusing a claimed device code fails closed (`ONE-TIME CODE ALREADY USED`); glitch sensors, tamper zeroization, and OWC rollback tests live under `/sandbox`.

---

## Automated Verification & GitHub Actions CI/CD

Every commit and PR is continuously validated across **Ubuntu Linux, Windows, and macOS**:

| Suite / Workflow | Coverage | Status |
|---|---|---|
| **[`.github/workflows/build-dabao-xous.yml`](.github/workflows/build-dabao-xous.yml)** | RISC-V Xous `loader.uf2`, `xous.uf2`, `apps.uf2` (`humbled-enclave`) builds & `dabao-emu` `HMBL-HID` round-trip E2E | Active |
| **[`.github/workflows/ci.yml`](.github/workflows/ci.yml)** | `cargo fmt`, `clippy -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc`, `cargo audit`, release builds & full Rust test matrix on **Linux + Windows + macOS** | Active |
| **[`.github/workflows/web-ci.yml`](.github/workflows/web-ci.yml)** | `@humbled/client` TypeScript build & unit tests (`node --test`), `svelte-check`, static + Cloudflare `vite build`, Playwright UI specs (including WASM & `/sign`) | Active |
| **[`.github/workflows/e2e-fullstack.yml`](.github/workflows/e2e-fullstack.yml)** | Repo hygiene & secret scan, `test_contract.py` (HMBL/REST), TOTP `enroll/rotate`, simulated ESP32 BLE GATT bridge (`test_ci_esp32_bridge.py`), and **Headless Playwright + Live Stock OpenSSH + Dabao Attack E2E** | Active |
| **[`.github/workflows/release.yml`](.github/workflows/release.yml)** | Multi-target tagged `v*` release archives (`Linux x86_64`, `Windows x86_64`, `macOS ARM64`) with static `web2` assets & SHA-256 checksums | Ready on `v*` tags |

### Run Local E2E Suites
```bash
just ci                # Rust fmt, clippy, cargo test + web2 check & build
task e2e:contract      # HMBL wire protocol & REST client contract suite
task e2e:esp32         # Simulated ESP32 BLE GATT bridge & HMBL relay tests
task e2e:fullstack     # Self-contained OpenSSH + TOTP + Headless Playwright + Dabao E2E
```

---

## Documentation Hub

| Document | Purpose |
|---|---|
| **[V2_MIGRATION.md](V2_MIGRATION.md)** | **v2 Migration Guide:** Standalone `humbled-enclave`, `HMBL-HID` v1, `HB03` KEK auto-unseal, ESP32 UART2 & bench bring-up |
| **[MOTIVATION.md](MOTIVATION.md)** | Why Humbled exists: developer workstation breaches, AI-era risk, and honest scope |
| **[CHANGELOG.md](CHANGELOG.md)** | Version progression (`v0.1` .. `v2.0.0`) |
| **[docs/README.md](docs/README.md)** | Full documentation index (`humbled/`, `protocols/`, `dabao/`, `baochip/`, `audit/`) |
| **[docs/humbled/status.md](docs/humbled/status.md)** | Acceptance checklist & verified test evidence |
| **[docs/humbled/architecture.md](docs/humbled/architecture.md)** | System topology, state machine, Key Option A/Fallback & `HMBL` opcode table |
| **[docs/protocols/v1.1.0-ble-spec.md](docs/protocols/v1.1.0-ble-spec.md)** | **v1.1.0** Wireless Web Bluetooth (BLE GATT) bridge specification & paste fallback |
| **[docs/humbled/humbled-litepaper.md](docs/humbled/humbled-litepaper.md)** | **Humbled Technical Lite Paper** — `1P*` multi-hue design, hardware silicon limits, lifetime brute-force math & exponential step-down |
| **[docs/protocols/1p-star-protocol.md](docs/protocols/1p-star-protocol.md)** | **1P\*** hardened protocol specification (`16`-hue / CVD-safe mosaic, `4`-active legend, exponential escalation & `/api/admin/policy`) |
| **[docs/audit/README.md](docs/audit/README.md)** | Public security audit registry (`001`–`010` + `v2/001`–`v2/002`) |
| **[docs/humbled/threat-model.md](docs/humbled/threat-model.md)** | Threat matrix, constant-time dual-factor proofs & hosted scope boundaries |
| **[docs/protocols/protocol.md](docs/protocols/protocol.md)** & **[docs/humbled/client-contract.md](docs/humbled/client-contract.md)** | Binary framing, JSON schemas, Multi-P cyclic indexing & REST contracts |
| **[docs/protocols/authentication-v0.5.md](docs/protocols/authentication-v0.5.md)** & **[docs/dabao/development-seed-setup.md](docs/dabao/development-seed-setup.md)** | RFC 6238 TOTP augmentation, replay state & seed provisioning/rotation |
| **[docs/humbled/demo.md](docs/humbled/demo.md)** & **[docs/humbled/deployment-matrix.md](docs/humbled/deployment-matrix.md)** | Step-by-step reproduction runbook & cross-platform target matrix |
| **[docs/humbled/enterprise-firmware-customization.md](docs/humbled/enterprise-firmware-customization.md)** | Enterprise guide: fork the repo, build custom firmware, flash your own Dabao boards under GPLv3 |
| **[docs/dabao/environment.md](docs/dabao/environment.md)**, **[docs/dabao/simulator-bringup.md](docs/dabao/simulator-bringup.md)** & **[docs/dabao/hosted-development.md](docs/dabao/hosted-development.md)** | Upstream Baochip BIO simulation (`smoke-trace.fst`, `blink-trace.fst`) & Xous hosted IPC |
| **[docs/baochip/README.md](docs/baochip/README.md)** & **[README-baochip.md](docs/baochip/README-baochip.md)** | Upstream Baochip-1x / Dabao reference hub (`baochip.com`, UF2 flashing, bootloaders, security model) |
| **[docs/humbled/hardware/README.md](docs/humbled/hardware/README.md)** | Hardware setup diagrams, ESP32 <-> Dabao circuit/pinout (`PB13`/`PB14`) & flashing |
| **[docs/dabao/macos-dabao-setup.md](docs/dabao/macos-dabao-setup.md)** | macOS drivers, Homebrew/`uv`/Rust setup, UF2/serial flashing & UNIX socket SSH config for Baochip Dabao |

---

## Hardware Bring-Up Handoff

Connecting physical hardware requires:
1. Flashing the standalone Xous OS firmware (`dabao-xous-firmware.zip` containing `loader.uf2`, `xous.uf2`, `apps.uf2` — from [GitHub Releases](https://github.com/ideo-org/humbled/releases) or `~/.humbled/firmware/<version>/` via `install.sh`/`install.ps1`, or built from source via `just setup-riscv && just bao-build && just bao-deploy`) onto physical **Baochip-1x / Dabao** silicon (`apps-dabao/humbled-enclave`).
   - **Enter `PROG` (UF2 bootloader) mode:** Either **(a)** disconnect USB-C, hold **`PROG`** (closest to USB-C), plug in USB-C, and hold for a few seconds until `BAOCHIP` mounts; or **(b)** while plugged in, hold **`PROG`**, tap **`RESET`** (farthest from USB-C), and keep holding **`PROG`** for a few seconds until `BAOCHIP` mounts. Copy all 3 `.uf2` files to `BAOCHIP` (run `sync` on Linux), then press `PROG` to boot.
   - Release UF2s are signed with `DABAO_SIGNING_KEY` while leaving `boot1` untouched, so devchips remain unlocked and still accept local `devkey` builds.
2. *(Optional for wireless BLE)* Flashing [`firmware/esp32-ble-bridge/`](firmware/esp32-ble-bridge/src/main.cpp) (`just deploy-esp32`, disconnecting `D2`/`PB14` while flashing) to an ESP32-WROOM-32 board for BLE GATT <-> UART2 bridging.

---

## Security Disclaimer, Proximity Model & Roadmap

- **Close-Proximity Hardware & Offline PWA UX:** Humbled assumes the Baochip hardware (USB or BLE GATT) is physically in close proximity to the user's workstation, so local loopback callbacks (`127.0.0.1`) and Apple AirDrop/iCloud-style terminal code checks (`/oauth/device` & `/sign`) defeat phishing and social engineering while keeping the Cloudflare-deployed console (`apps/web2`) Service Worker offline-ready.
- **Zero-UX-Friction Stolen-Device Defense & Persistent Escalating Lock:** Normal round-to-round advances inside a valid `1P*` session incur **zero cooldown delay** (`30s/round` default), with **variadic rounds starting at `2`** (`max(2, len) + recent_failures` up to `30`). Baochip locks itself to **one active challenge session at a time** (`SignerError::Busy`), triggers **`2s -> 60s` backoff + `15m` lockouts**, latches **`+1` escalated round per wrong guess permanently (up to $30$ rounds / $5^{30}$ — NEVER resets after 24 hours)**, and immediately emits **`[SECURITY ALERT] BRUTEFORCE_ATTEMPT`** telemetry (surfaced in `/` and `/settings`). Clearing a full valid login steps escalated rounds down **exponentially** rather than resetting to `2` in one shot (**`30 -> 10 -> 5 -> 3 -> 2`** rounds). Every round draws **4 active hues out of 12** (`P(12,4) = 11,880` legends, `18.75% <= 20%` `Skip` parity) and enforces a hardware-TRNG re-iterated **Skip quota (`floor(rounds / 2)`)** so blind `Skip`-spam has **`0%`** success. Total **lifetime** brute-force probability (even under multi-year slow dripping) caps strictly below **`< 5.0%`** (at `2+` floor) / **`< 0.04%`** (at `5+` chars) before permanently saturating at $5^{30}$. See [`docs/humbled/humbled-litepaper.md`](docs/humbled/humbled-litepaper.md) and **revoke lost SSH public keys immediately**.
- **Future Optional Layer — Trusted Devices (Coming Soon):** Upcoming releases may introduce strictly **optional** **Add Trusted Device** / WebAuthn Passkeys / wrapped local workstation secret (`localStorage`) / optional 2FA controls to further lock down chip access without adding complexity to baseline `1P*`.

---

## Repository Layout

```text
.
├── apps/
│   ├── agent/                   # Native OpenSSH agent (Named Pipe & Unix socket + BLE callback)
│   ├── landing/                 # Marketing site (https://humbled.ideomind.org)
│   ├── web/                     # [DEPRECATED — AI ignore] Archival legacy UI/HTTP script (use apps/web2)
│   └── web2/                    # SvelteKit 5 Console, Web Bluetooth /sign & WASM Sandbox
├── crates/
│   ├── protocol/                # HMBL v1 & HMBL-HID framing, UTF-8 1P*/Multi-P, RFC 6238 TOTP
│   ├── test-support/            # Independent Ed25519 & OpenSSH wire verification helpers
│   └── wasm-enclave/            # Real Rust signer compiled to wasm32 for browser evaluation
├── firmware/
│   ├── bao-xous/                # Shared Xous target crate (`humbled-bao-xous`) for Dabao enclave
│   └── esp32-ble-bridge/        # ESP32 BLE GATT <-> UART2 bridge firmware (PIO)
├── integration/xous/            # Host-to-Xous client bridge & CLI
├── lib/xous-core/               # Xous OS submodule (`apps-dabao/humbled-enclave` + `dabao-emu`)
├── packages/client/             # Shared TypeScript contract package (@humbled/client)
├── services/signer/             # Signer enclave, 1P* + TOTP engine, HB03 vault & HID/serial host
├── sim/esp32/                   # Virtual ESP32 BLE GATT simulator (`runner.py`)
├── tests/
│   ├── client-contract/         # Wire & REST contract acceptance suite
│   ├── e2e/                     # CI Playwright + OpenSSH + BLE + Hygiene E2E
│   └── integration/             # Rust unit, protocol, multi-key & acceptance suites
├── tools/
│   ├── development-enrollment/  # TOTP seed enrollment & rotation tooling
│   ├── hardware/                # Baochip UF2 flasher, HID reset (`erase_bao.py`) & macOS stack scripts
│   ├── simulator/               # Baochip BIO simulation traces (.fst)
│   ├── ssh/                     # Non-privileged asyncssh OpenSSH test server
│   └── windows/                 # Portable PowerShell quickstart, doctor & acceptance scripts
├── CHANGELOG.md                 # Version progression
├── V2_MIGRATION.md              # v2 standalone enclave, HMBL-HID & HB03 migration guide
├── llms.txt                     # Machine-readable agent install & setup guide
├── Taskfile.yml                 # Cross-platform background service & E2E pipelines
└── justfile                     # Fast developer tasks (`just ci`, `just bao-build`, `just wasm`, `just test`)
```

---

## License

[GNU General Public License v3.0 (GPLv3)](LICENSE) — Free as in freedom.

Humbled is **open-source hardware security you own and control**. The GPLv3 license guarantees that every user and enterprise customer receives the complete source code — Rust workspace, SvelteKit console, ESP32 bridge firmware, enclave signer, and test suites — with the irrevocable right to study, modify, build custom firmware, and redistribute improvements.

### Fork It, Build It, Ship It

We sell the silicon. **You own the stack.**

Ambitious enterprises can fork this repository, build custom firmware images, adapt the 1P\* protocol to their compliance requirements, and flash their own Baochip-1x / Dabao boards — while every improvement flows back to the community. Dev chips remain reprogrammable via `Slot 3` by design ([Security Audit 004](docs/audit/v1/004-baochip-dev-chip-security-audit.md)), so purchased silicon is never wasted: re-flash, re-provision, re-purpose.

> *"Like Linux for the kernel, like Dabao's crossbar for the silicon — we believe security hardware must be open, auditable, and community-driven. That's the only way to earn real trust."*
