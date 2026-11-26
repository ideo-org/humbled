<p align="center">
  <img src="docs/humbled-logo-nobg.png" alt="Humbled Logo" width="160" />
</p>

# Humbled — Hardware-Enforced SSH Authentication

> *"Your laptop can ask. The chip decides."*

Humbled is a cross-platform, hardware-enforced SSH authentication system. The host laptop never possesses, sees, or exports the SSH private key; it only transmits an authentication challenge and receives a cryptographic signature produced by an on-chip signing service running inside a secure microkernel, gated by an interactive visual challenge (and optional TOTP dual-factor verification).

This repository contains the reproducible Proof of Concept (PoC) verified across **Windows** (OpenSSH Named Pipes) and **macOS / Linux** (OpenSSH Unix Domain Sockets), alongside Baochip BIO simulation and hosted Xous IPC integration.

---

## Key Capabilities

- **Zero Private Key Exposure:** Private keys are retained strictly inside `humbled-signer` memory and are never exported over IPC, SSH-agent, or disk.
- **Visual Challenge-Gated Signing:** Every `ssh` login triggers a single-use, serialized visual challenge grid (`apps/web2`, SvelteKit + Svelte 5) that auto-opens in your default browser with proportional round-scaling timeouts.
- **Cross-Platform OpenSSH Integration:**
  - **Windows:** Named Pipe SSH-agent adapter (`\\.\pipe\humbled-ssh-agent`) + on-demand `Match exec` auto-start via `tools/windows/ensure-agent.ps1`.
  - **macOS / Linux:** Unix Domain Socket SSH-agent adapter (`/tmp/humbled-ssh-agent.sock`).
- **Dual-Factor TOTP Augmentation (v0.5):** Combines visual challenge confirmation with automated RFC 6238 TOTP verification and durable replay protection (`replay_state.json`).
- **Safe Secret Management:** Local primary Ed25519 identity can be configured via an uncommitted `.env` file (`.env.example` provided), keeping real keys out of git while falling back cleanly for CI.

---

## Architecture Overview

```
+-------------------------------------------------------------------------+
|                              HOST SYSTEM                                |
|                                                                         |
|  +--------------------+        OpenSSH Agent Protocol                   |
|  | OpenSSH Client     | <----------------------------------+            |
|  | (ssh / ssh-add)    |  Windows: \\.\pipe\humbled-ssh-agent|            |
|  +--------------------+  macOS/Linux: /tmp/humbled-ssh-agent.sock       |
|                                                             v            |
|                                                  +--------------------+  |
|                                                  |   humbled-agent    |  |
|  +--------------------+   Auto-open on sign      |   (SSH Adapter)    |  |
|  | Visual Challenge UI| <----------------------- |   & Mutex Gate     |  |
|  | (apps/web2, :9999) |                          +--------------------+  |
|  +--------------------+                                     |            |
+-------------------------------------------------------------|-----------+
                                                              | Loopback TCP (127.0.0.1:44555)
                                                              | HMBL v1 Wire Framing
+-------------------------------------------------------------v-----------+
|                          XOUS HOSTED MICROKERNEL                        |
|                                                                         |
|  +----------------------+      Xous IPC Messages     +---------------+  |
|  | humbled-xous-bridge  | <------------------------> | humbled-signer|  |
|  | (Host Relay Client)  |                            | (Key Service) |  |
|  +----------------------+                            +---------------+  |
|                                                             |           |
|                                                    +-----------------+  |
|                                                    | Retained Key    |  |
|                                                    | (Never Exported)|  |
|                                                    +-----------------+  |
+-------------------------------------------------------------------------+
```

---

## Installation & Quickstart

### Option 1: Prebuilt Binaries (GitHub Releases)

Download the archive for your platform from the [**GitHub Releases**](../../releases) page:
- **Windows (`x86_64-pc-windows-msvc`):** `humbled-<version>-x86_64-pc-windows-msvc.zip`
- **macOS Apple Silicon (`aarch64-apple-darwin`):** `humbled-<version>-aarch64-apple-darwin.tar.gz`
- **Linux (`x86_64-unknown-linux-gnu`):** `humbled-<version>-x86_64-unknown-linux-gnu.tar.gz`

Each release archive bundles `humbled-signer`, `humbled-agent`, `humbled-xous-bridge`, and the prebuilt `apps/web2` Visual Challenge UI.

### Option 2: Run from Source (`task dev`)

