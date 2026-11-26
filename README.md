<p align="center">
  <img src="docs/humbled-logo-nobg.png" alt="Humbled Logo" width="160" />
</p>

# Humbled — Hardware-Enforced SSH Authentication

> *"Your laptop can ask. The chip decides."*

[![CI - Rust Backend](https://github.com/ideo-org/humbled/actions/workflows/ci.yml/badge.svg)](https://github.com/ideo-org/humbled/actions/workflows/ci.yml)
[![CI - Frontend & Contract](https://github.com/ideo-org/humbled/actions/workflows/web-ci.yml/badge.svg)](https://github.com/ideo-org/humbled/actions/workflows/web-ci.yml)
[![CI - Full-Stack E2E & Sim](https://github.com/ideo-org/humbled/actions/workflows/e2e-fullstack.yml/badge.svg)](https://github.com/ideo-org/humbled/actions/workflows/e2e-fullstack.yml)

Humbled is a hardware-enforced SSH authentication system for stock, unmodified OpenSSH clients (`ssh`, `ssh.exe`, `ssh-add`, `git`). Your workstation never possesses, touches, or exports SSH private keys; it forwards challenge digests over OS IPC (`\\.\pipe\humbled-ssh-agent` on Windows, Unix domain socket on macOS/Linux) to an enclave signer (`humbled-signer`) that only releases single-use Ed25519 signatures after human visual 1P + TOTP authorization.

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
                                            | HMBL v1 Binary Wire Protocol
+-------------------------------------------v-----------------------------+
|                   XOUS ENCLAVE / DABAO SIGNER MICROKERNEL               |
|                                                                         |
|  +----------------------+   +------------------+   +-----------------+  |
|  | Visual + TOTP Engine |   | Dabao Silicon    |   | Retained Keys   |  |
|  | (64-char UTF-8 grid) |   | TRNG / OWC / Mesh|   | (Never Exported)|  |
|  +----------------------+   +------------------+   +-----------------+  |
+-------------------------------------------------------------------------+
```

---

## Quickstart & Interactive Usage

### Using `task` / `just` / PowerShell
```powershell
# Verify all 17 toolchain & environment checks
powershell -ExecutionPolicy Bypass -File .\tools\windows\doctor.ps1

# Build & start full background stack (Signer :44555 + Web2 :9999 + Agent Pipe + Browser)
powershell -ExecutionPolicy Bypass -File .\tools\windows\start-humbled.ps1 -Primary
```
On macOS / Linux or cross-platform via [`Taskfile.yml`](Taskfile.yml):
```bash
task dev        # Clean, build Rust + web2, and start stack on port 9999
task status     # Inspect running services and agent keys
task down       # Stop all background services cleanly
```

### Stock OpenSSH Configuration (`~/.ssh/config`)
Option A explicitly pins the active enclave public key exported to `~/.humbled/keys/demo.pub` (`humbled-agent` enforces owner-only ACLs automatically on Windows). If `IdentityFile` is omitted, `humbled-agent` places your active default key at index `0` as automatic fallback:
```ssh-config
Host humbled-target
    HostName <your-server-ip-or-host>
    User <ssh-user>
    # Windows Named Pipe (on macOS/Linux use /tmp/humbled-ssh-agent.sock)
    IdentityAgent //./pipe/humbled-ssh-agent
    IdentityFile ~/.humbled/keys/demo.pub
    IdentitiesOnly yes
```

---

## Automated Verification & GitHub Actions CI/CD

Every push and PR is continuously gated across Linux, Windows, and macOS by four GitHub Actions workflows:

- **[`.github/workflows/ci.yml`](.github/workflows/ci.yml) (Rust Backend & Security):**
  - `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
  - Full `cargo test --workspace` matrix (**120 tests**) across `ubuntu-latest`, `windows-latest`, and `macos-latest`
  - Multi-OS release builds & `cargo audit` CVE scan
- **[`.github/workflows/web-ci.yml`](.github/workflows/web-ci.yml) (Frontend & Shared Contract):**
  - `@humbled/client` TypeScript build (`tsc --noEmit`) + `node --test` contract unit suite (**6 tests**)
  - `svelte-check`, `vite build`, ESP32 1.5 MB SPIFFS flash partition gate, and Playwright UI specs (**10 tests**)
- **[`.github/workflows/e2e-fullstack.yml`](.github/workflows/e2e-fullstack.yml) (Live OpenSSH, Playwright & Hardware Sim):**
  - Cross-platform full-stack live E2E (`tests/e2e/test_ci_fullstack_e2e.py`) on Ubuntu & Windows: TOTP enrollment, stock `ssh-add -l`, stock `ssh` authentication solved by headless Playwright Chromium on `:9999`, negative wrong-direction fail-closed rejection, and Dabao telemetry/rollback/tamper/reset
  - `tests/client-contract/test_contract.py` (HMBL binary + HTTP REST contracts)
  - `tests/e2e/test_ci_esp32_bridge.py` (ESP32 simulator + FR-08 strict 404 + fail-closed HTTP 502)
  - `tests/e2e/test_ci_repo_hygiene.py` (Python compile, YAML validation, secret leak scan, and Markdown link integrity)
- **[`.github/workflows/release.yml`](.github/workflows/release.yml):** Tagged `v*` multi-platform release binaries (`Linux x86_64`, `Windows x86_64`, `macOS ARM64`), static `web2` assets, and SHA-256 checksums.

### Running Suites Locally
```bash
just ci                                  # Rust fmt, clippy, cargo test + web2 check & build
task e2e:contract                        # HMBL v1 wire & REST API contract tests
task e2e:esp32                           # ESP32 SPIFFS flash budget & bridge simulator tests
task e2e:fullstack                       # Self-contained OpenSSH + TOTP + Headless Playwright E2E
```
Windows master acceptance scripts are also available under `tools/windows/`: `test-v07.ps1`, `test-v05.ps1`, `test-v03.ps1`, `test-v02.ps1`, `test-ssh.ps1`, `test-xous.ps1`, `test-bio.ps1`.

---

## Pre-Hardware Readiness

All host-side, microkernel emulation, browser UI, OpenSSH IPC, and CI/CD items are complete and verified. Only physical-board flashing/deployment remains when connecting hardware:
- **ESP32-WROOM-32 Display Bridge:** [`firmware/esp32-web-bridge/`](firmware/esp32-web-bridge/README.md) (`idf.py build && idf.py flash`, 1.5 MB SPIFFS partition validated at ~27.65% capacity).
- **Baochip-1x / Dabao Silicon Target:** [`services/signer/`](services/signer/src/dabao_enclave.rs) HAL telemetry, RRAM key-slot masking, OWC anti-rollback, and active mesh zeroization ready for Xous hardware target deployment.

---

## Repository Layout

```text
.
├── apps/
│   ├── agent/                   # Native OpenSSH agent (Windows Named Pipe & Unix socket)
│   ├── web/                     # Loopback coordinator HTTP/HMBL server (:9999 -> :44555)
│   └── web2/                    # Live Hardware Console & Visual Challenge UI (SvelteKit 5)
├── crates/
│   ├── protocol/                # HMBL v1 wire framing (0x00–0x16), UTF-8 1P, RFC 6238 TOTP
│   └── test-support/            # Independent Ed25519 & OpenSSH signature verifiers
├── firmware/
│   └── esp32-web-bridge/        # ESP-IDF C firmware serving web2 from 1.5 MB SPIFFS flash
├── integration/xous/            # Host-to-Xous client bridge & CLI
├── packages/client/             # Shared TypeScript contract package (@humbled/client)
├── services/signer/             # Enclave signer, Multi-P + TOTP engine & Dabao simulation
├── sim/esp32/                   # Desktop ESP32 SPIFFS bridge simulator & asset manifest
├── tests/
│   ├── client-contract/         # Wire framing & HTTP schema validation suite
│   ├── e2e/                     # Playwright E2E (CI full-stack, ESP32 bridge, live GCP) & hygiene
│   └── integration/             # 120-test Rust unit, protocol, multi-key & v0.2/v0.5/v0.7 suites
├── tools/
│   ├── development-enrollment/  # Development TOTP seed enroll/rotate helpers
│   ├── package-esp32-assets/    # Static asset SPIFFS packer & 1.5 MB budget verifier
│   ├── simulator/               # Baochip BIO simulation waveform traces (.fst)
│   ├── ssh/                     # Non-privileged asyncssh OpenSSH test server
│   └── windows/                 # Portable PowerShell quickstart, doctor & acceptance scripts
├── CHANGELOG.md                 # Full version history (v0.1 -> v0.7)
├── Taskfile.yml                 # Cross-platform service & E2E automation pipelines
├── justfile                     # Fast developer tasks (`just ci`, `just check`, `just test`)
└── docs/                        # Architecture, Threat Model, Status, Protocol & Demo scripts
```

---

## Security & Non-Claims

1. **Zero Key Export:** `humbled-signer` keeps Ed25519 signing keys in enclave memory and rejects export requests (`SignerError::NotPermitted`).
2. **Hosted Simulation Scope:** Prior to connecting physical Baochip Dabao / ESP32 boards, microkernel boundaries and tamper/TRNG/OWC primitives execute in host Rust simulation. Physical fault/glitch resistance is a property of target silicon hardware.
3. **Constant-Time Crypto:** Signatures use `ed25519-dalek` (RFC 8032), and dual-factor authentication accumulates matches via `subtle::ConstantTimeEq`.

---

## License

Apache-2.0
