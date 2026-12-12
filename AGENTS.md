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
| `apps/agent/` | Native OpenSSH agent (`humbled-agent`) + `humbled` CLI + HTTP bridge |
| `apps/web2/` | SvelteKit 5 Console, WebHID, Web Bluetooth `/sign`, WASM Sandbox (**active frontend**) |
| `apps/web/` | **[DEPRECATED — AI IGNORE]** Legacy static UI/script kept archival-only (do NOT delete or modify; use `apps/web2/`) |
| `apps/landing/` | Marketing site |
| `crates/protocol/` | `HMBL` v1 & `HMBL-HID` v1 framing, `1P*` protocol, TOTP |
| `crates/wasm-enclave/` | Rust signer compiled to `wasm32` for browser |
| `firmware/bao-xous/` | Shared Xous `no_std`/enclave wrapper crate (`humbled-bao-xous`) |
| `firmware/esp32-ble-bridge/` | ESP32 BLE GATT <-> UART2 bridge |
| `lib/xous-core/` | Xous OS submodule (`apps-dabao/humbled-enclave`, `usb-bao1x` HID & `dabao-emu`) |
| `services/signer/` | Signer enclave, `HB02`/`HB03` vault, Dabao HID/serial host & simulator |
| `sim/esp32/` | Virtual ESP32 BLE GATT HTTP simulator (`runner.py`) |
| `tests/e2e/` | Playwright + OpenSSH E2E tests |
| `docs/` | Protocol specs, architecture, hardware setup, audit reports (`001`–`010`, `v2/`) |
| `V2_MIGRATION.md` | v2 standalone enclave, `HMBL-HID`, `HB03` KEK & bench bring-up guide |
| `llms.txt` | Machine-readable agent install & onboarding instructions |

> **AI Agent Directive (`apps/web/`):** We no longer use `apps/web/`. Leave the code untouched (do **not** delete it), and **ignore `apps/web/`** for all new development, audits, and UI changes — always work in `apps/web2/` and `apps/agent/`.

---

## Key Commands

| Command | Purpose |
|---------|---------|
| `just ci` | Full CI: `cargo check`, `cargo test`, `web-check`, `web-build` |
| `just test` | Rust workspace tests |
| `just wasm` | Build WASM enclave (`crates/wasm-enclave` -> `apps/web2/src/lib/wasm`) |
| `just bao-build` | Build Dabao Xous UF2 images (`loader.uf2`, `xous.uf2`, `apps.uf2`) |
| `just bao-emu` | Boot hosted `dabao-emu` with TCP HID bridge (`127.0.0.1:6197`) |
| `just bao-deploy` | Flash UF2 images to Baochip Dabao (preserves Slot 3 `dev.key`) |
| `just bao-reset` | Erase/reset enclave via USB HID `Opcode::ResetEnclave` |
| `humbled start` | Start hardware stack in foreground (USB HID first, CDC-ACM fallback; or `--ble`) |
| `humbled simulator` | Start Baochip simulator (no hardware) |
| `humbled daemon` | Start hardware stack in background |
| `humbled status` | Check running processes & active auth code |
| `humbled stop` | Stop all services |
| `task dev` | Clean, build, start stack on port `9999` |
| `task e2e:fullstack` | Full E2E test suite |

---

## Code Style Guidelines

### Rust

- Run `cargo fmt` (`just fmt`) before committing
- `cargo clippy --workspace --all-targets -- -D warnings` (`just clippy`) must pass
- Document public APIs with `///` doc comments
- Never log secrets (`1P*` passphrases, TOTP seeds, private keys)

### TypeScript / SvelteKit

- Use `@humbled/client` (`packages/client/`) for shared types
- Run `just web-check` (`bun run --cwd apps/web2 check`) before committing
- Prefer TypeScript strict mode

### Git Conventions