Prerequisites: Rust (`cargo`), [`task`](https://taskfile.dev), [`just`](https://just.systems), Python 3, and [`bun`](https://bun.sh) (or `npm`).

```bash
# 1. Optional: configure your own private Ed25519 seed in .env
cp .env.example .env

# 2. Clean stale processes, build Rust + SvelteKit UI, and start the stack
task dev            # Auto-detects Windows or macOS/Linux
# Or target a specific OS:
task dev:windows
task dev:mac
```

Point OpenSSH to the Humbled agent:

```powershell
# Windows PowerShell
$env:SSH_AUTH_SOCK = "\\.\pipe\humbled-ssh-agent"
ssh-add.exe -l
```

```bash
# macOS / Linux
export SSH_AUTH_SOCK="/tmp/humbled-ssh-agent.sock"
ssh-add -l
```

When finished, stop all background services:
```bash
task down
```

---

## Developer Tooling & Automation

Humbled separates responsibilities cleanly between [`just`](https://just.systems) and [`task`](https://taskfile.dev):

- **`just`** handles **fast scripting, ad-hoc automation, and CI checks** (`just <action>`).
- **`task`** handles **service topologies, background daemons, watchers, and E2E pipelines** (`task <action>`).

### Using `just` (Fast Scripts & Checks)
```bash
just                  # List all available recipes
just check            # Fast syntax & type check across workspace
just test             # Run all Rust unit & integration tests
just test signing     # Run specific test suite or filter by pattern
just fmt              # Format all Rust code
just clippy           # Run clippy with -D warnings
just doctor           # Run 16-point Windows environment health verification
just info             # Query active public key & SHA256 fingerprint
just sign "test-msg"  # Send a one-off challenge string to the signer
just start-primary    # Start Windows stack using uncommitted .env primary key
just verify-remote    # Run live remote SSH auth test against point-llm VM
just ci               # Full local CI check (fmt, clippy, test, web-check, web-build)
```

### Using `task` (Daemons, Watchers & E2E Pipelines)
```bash
task                  # List all service tasks
task dev              # Clean, build Rust + web2, and start full background stack
task status           # Check running daemons & active keys
task down             # Stop all background daemons and remove state files
task dev:signer       # Run Signer Service in foreground
task dev:agent        # Run SSH-Agent Adapter in foreground
task dev:mock         # Run SSH-Agent Adapter in standalone mock mode
task dev:web          # Run SvelteKit Vite dev server
task watch:test       # Continuously re-run tests on file changes
task e2e:ssh          # Run end-to-end OpenSSH authentication suite
task e2e:bio          # Run Baochip BIO simulation suite
task e2e:xous         # Run hosted Xous signer verification suite
```

---

## CI / CD & Automated Releases

- **Rust Backend CI (`.github/workflows/ci.yml`):** Multi-platform (`ubuntu-latest` + `windows-latest`) formatting, clippy lints (`-D warnings`), workspace test suites, and release builds.
- **SvelteKit Frontend & Playwright E2E CI (`.github/workflows/web-ci.yml`):** `svelte-check` diagnostics, static production build, and automated Playwright Chromium E2E visual challenge tests.
- **Multi-Platform Releases (`.github/workflows/release.yml`):** Pushing a `v*` tag builds and publishes self-contained release archives for **Windows (`x86_64`)**, **macOS (`aarch64`)**, and **Linux (`x86_64`)** to GitHub Releases.
- **Local Git Hooks (`lefthook`):** Automatically runs `cargo fmt --check`, `cargo clippy`, `svelte-check`, and `bun run build` on `pre-commit`, and `cargo test --workspace` on `pre-push`.

---

## PRD v0.5: Automated TOTP Augmentation

Humbled v0.5 augments visual 1P challenges with automated RFC 6238 TOTP authentication:
1. **Dual-Factor Security:** Verification requires both visual confirmation and a valid 6-digit TOTP code.
2. **Zero Developer Friction:** The local coordinator (`humbled-agent` / web server bridge) automatically generates and injects the TOTP from `~/.humbled/config.toml`.
3. **Unified Mechanism, Isolated Purpose:** Protects both SSH signing (1 signature) and Admin sessions (bounded 900s TTL) without cross-privilege escalation.
4. **Replay Prevention & Throttling:** Microkernel enforces a minimum 2-second rate-limiting throttle and persists consumed steps to `replay_state.json`.
5. **Strict Boundary Isolation:** Browser clients never receive, generate, or store OTP secrets.

---

## Repository Layout

```
.
├── apps/
│   ├── agent/             # Cross-platform SSH-agent adapter (Named Pipe & Unix Socket)
│   ├── web/               # Visual authorization relay server (server.py)
│   └── web2/              # Visual authorization Web UI (SvelteKit + Svelte 5 + Playwright E2E)
├── crates/
│   ├── protocol/          # HMBL v1 binary wire framing, opcodes, OpenSSH wire encoding, .env seed resolver
│   └── test-support/      # Independent Ed25519 and OpenSSH wire verification helpers
├── services/
│   └── signer/            # Humbled Signer Service (key retention, visual challenge & TOTP verification)
├── integration/
│   └── xous/              # Host-to-Xous bridge (HumbledClient & CLI)
├── tests/
│   └── integration/       # Protocol, signing lifecycle, key manager, v0.2/v0.5 acceptance tests
├── tools/
│   ├── development-enrollment/ # Local TOTP seed provisioning & rotation scripts
│   ├── simulator/         # Baochip BIO waveform traces (.fst)
│   ├── ssh/               # Test SSH server (test_sshd.py)
│   ├── windows/           # Windows PowerShell helpers (doctor, ensure-agent, E2E verifiers)
│   └── upstreams.lock     # Pinned upstream repositories and commits
├── docs/                  # Architecture, PRD, threat model, runbooks, and ADRs
├── Taskfile.yml           # Cross-platform service orchestration & E2E pipelines
├── justfile               # Fast developer scripts & CI recipes
└── .env.example           # Template for local uncommitted primary Ed25519 seed
```

---

## Security Model & Non-Claims

> **DEVELOPMENT MODE — HOSTED SIMULATION**

1. **Private Key Retention:** The private key is generated or loaded within the signing service memory space and is never exported. There is no opcode or interface to extract private key bytes.
2. **Hosted Execution Boundary:** In this software PoC, the microkernel and signing service execute as host processes. Physical tamper resistance is a property of physical hardware silicon (Baochip Dabao/Betrusted), not hosted software simulation.
3. **Constant-Time Crypto:** Signing is performed using `ed25519-dalek` with constant-time scalar arithmetic and deterministic nonces (RFC 8032).

---

## License

Apache-2.0
