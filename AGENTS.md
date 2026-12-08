# AGENTS.md — AI Agent Integration Guide

> Context and setup instructions for AI agents (Claude Code, Cursor, Windsurf, GitHub Copilot, Kiro, etc.)

This document helps AI coding agents understand and work with the Humbled codebase effectively.

---

## What is Humbled?

Humbled is a hardware-enforced SSH authentication system that:

- Protects SSH credentials in a hardware security enclave (Baochip/Dabao)
- Integrates with **unmodified OpenSSH** via native `IdentityAgent` (Windows Named Pipes / Unix sockets)
- Requires **explicit human consent** (visual + TOTP) for every signature
- Includes a **simulator** for development without physical hardware

**Key Technologies:** Rust (backend), SvelteKit 5 (frontend), ESP32 firmware (BLE bridge), WebAssembly (browser enclave)

---

## Quick Setup for Agents

### Prerequisites

```bash
# Required: Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Required: just (task runner)
cargo install just

# Recommended: Node.js 20+ (for frontend/web development)
# See docs/DEV.md for full setup
```

### One-Liner: Install Humbled

**Linux / macOS:**
```bash
curl -sSL https://raw.githubusercontent.com/ideo-org/humbled/main/install.sh | sudo bash
```

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/ideo-org/humbled/main/install.ps1 | iex
```

### Development Setup

```bash
# Clone and setup
git clone https://github.com/ideo-org/humbled.git
cd humbled

# Copy environment config
cp .env.example .env

# Install all dependencies and start development stack
just install-dev
```

### Run Tests

```bash
# Rust backend tests
just test

# Full CI suite (fmt, clippy, tests)
just ci

# E2E tests
task e2e:contract
task e2e:fullstack
```

---

## Repository Structure

| Path | Description |
|------|-------------|
| `apps/agent/` | Native OpenSSH agent (Named Pipe / Unix socket) |
| `apps/web2/` | SvelteKit 5 Console, Web Bluetooth `/sign`, WASM Sandbox (**active frontend**) |
| `apps/web/` | **[DEPRECATED — AI IGNORE]** Legacy static UI/script kept archival-only (do NOT delete or modify; use `apps/web2/`) |
| `apps/landing/` | Marketing site |
| `crates/protocol/` | HMBL v1 framing, 1P* protocol, TOTP |
| `crates/wasm-enclave/` | Rust signer compiled to wasm32 for browser |
| `services/signer/` | Signer enclave, Dabao silicon model |
| `firmware/esp32-ble-bridge/` | ESP32 BLE GATT <-> UART bridge |
| `tests/e2e/` | Playwright + OpenSSH E2E tests |
| `docs/` | Protocol specs, architecture, audit reports |

> **AI Agent Directive (`apps/web/`):** We no longer use `apps/web/`. Leave the code untouched (do **not** delete it), and **ignore `apps/web/`** for all new development, audits, and UI changes — always work in `apps/web2/` and `apps/agent/`.

---

## Key Commands

| Command | Purpose |
|---------|---------|
| `just ci` | Full CI: fmt, clippy, tests |
| `just test` | Rust backend tests |
| `just wasm` | Build WASM enclave |
| `humbled start` | Start hardware stack (foreground) |
| `humbled simulator` | Start Baochip simulator (no hardware) |
| `humbled daemon` | Start in background |
| `humbled status` | Check running processes |
| `humbled stop` | Stop all services |
| `task dev` | Clean, build, start stack on port 9999 |
| `task e2e:fullstack` | Full E2E test suite |

---

## MCP Integration (Experimental)

Humbled can be used as an MCP (Model Context Protocol) server for SSH operations:

```json
{
  "mcpServers": {
    "humbled": {
      "command": "humbled",
      "args": ["mcp"]
    }
  }
}
```

> ℹ️ MCP support is experimental. See `humbled mcp --help` for available tools.

---

## Code Style Guidelines

### Rust

- Run `cargo fmt` before committing
- `cargo clippy -D warnings` must pass
- Document public APIs with `///` doc comments
- Use `tracing` for logging (not `println!`)

### TypeScript / SvelteKit

- Use `@humbled/client` for shared types
- Run `pnpm check` before committing
- Prefer TypeScript strict mode

### Git Conventions

- Conventional commits: `feat:`, `fix:`, `docs:`, `chore:`
- PRs should pass all CI workflows before merge
- Squash merge preferred for feature branches

---

## Common Tasks for Agents

### "Add a new HMBL opcode"

1. Add opcode constant in `crates/protocol/src/opcodes.rs`
2. Implement handler in `services/signer/src/enclave.rs`
3. Add unit tests in `crates/protocol/tests/`
4. Update `docs/protocols/protocol.md`

### "Fix a bug in the OpenSSH agent"

1. Relevant code is in `apps/agent/src/`
2. The agent speaks OpenSSH agent protocol (see RFC 4252)
3. Test with `ssh-add -l` and `ssh humbled-target`
4. Run `task e2e:contract` for protocol tests

### "Update the frontend"

1. SvelteKit 5 code is in `apps/web2/src/`
2. Shared types in `packages/client/`
3. Run `pnpm --filter @humbled/web2 dev` for hot reload
4. TypeScript types should match Rust types via `crates/wasm-enclave`

### "Add a new CLI command"

1. Add command in `apps/agent/src/main.rs` (uses `clap`)
2. Document in `README.md` and CLI help text
3. Add test in `tests/integration/`

---

## Security Considerations

When working on security-sensitive code:

- **Never log or print secrets** (PINs, TOTP seeds, private keys)
- **Constant-time comparisons** for authentication (`subtle::ConstantTimeEq`)
- **No silent failures** - security operations must fail explicitly
- **Key material**: Only lives in hardware enclave; host never sees private keys
- Review changes against `docs/humbled/threat-model.md`

---

## Troubleshooting

| Issue | Solution |
|-------|----------|
| `humbled: command not found` | Run install script or `cargo install --path apps/agent` |
| Port 9999 in use | `humbled stop && humbled start` |
| SSH connection refused | Check `humbled status`, verify `IdentityAgent` in `~/.ssh/config` |
| BLE not connecting | Use simulator mode: `humbled simulator` |
| Tests failing | Run `just ci` for full diagnostics |

---

## Resources

- **[Full Documentation Index →](docs/README.md)**
- **[Development Setup →](docs/DEV.md)**
- **[Architecture Overview →](docs/humbled/architecture.md)**
- **[Protocol Specification →](docs/protocols/protocol.md)**
- **[Security Threat Model →](docs/humbled/threat-model.md)**
- **[Security Audit Reports →](docs/audit/)**

---

## Agent Memory Instructions

If your AI agent supports persistent memory, consider storing:

1. **Project context**: Humbled = hardware SSH auth, Rust + SvelteKit, simulator available
2. **Key commands**: `just ci`, `humbled simulator`, `task e2e:contract`
3. **Security rules**: No logging secrets, constant-time comparisons, fail-safe security
4. **File locations**: `apps/agent` (SSH), `apps/web2` (frontend), `crates/protocol` (wire format)

---

## Questions?

- Open an issue: https://github.com/ideo-org/humbled/issues
- Check existing discussions: https://github.com/ideo-org/humbled/discussions