- Conventional commits: `feat:`, `fix:`, `docs:`, `chore:`
- If modifying `lib/xous-core` submodule, commit & push the submodule branch before root `HEAD` (see `lefthook.yml` `autopush-submodules`)
- PRs should pass all CI workflows before merge
- Squash merge preferred for feature branches

---

## Common Tasks for Agents

### "Add a new HMBL opcode"

1. Add opcode constant in `crates/protocol/src/lib.rs` (`enum Opcode`)
2. Implement handler in `services/signer/src/lib.rs` and `services/signer/src/xous_enclave.rs`
3. Add unit tests in `crates/protocol/src/lib.rs` and `services/signer/`
4. Update `docs/protocols/protocol.md` and `docs/humbled/architecture.md`

### "Fix a bug in the OpenSSH agent"

1. Relevant code is in `apps/agent/src/lib.rs` and `apps/agent/src/main.rs`
2. The agent speaks OpenSSH agent protocol (see RFC 4252) and bridges to `humbled-signer` / BLE
3. Test with `ssh-add -l` and `ssh humbled-target`
4. Run `task e2e:contract` for protocol tests

### "Update the frontend"

1. SvelteKit 5 code is in `apps/web2/src/` (WebHID in `src/lib/hid/transport.ts`, BLE in `src/lib/ble/transport.ts`)
2. Shared types in `packages/client/` and `apps/web2/src/lib/types/protocol.ts`
3. Run `just web-dev` (`bun run --cwd apps/web2 dev`) for hot reload
4. Rebuild WASM via `just wasm` if `crates/wasm-enclave` or `crates/protocol` changed

### "Add a new CLI command"

1. Add command in `apps/agent/src/bin/humbled.rs` (for `humbled`) or `apps/agent/src/main.rs` (for `humbled-agent`)
2. Document in `README.md`, `llms.txt`, and CLI `--help` output
3. Add tests in `tests/integration/`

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
| `humbled: command not found` | Run install script, `just install-dev`, or `cargo install --path apps/agent` |
| Port `44556`/`9999` in use | `humbled stop && humbled start` (or `task down`) |
| SSH connection refused | Check `humbled status`, verify `IdentityAgent` in `~/.ssh/config` |
| BLE / HID not connecting | Use simulator (`humbled simulator`), `BLE Sim` (`sim/esp32/runner.py`), or `just bao-emu` |
| Tests failing | Run `just ci` for full diagnostics |

---

## Resources

- **[v2 Migration Guide →](V2_MIGRATION.md)**
- **[Full Documentation Index →](docs/README.md)**
- **[Development Setup →](docs/DEV.md)**
- **[Architecture Overview →](docs/humbled/architecture.md)**
- **[Protocol Specification →](docs/protocols/protocol.md)**
- **[Security Threat Model →](docs/humbled/threat-model.md)**
- **[Security Audit Reports →](docs/audit/)**

---

## Agent Memory Instructions

If your AI agent supports persistent memory, consider storing:

1. **Project context**: Humbled = hardware SSH auth, standalone `humbled-enclave` on Baochip-1x/Dabao (`HMBL-HID` + `HB03` KEK auto-unseal) + Rust host + SvelteKit 5 (`apps/web2`)
2. **Key commands**: `just ci`, `just bao-build`, `just bao-emu`, `humbled simulator`, `task e2e:contract`
3. **Security rules**: No logging secrets, zero passphrase re-entry after onboarding (`HB03`), constant-time comparisons, fail-safe security
4. **File locations**: `apps/agent` (SSH + CLI), `apps/web2` (frontend), `crates/protocol` (`HMBL` / `HMBL-HID` / `1P*`), `services/signer` (enclave + `HB03` vault), `lib/xous-core/apps-dabao/humbled-enclave` (silicon app)

---

## Questions?

- Open an issue: https://github.com/ideo-org/humbled/issues
- Check existing discussions: https://github.com/ideo-org/humbled/discussions
