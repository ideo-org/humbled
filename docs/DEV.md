# Development Setup Guide

Quick start for building Humbled from source, running the v2 standalone Xous enclave (`humbled-enclave`), and testing the full development stack.

> **v2 Migration Context:** Humbled v2 moves the authoritative `1P*` state machine into a standalone Xous OS process (`humbled-enclave`), communicates over binary 64-byte USB HID (`HMBL-HID` v1) + Chrome **WebHID** (with CDC-ACM and ESP32 BLE ↔ UART2 support), and seals secrets at rest in RRAM with a hardware Keystore KEK (`HB03`) for seamless boot auto-unseal. See [`V2_MIGRATION.md`](../V2_MIGRATION.md) for the full architecture and bring-up reference.

---

## Quick Start

```bash
# 1. Clone the repository (including lib/xous-core submodule if building Dabao firmware)
git clone --recurse-submodules https://github.com/ideo-org/humbled.git
cd humbled

# 2. Copy environment config
cp .env.example .env

# 3. Build and install dev binaries (`humbled`, `humbled-agent`, `humbled-signer`)
just install-dev
```

That's it! You now have `humbled`, `humbled-agent`, and `humbled-signer` installed in `~/.cargo/bin`.

---

## Prerequisites

### All Platforms

- **Rust 1.70+** — [Install via rustup](https://rustup.rs/)
- **Git** — For cloning the repository and submodules (`lib/xous-core`)
- **Just** — Command runner (`cargo install just` or see [just.systems](https://just.systems))

### Optional (Web Console, Firmware, & E2E Tooling)

- **Bun** — JS runtime & package manager for `apps/web2` ([bun.sh](https://bun.sh))
- **Python 3.9+ & `uv`** — Used by `just bao-reset`, `uf2send.py` flashing, `sim/esp32/runner.py`, and E2E tests
- **`go-task` (`task`)** — Cross-platform background stack and E2E pipeline runner ([taskfile.dev](https://taskfile.dev))
- **`wasm-pack`** — Rebuilding browser Rust WASM enclave (`just wasm`)
- **PlatformIO (`pio`)** — Building/flashing `firmware/esp32-ble-bridge` (`just deploy-esp32`)
- **RISC-V Xous Toolchain** — Installed via `just setup-riscv` for `just bao-build` / `just bao-emu`

### macOS/Linux

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install just
cargo install just

# Optional: Install Bun
curl -fsSL https://bun.sh/install | bash
```

### Windows

```powershell
# Install Rust via rustup-init.exe
winget install Rustlang.Rustup

# Install just
cargo install just

# Optional: Install Bun
powershell -c "irm bun.sh/install.ps1 | iex"
```

---

## Environment Setup

### 1. Clone & Configure

```bash
git clone --recurse-submodules https://github.com/ideo-org/humbled.git
cd humbled
cp .env.example .env
```

### 2. `.env` File

The `.env` file configures local development URLs (loaded by `just install-dev`):

```bash
# Local development override for `humbled-agent --ble` (`bun run --cwd apps/web2 dev`)
HUMBLED_APP_URL=http://localhost:5173
```

For production builds (`just install`), `.env.prod` defaults to `https://app.humbled.ideomind.org`.

### 3. Git Hooks (Optional)

```bash
just hooks   # Installs Lefthook pre-commit, post-commit submodule push, and pre-push checks
```

---

## Build & Install

### Install Dev Binaries

```bash
# Build and install into ~/.cargo/bin with dev .env
just install-dev
```

This installs:
- `humbled` — Main CLI (`start`, `daemon`, `simulator`, `stop`, `status`, `ssh`, `code`, `paste`)
- `humbled-agent` — Native OpenSSH agent + HTTP REST/UI bridge
- `humbled-signer` — Signer enclave (host USB HID / CDC-ACM relay & simulator host)

### Build Only (No Install)

```bash
# Incremental debug build
cargo build --workspace

# Optimized release build
cargo build --workspace --release
```

Binaries appear in `target/debug/` or `target/release/`.

---

## Running the Stack

### Option A: Single-Binary CLI (`humbled`)

```bash
# Start the local Baochip simulator (no physical hardware needed)
humbled simulator

# Or start physical Baochip Dabao stack (USB HID 0x1D50:0x6197 first, CDC-ACM fallback)
humbled start

# Or run hardware stack in background (~/.humbled/logs/)
humbled daemon

# Or wireless BLE-only mode (requires onboarded ~/.ssh/humbled.pub or --pubkey)
humbled start --ble
```

The CLI starts the built-in HTTP/web2 bridge on **`http://127.0.0.1:44556`** (`127.0.0.1:44557` with `--ble`).

### Option B: Full Dev Stack (`task dev` / `just stack-up`)

For running `apps/web2` on `http://127.0.0.1:9999`:

```bash
# Cross-platform via Taskfile (builds Rust + apps/web2 and starts stack on :9999)
task dev
task status
task down

# Or macOS/Linux hardware stack via justfile
just stack-up
just stack-status
just stack-down
```

### Option C: Individual Services (Hot-Reload UI)

```bash
# Terminal 1: Signer
task dev:signer

# Terminal 2: Web2 UI (Vite dev server on http://localhost:5173)
just web-dev

# Terminal 3: SSH Agent
task dev:agent
```

To rebuild the browser WASM enclave after editing `crates/wasm-enclave` or `crates/protocol`:

```bash
just wasm
```

### Option D: v2 Baochip Dabao Xous Enclave (`humbled-enclave`), `dabao-emu` & ESP32 BLE Sim

#### 1. Xous Hosted Emulator (`dabao-emu`)

Run the real `humbled-enclave` Xous application natively on your host with the TCP HID bridge on `127.0.0.1:6197`:

```bash
# One-time RISC-V + Xous toolchain setup
just setup-riscv

# Terminal 1: Boot Xous hosted emulator
just bao-emu

# Terminal 2: Connect humbled CLI (or run the HID roundtrip test)
HUMBLED_DABAO_EMU=127.0.0.1:6197 humbled start
# Or run the automated HMBL-HID roundtrip test:
HUMBLED_DABAO_EMU=127.0.0.1:6197 cargo test -p humbled-signer test_hosted_dabao_emu_hid_roundtrip -- --nocapture
```

`dabao-emu` persists `HMBLB001` RRAM state locally in `.humbled_dabao_emu_rram.bin`.

#### 2. Flash or Build Physical Baochip-1x (Dabao) Firmware

##### Entering `PROG` (UF2 Bootloader) Mode

Use either method to mount the `BAOCHIP` USB mass-storage drive:

1. **Method A (cold plug-in):** Disconnect USB-C, hold **`PROG`** (the button closest to the USB-C connector), plug in USB-C, and keep holding `PROG` for a few seconds until `BAOCHIP` appears, then release.
2. **Method B (already plugged in):** Hold **`PROG`**, press and release **`RESET`** (the button farthest from USB-C), and keep holding **`PROG`** for a few seconds until `BAOCHIP` appears, then release.

##### Option A: Flash Pre-Built Signed Release (`v2.1.0+`)

1. Download and extract `dabao-xous-firmware.zip` (`loader.uf2`, `xous.uf2`, `apps.uf2`, and `dabao-xous-firmware.sha256`) from [GitHub Releases](https://github.com/ideo-org/humbled/releases) — or run `install.sh` / `install.ps1`, which saves them to `~/.humbled/firmware/<version>/`.
2. Verify checksums (`sha256sum -c dabao-xous-firmware.zip.sha256` or `dabao-xous-firmware.sha256`).
3. Enter `PROG` mode (above) and copy **all three** `.uf2` files onto the `BAOCHIP` drive (on Linux, run `sync` and cleanly unmount).
4. Press **`PROG`** (or **`RESET`**) to boot `humbled-enclave`.

> **Devchip compatibility:** Release UF2s are signed with Humbled's Ed25519 release key (`DABAO_SIGNING_KEY`), while `boot1` stays untouched — devchips remain unlocked and still accept local `devkey` builds.

##### Option B: Build & Flash from Source

```bash
# Build loader.uf2, xous.uf2, and apps.uf2 (standalone humbled-enclave)
just bao-build

# Put Dabao in PROG bootloader mode, then flash over USB-C (preserves Slot 3 dev.key)
just bao-deploy

# Reset/erase Humbled enclave state on silicon via USB HID Opcode::ResetEnclave
just bao-reset
```

> **Note:** On Chromium/Chrome, you can also pair physical Dabao directly in `apps/web2` via **WebHID** (`0x1D50:0x6197`, `UsagePage=0xF1D0`) for onboarding without running `humbled-agent`.

#### 3. Virtual ESP32 BLE Simulator (`BLE Sim`) & Physical ESP32 Bridge

```bash
# Start virtual ESP32 BLE GATT HTTP simulator for apps/web2 ("BLE Sim" button)
python3 sim/esp32/runner.py --port 8080 --signer 127.0.0.1:44555

# Flash physical ESP32 BLE GATT <-> Baochip UART2 bridge
# (Disconnect ESP32 D2 / GPIO 2 from Baochip PB14 while flashing!)
just deploy-esp32
```

---

## Common Commands

| Command | Description |
|---------|-------------|
| `just install-dev` | Build & install dev binaries (`~/.cargo/bin`) |
| `just check` | Fast Rust workspace type/syntax check |
| `just test` | Run Rust workspace tests |
| `just clippy` | Run Clippy (`-D warnings`) |
| `just fmt` | Format all Rust code |
| `just web-check` | Run SvelteKit diagnostics (`svelte-check`) |
| `just web-build` | Build static `apps/web2` production bundle |
| `just web-dev` | Run `apps/web2` Vite dev server (`:5173`) |
| `just web-e2e` | Run `apps/web2` Playwright E2E tests |
| `just wasm` | Rebuild browser WASM enclave (`crates/wasm-enclave`) |
| `just ci` | Run local Rust + Web2 CI suite (`check`, `test`, `web-check`, `web-build`) |
| `just setup-riscv` | Install RISC-V Xous toolkit, SemVer tag, and `wasm32` target |
| `just bao-build` | Build `loader.uf2`, `xous.uf2`, `apps.uf2` (`humbled-enclave`) |
| `just bao-emu` | Boot Xous `dabao-emu` with HID TCP bridge (`127.0.0.1:6197`) |
| `just bao-deploy` | Flash UF2 images to Baochip Dabao (preserves Slot 3 `dev.key`) |
| `just bao-reset` | Erase/reset Humbled enclave via USB HID `Opcode::ResetEnclave` |
| `just gen-bao-signing-key` | Generate Ed25519 Dabao signing key, save to `.env`, and upload `DABAO_SIGNING_KEY` to GitHub Secrets |
| `just deploy-esp32` | Build & flash ESP32 BLE GATT <-> UART2 bridge |
| `task dev` | Clean, build Rust + `web2`, and start full stack on `:9999` |
| `task status` | Check running services & SSH agent identities |
| `task down` | Stop all background services |
| `task e2e:contract` | Run HMBL framing & REST client contract suite |
| `task e2e:esp32` | Run simulated ESP32 BLE GATT bridge E2E suite |
| `task e2e:fullstack` | Run Playwright + OpenSSH + TOTP full-stack E2E suite |

---

## IDE Setup

### VS Code

Recommended extensions:
- `rust-analyzer` — Rust language server
- `svelte.svelte-vscode` — Svelte 5 support
- `tamasfe.evenbettertoml` — TOML support

### Neovim

Use `nvim-lspconfig` with `rust_analyzer` and `svelte`.

---

## Next Steps

- **Read the v2 migration guide:** [V2_MIGRATION.md](../V2_MIGRATION.md)
- **Try the simulator:** `humbled simulator` then open `http://127.0.0.1:44556/onboarding`
- **Read the docs:** [docs/README.md](README.md)
- **Hardware wiring & flashing:** [docs/humbled/hardware/README.md](humbled/hardware/README.md) & [docs/dabao/macos-dabao-setup.md](dabao/macos-dabao-setup.md)

---

## Troubleshooting

### "just: command not found"

```bash
cargo install just
```

### Build errors

```bash
# Update Rust
rustup update

# Clean and rebuild
cargo clean
cargo build --workspace
```

### Port conflicts

The stack uses:
- `44555` — Signer service (`HMBL` TCP)
- `44556` — Local CLI HTTP/web2 bridge (`humbled start` / `humbled simulator`)
- `44557` — Local CLI BLE HTTP bridge (`humbled start --ble`)
- `9999` — Full dev stack Web UI (`task dev` / `just stack-up`)
- `5173` — Vite dev server (`just web-dev`)
- `6197` — Xous `dabao-emu` TCP HID bridge (`just bao-emu`)
- `8080` — Virtual ESP32 BLE GATT simulator (`sim/esp32/runner.py`)

Kill conflicting processes:

```bash
# macOS/Linux
lsof -ti:44555 | xargs kill -9

# Windows
netstat -ano | findstr :44555
taskkill /PID <PID> /F
```

### Windows: PowerShell execution policy

```powershell
# Run with bypass
powershell -ExecutionPolicy Bypass -File .\tools\windows\doctor.ps1
```
