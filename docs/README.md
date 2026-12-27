# Humbled Documentation

Master index for product architecture, protocol specifications, Baochip-1x / Dabao hardware setup, and security audits.

Brand and hardware marks live in [`assets/`](../assets/).

---

## Directory Layout

| Directory | Scope |
|---|---|
| **[V2_MIGRATION.md](../V2_MIGRATION.md)** | v2 Migration Guide: standalone `humbled-enclave`, `HMBL-HID` v1, `HB03` KEK auto-unseal, ESP32 UART2 & bench bring-up |
| **[INSTALLATION.md](INSTALLATION.md)** | Quick install, manual install, build from source, and troubleshooting |
| **[DEV.md](DEV.md)** | Development setup: `cp .env.example .env && just install-dev`, `dabao-emu`, firmware & simulators |
| **[`humbled/`](humbled/)** | Product overview, architecture, threat model, client contract, deployment, demo runbook, and status |
| **[`protocols/`](protocols/)** | `1P*` visual auth, `1P` whitepaper, `HMBL` / `HMBL-HID` wire framing, BLE GATT bridge, and TOTP auth specs |
| **[`baochip/`](baochip/)** | Upstream Baochip-1x / Dabao reference hub (`baochip.com`, interactive pinout, RTL, Xous OS) |
| **[`humbled/hardware/`](humbled/hardware/)** | Humbled physical setup diagrams, USB HID, ESP32 <-> Dabao circuit & pinout (`PB13`/`PB14`), and flashing |
| **[`dabao/`](dabao/)** | Baochip-1x / Dabao macOS hardware setup, BIO simulator, Xous hosted dev, seeds, and SSH test setup |
| **[`audit/`](audit/)** | Public security audit registry (`v1/001`–`v1/010` and `v2/001`–`v2/004`) and remediation verifications |
| **[`security/`](security/README.md)** | Security Advisories (`HMB-SA-*`) & CVE registry ([`SECURITY.md`](../SECURITY.md)) |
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
- **[1P\* Protocol Specification](protocols/1p-star-protocol.md)** — Hardened multi-round visual authentication (`M`-hue mosaic, `4`-active legend, Skip quota, zero-time-reset escalation)
- **[1P\* Research Paper (Zenodo)](https://doi.org/10.5281/zenodo.25626200)** & **[Local Preprint Archive](protocols/1p-star-paper/)** — *"1P\*: Visual Challenge-Response Leakage Analysis, Retry-Escalating Protocol Specification, and a Hardware Feasibility Study"* (46-page [PDF](protocols/1p-star-paper/1p_star_protocol.pdf), [LaTeX](protocols/1p-star-paper/1p_star_protocol.tex), [FSM checker](protocols/1p-star-paper/verify_1p_star_fsm.py) & [math proofs](protocols/1p-star-paper/reproduce_1p_star_math.py))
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
- **[Security Advisories & CVE Registry](security/README.md)** — Actionable advisories (`HMB-SA-*`) & [`SECURITY.md`](../SECURITY.md)
- **[Security Audit Registry](audit/README.md)** — Public security audits `v1/001`–`v1/010` & `v2/001`–`v2/004`
- **[ADR 0001: Signing Algorithm](decisions/0001-signing-algorithm.md)** — Ed25519 key selection
- **[ADR 0002: BLE Sign URL vs. Device Code](decisions/0002-ble-sign-url-capability-vs-device-code.md)** — Why `/sign#req=...&tok=...` is used instead of a 4/6-digit code in BLE mode
- **[Dabao Hackathon Reference](hackathon/README.md)** — Official links, timeline, judging criteria, and Office Hours No. 1 notes
