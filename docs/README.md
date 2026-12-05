# Humbled Documentation

Master index for product architecture, protocol specifications, Baochip-1x / Dabao hardware setup, and security audits.

Brand and hardware marks live in [`assets/`](../assets/).

---

## Directory Layout

| Directory | Scope |
|---|---|
| **[INSTALLATION.md](INSTALLATION.md)** | Quick install, manual install, build from source, and troubleshooting |
| **[DEV.md](DEV.md)** | Development setup: `cp .env.example .env && just install-dev` |
| **[AGENTS.md](../AGENTS.md)** | AI agent integration: Setup prompts for Claude Code, Cursor, Windsurf, etc. |
| **[`agents/`](agents/)** | Agent-installable instructions (paste into AI tools) |
| **[`humbled/`](humbled/)** | Product overview, architecture, threat model, client contract, deployment, demo runbook, and status |
| **[`protocols/`](protocols/)** | `1P*` visual auth, `1P` whitepaper, `HMBL` wire framing, BLE GATT bridge, and TOTP auth specs |
| **[`baochip/`](baochip/)** | Upstream Baochip-1x / Dabao reference hub (`baochip.com`, interactive pinout, RTL, Xous OS) |
| **[`humbled/hardware/`](humbled/hardware/)** | Humbled physical setup diagrams, ESP32 <-> Dabao circuit & pinout (`PB13`/`PB14`), and flashing |
| **[`dabao/`](dabao/)** | Baochip-1x / Dabao macOS hardware setup, BIO simulator, Xous hosted dev, seeds, and SSH test setup |
| **[`audit/`](audit/)** | Public security audit registry (`001`–`009`) and remediation verifications |
| **[`hackathon/`](hackathon/)** | Dabao Hackathon reference links, timeline, judging criteria, and Office Hours No. 1 notes |
| **[`decisions/`](decisions/)** | Architecture Decision Records (ADRs) |

---

## Quick Links

### Product & Architecture (`docs/humbled/`)
- **[Humbled Technical Lite Paper](humbled/humbled-litepaper.md)** — `1P*` multi-hue design, silicon limits, lifetime brute-force math, and exponential step-down
- **[System Architecture](humbled/architecture.md)** — System topology, state machine, Key Option A/Fallback, and `HMBL` opcode table
- **[Threat Model & Security Architecture](humbled/threat-model.md)** — Threat matrix, constant-time dual-factor proofs, and hosted scope boundaries
- **[Client Contract](humbled/client-contract.md)** — REST & JSON schemas for `apps/web2` and bridges
- **[Demo & Reproduction Runbook](humbled/demo.md)** — Step-by-step interactive evaluation and reproduction
- **[Project Status & Acceptance](humbled/status.md)** — Acceptance checklist and verified test evidence
- **[Deployment Matrix](humbled/deployment-matrix.md)** — Supported host platforms, web UIs, and IPC transports
- **[Web2 Enterprise MPA](humbled/web2-development.md)** — SvelteKit 5 + WASM enclave console architecture
- **[Enterprise Firmware Customization](humbled/enterprise-firmware-customization.md)** — Forking, custom firmware builds, and flashing Dabao under GPLv3
- **[Reference Reuse & Provenance](humbled/reference-reuse.md)** — Upstream provenance notes

### Protocols (`docs/protocols/`)
- **[1P\* Protocol Specification](protocols/1p-star-protocol.md)** — Hardened multi-round visual authentication (`12`-hue mosaic, `4`-active legend, Skip quota, zero-time-reset escalation)
- **[1P Whitepaper (PDF)](protocols/1p-whitepaper.pdf)** — Base 1P protocol paper (superseded by `1P*`)
- **[HMBL Wire Framing Protocol](protocols/protocol.md)** — Binary framing, opcodes, and Multi-P cyclic indexing
- **[v1.1.0 BLE GATT Specification](protocols/v1.1.0-ble-spec.md)** — Wireless Web Bluetooth bridge & `HMBL1:` paste fallback
- **[Authentication v0.5](protocols/authentication-v0.5.md)** — RFC 6238 TOTP augmentation & replay state

### Baochip / Dabao Hardware & Host Setup (`docs/baochip/`, `docs/humbled/hardware/`, `docs/dabao/`)
- **[Baochip-1x & Dabao Reference Hub](baochip/README.md)** — Official `baochip.com` docs, interactive pinout, RTL, Xous OS, and silicon notes
- **[Hardware Setup & Circuit Diagrams](humbled/hardware/README.md)** — Mode A (USB-C) & Mode B (ESP32 BLE) topologies, pinout (`PB13`/`PB14`/`PC0`), 3.3V warnings, and flashing
- **[macOS Dabao Hardware Setup](dabao/macos-dabao-setup.md)** — Drivers, Rust/Homebrew/`uv` setup, UF2/serial flashing, and UNIX socket SSH config
- **[BIO Simulator Bring-up](dabao/simulator-bringup.md)** — Upstream Baochip BIO simulation (`smoke-trace.fst`, `blink-trace.fst`)
- **[Xous Hosted Development](dabao/hosted-development.md)** — Xous hosted kernel & IPC bridge
- **[Environment Discovery](dabao/environment.md)** — Baseline host environment report
- **[Development Seed Setup](dabao/development-seed-setup.md)** — Local TOTP seed provisioning and rotation
- **[SSH Test Setup](dabao/ssh-test-setup.md)** — Stock OpenSSH integration via `humbled-agent`

### Governance, Audits & Reference
- **[Security Audit Registry](audit/README.md)** — Public security audits `001`–`009`
- **[ADR 0001: Signing Algorithm](decisions/0001-signing-algorithm.md)** — Ed25519 key selection
- **[Dabao Hackathon Reference](hackathon/README.md)** — Official links, timeline, judging criteria, and Office Hours No. 1 notes
