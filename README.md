<p align="center">
  <img src="docs/humbled-logo-nobg.png" alt="Humbled Logo" width="160" />
</p>

# Humbled — Hardware-Enforced SSH Authentication

> *"Your laptop can ask. The chip decides."*

Humbled is a hardware-enforced SSH authentication system. The host laptop never possesses, sees, or exports the SSH private key; it only transmits an authentication challenge and receives a cryptographic signature produced by an on-chip signing service running inside a secure microkernel.

This repository contains the software-only, reproducible Proof of Concept (PoC) developed and verified on Windows Server 2022.

---

## Architecture Overview

```
+-------------------------------------------------------------------------+
|                              HOST SYSTEM                                |
|                                                                         |
|  +--------------------+        OpenSSH Agent Protocol                   |
|  | Windows OpenSSH    | <----------------------------------+            |
|  | (ssh.exe / ssh-add)|   (\\.\pipe\humbled-ssh-agent)      |            |
|  +--------------------+                                     |            |
|                                                             v            |
|                                                  +--------------------+  |
|                                                  |   humbled-agent    |  |
|                                                  |   (SSH Adapter)    |  |
|                                                  +--------------------+  |
|                                                             |            |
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

## Developer Tooling & Automation

Humbled separates responsibilities cleanly between [`just`](https://just.systems) and [`task`](https://taskfile.dev):

- **`just`** is used for **fast scripting, ad-hoc automation, and one-off actions** (`just <action>`), accepting parameters effortlessly.
- **`task`** is used for **long-running background processes, service topologies, watchers, and dependency DAGs** (`task up`, `task down`, `task watch:*`, `deps: [build]`).

### ⚡ Using `just` (Fast Scripts & One-Offs)
```bash
just                  # List all available recipes
just check            # Fast syntax & type check across workspace
just test             # Run all tests
just test signing     # Run specific test suite or filter by pattern
just fmt              # Format Rust code
just clippy           # Run clippy with -D warnings
just doctor           # Run 16-point environment health verification
just info             # One-off query to dump active public key & SHA256 fingerprint
just sign "test-msg"  # Send a one-off challenge string to the signer
just ci               # Quick local CI check (fmt, clippy, test)
```

### 🏗️ Using `task` (Long-Running Daemons, Services & Pipelines)
```bash
task                  # List service topology and integration tasks
task up               # Build & start full background stack (Signer + Agent pipe)
task status           # Check status of running background daemons & active keys
task down             # Stop all background daemons and remove state files
task dev:signer       # Run hosted Signer Service in foreground with live stream
task dev:agent        # Run SSH-Agent Adapter in foreground connected to Signer
task dev:mock         # Run SSH-Agent Adapter in foreground standalone mock mode
task watch:test       # Continuously watch files and re-test on save
task watch:check      # Continuously watch files and re-check on save
task e2e:ssh          # Run full end-to-end OpenSSH login test lifecycle
task e2e:bio          # Run Baochip BIO simulation suite
task e2e:xous         # Run hosted Xous signer verification suite
```

### Git Hooks (`lefthook`)
Git hooks are managed automatically via Lefthook:
- **`pre-commit`**: Runs in parallel on staged files:
  - **Rust**: `cargo fmt --check` and `cargo clippy` with `-D warnings`
  - **Web (`apps/web2`)**: `svelte-check` diagnostics and `bun run build` static production build verification
- **`post-commit`**: Automatically pushes committed changes to remote origin (`git push origin HEAD`).
- **`pre-push`**: Runs full test suite `cargo test --workspace` before any push goes through.

Install or run manually:
```bash
lefthook install
lefthook run pre-commit
```

### CI / CD Workflows
- **Rust Backend CI**: `.github/workflows/ci.yml` runs automated multi-platform builds (Linux + Windows), formatting checks, clippy lints, test suites, and security advisory audits.
- **SvelteKit Frontend CI**: `.github/workflows/web-ci.yml` runs independent frontend diagnostics (`svelte-check`), static production build, artifact packaging, and Playwright Chromium E2E tests.
- **Releases**: `.github/workflows/release.yml` automatically packages and publishes release binaries upon pushing `v*` tags.

---

## Quickstart (Windows PowerShell)

All commands can be executed from the repository root:

```powershell
# 1. Verify environment health and dependencies (all 16 checks)
.\tools\windows\doctor.ps1

# 2. Run Baochip BIO simulation (APB self-test + GPIO 21 blink firmware)
.\tools\windows\test-bio.ps1

