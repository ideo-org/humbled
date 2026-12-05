# Development Setup Guide

Quick start for building Humbled from source and running the development stack.

## Quick Start

```bash
# 1. Clone the repository
git clone https://github.com/ideo-org/humbled.git
cd humbled

# 2. Copy environment config
cp .env.example .env

# 3. Build and install dev binaries
just install-dev
```

That's it! You now have `humbled`, `humbled-agent`, and `humbled-signer` installed.

---

## Prerequisites

### All Platforms

- **Rust 1.70+** — [Install via rustup](https://rustup.rs/)
- **Git** — For cloning the repository
- **Just** — Command runner (`cargo install just` or see [just.systems](https://just.systems))

### Optional (for web console development)

- **Bun** — Fast JS runtime for SvelteKit ([bun.sh](https://bun.sh))
- **Python 3.9+** — For some tooling and E2E tests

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
git clone https://github.com/ideo-org/humbled.git
cd humbled
cp .env.example .env
```

### 2. `.env` File

The `.env` file configures local development URLs:

```bash
# Local development override for `humbled-agent --ble`
HUMBLED_APP_URL=http://localhost:5173
```

For production builds, use `.env.prod` (defaults to `https://app.humbled.ideomind.org`).

---

## Build & Install

### Install Dev Binaries

```bash
# Build and install into ~/.cargo/bin with dev .env
just install-dev
```

This installs:
- `humbled` — Main CLI
- `humbled-agent` — SSH agent bridge
- `humbled-signer` — Signer enclave (simulator mode)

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

### Option A: Single-Binary CLI

```bash
# Start the Baochip simulator
humbled simulator

# Or start real hardware stack
humbled start
```

### Option B: Full Dev Stack (Taskfile)

```bash
# Build + start all services (signer, web, agent)
task dev

# Check status
task status

# Stop all services
task down
```

### Option C: Individual Services

```bash
# Terminal 1: Signer
just dev:signer

# Terminal 2: Web UI (SvelteKit)
just dev:web

# Terminal 3: SSH Agent
just dev:agent
```

---

## Common Commands

| Command | Description |
|---------|-------------|
| `just install-dev` | Build & install dev binaries |
| `just check` | Fast type/lint check |
| `just test` | Run Rust tests |
| `just clippy` | Run linter |
| `just fmt` | Format code |
| `just ci` | Run full CI suite locally |
| `just wasm` | Rebuild WASM enclave |
| `task dev` | Start full dev stack |
| `task status` | Check running services |
| `task down` | Stop all services |

---

## IDE Setup

### VS Code

Recommended extensions:
- `rust-analyzer` — Rust language server
- `svelte.svelte-vscode` — Svelte support
- `tamasfe.evenbettertoml` — TOML support

### Neovim

Use `nvim-lspconfig` with `rust_analyzer` and `svelte`.

---

## Next Steps

- **Try the demo:** `humbled simulator` then `ssh humbled-target`
- **Read the docs:** [docs/README.md](docs/README.md)
- **Configure SSH:** See [README.md#quickstart](../README.md#quickstart--live-evaluation)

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
- `44555` — Signer service
- `9999` — Web UI (HTTP)
- `5173` — Vite dev server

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