# 3. Verify hosted Xous signer service and host bridge
.\tools\windows\test-xous.ps1

# 4. Run real end-to-end SSH authentication test suite with Windows OpenSSH
.\tools\windows\test-ssh.ps1

# 5. Start Humbled stack for interactive shell sessions
.\tools\windows\start-humbled.ps1

# 6. Run master PRD v0.5 Dual-Factor Acceptance Test Suite (19 test cases)
.\tools\windows\test-v05.ps1

# 7. Provision / rotate local development TOTP seed
.\tools\development-enrollment\enroll.ps1
.\tools\development-enrollment\rotate.ps1
```

To configure your shell to use the running Humbled stack:
```powershell
$env:SSH_AUTH_SOCK = "\\.\pipe\humbled-ssh-agent"
ssh-add.exe -l
```

When finished, stop background services:
```powershell
.\tools\windows\cleanup.ps1
```

---

## PRD v0.5: Automated TOTP Augmentation

Humbled v0.5 augments visual 1P challenges with automated RFC 6238 TOTP authentication:
1. **Dual-Factor Security:** Verification authoritatively requires both visual confirmation and a valid 6-digit TOTP code.
2. **Zero Developer Friction:** The local coordinator (`humbled-agent` / web server bridge) automatically generates and injects the TOTP from `~/.humbled/config.toml`. Developers never type OTPs.
3. **Unified Mechanism, Isolated Purpose:** Single owner authentication protects both SSH signing (1 signature) and Admin sessions (bounded 900s TTL). Admin sessions cannot sign SSH; SSH signing sessions cannot grant admin access.
4. **Replay Prevention & Throttling:** Microkernel enforces a minimum 2-second rate-limiting throttle and commits consumed steps to `replay_state.json` to prevent replay across restarts.
5. **Strict Boundary Isolation:** Browser clients never receive, generate, or store OTP secrets.

---

## Repository Layout

```
.
├── apps/
│   ├── agent/             # SSH-agent adapter (Named Pipe & TCP listener)
│   └── web2/              # Visual authorization Web UI (SvelteKit + Svelte 5 static client)
├── crates/
│   ├── protocol/          # HMBL v1 binary wire framing, opcodes, OpenSSH wire encoding
│   └── test-support/      # Independent Ed25519 and OpenSSH wire verification helpers
├── services/
│   └── signer/            # Humbled Signer Service (key generation, retention, signing)
├── integration/
│   └── xous/              # Host-to-Xous bridge (HumbledClient & CLI)
├── tests/
│   └── integration/       # Protocol, signing lifecycle, and agent integration test suite
├── tools/
│   ├── simulator/         # Waveform traces (smoke-trace.fst, blink-trace.fst)
│   ├── ssh/               # Test SSH server (test_sshd.py)
│   ├── windows/           # PowerShell developer entry points
│   ├── linux/             # Bash developer entry points
│   └── upstreams.lock     # Pinned upstream repositories and commits
└── docs/
    ├── PRD.md             # Full transcription of PRD v0.1
    ├── architecture.md    # System architecture and communication contracts
    ├── environment.md     # Discovery report (OS, compilers, container runtime)
    ├── simulator-bringup.md # Phase 1 BIO simulation bring-up & waveform analysis
    ├── hosted-development.md # Phase 2 & 3 Xous hosted development & IPC
    ├── ssh-test-setup.md  # OpenSSH client/server setup and test procedures
    ├── threat-model.md    # Threat model, non-claims, and logging rules
    ├── demo.md            # Step-by-step reproduction runbook
    ├── status.md          # Acceptance checklist status matrix
    └── decisions/         # Architecture Decision Records (ADRs)
```

---

## Security Model & Non-Claims

> **DEVELOPMENT MODE — AUTOMATIC SIGNING — EPHEMERAL TEST IDENTITY**

1. **Private Key Retention:** The private key is generated within the signing service memory space and is never exported. There is no opcode or interface to extract private key bytes.
2. **Hosted Execution Boundary:** In this software-only PoC, the microkernel and signing service execute as processes on the Windows Server 2022 host. Physical tamper resistance is a property of physical hardware silicon (Baochip Dabao/Betrusted), not hosted software simulation.
3. **Constant-Time Crypto:** Signing is performed using `ed25519-dalek` with constant-time scalar arithmetic and deterministic nonces (RFC 8032).

---

## License

Apache-2.0
