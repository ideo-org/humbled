<h1 align="center">
  <a href="assets/humbled-logo.svg#gh-light-mode-only"><img src="assets/humbled-logo.svg" alt="humbled" width="216"></a>
  <a href="assets/humbled-logo-white.svg#gh-dark-mode-only"><img src="assets/humbled-logo-white.svg" alt="humbled" width="216"></a>
</h1>

<p align="center"><b>Hardware-enforced SSH authentication.</b><br>Your laptop can ask. The chip decides.</p>

<p align="center">
  <a href="#get-started">Get started</a> ·
  <a href="#what-works">Status</a> ·
  <a href="#the-1p-paper">1P* paper</a> ·
  <a href="#what-doesnt-work-yet">Scope</a> ·
  <a href="https://app.humbled.ideomind.org">Web app</a> ·
  <a href="https://youtu.be/w9eCtHI3tt8">Demo</a> ·
  <a href="llms.txt">llms.txt</a> ·
  <a href="docs/">Docs</a>
</p>

<p align="center">
  <a href="https://youtu.be/w9eCtHI3tt8">
    <img src="assets/readme-ssh-demo.webp" alt="Humbled SSH authentication flow: terminal confirmation, 1P* Honeycomb visual challenge, Device Authorized, and authenticated SSH shell" width="880">
  </a>
  <br>
  <sub>SSH over USB-C HID → 1P* visual approval → authenticated shell. <a href="assets/humbled-ssh-e2e-usb-hid.mp4">Full MP4</a> · <a href="https://youtu.be/w9eCtHI3tt8">Watch walkthrough on YouTube</a></sub>
</p>

Humbled keeps SSH private keys inside a **Baochip-1x / Dabao** silicon enclave running **Xous OS**. Unmodified `ssh`, `ssh-add`, and `git` talk to it over native OpenSSH `IdentityAgent`. Every signature requires explicit visual **1P\*** human approval, so a compromised laptop process never sees a private key and never gets a silent signature.

Humbled is open-source (GPLv3) and under active hardware validation. See [`V2_MIGRATION.md`](V2_MIGRATION.md) for the v2 standalone enclave architecture and [`docs/humbled/status.md`](docs/humbled/status.md) for current verification results.

## What works

| Feature | Status | Notes |
| --- | --- | --- |
| OpenSSH (`ssh`, `ssh-add`, `git`) | Works | Native `IdentityAgent` over Unix socket or Windows Named Pipe. No wrapper CLIs. |
| Standalone enclave (`humbled-enclave`) | Works | Dedicated Xous OS process on Baochip-1x / Dabao (`~1.2 MB` `apps.uf2`) with `HB03` KEK auto-unseal. |
| USB HID (`HMBL-HID` v1) | Works | 64-byte binary framing (`0x1D50:0x6197`) via `humbled-agent` or browser WebHID. |
| Visual `1P*` + TOTP | Works | Hidden 4-color legend, monochrome keypad, cyclic UTF-8 passphrases, constant-time dual-factor verification, and persistent retry escalation. |
| Web console & WASM sandbox | Works | SvelteKit 5 app at [app.humbled.ideomind.org](https://app.humbled.ideomind.org) with WebHID, Web Bluetooth, and in-browser Rust WASM. |
| Emulation & simulator | Works | Local `humbled simulator` and hosted Xous `dabao-emu` TCP HID bridge (`127.0.0.1:6197`). |
| Wireless BLE bridge (ESP32) | Works | Full multi-round onboarding and `1P*` signing verified over `Humbled-ESP32-BLE`. |

## Hardware & platforms

<p align="center">
  <img src="assets/readme-hardware.jpg" alt="Baochip-1x / Dabao enclave stacked beneath an ESP32 BLE bridge on a perfboard prototype" width="680">
  <br>
  <sub>Baochip-1x / Dabao silicon enclave stacked beneath the ESP32 BLE bridge on perfboard.</sub>
</p>

| Target | Role |
| --- | --- |
| **Baochip-1x / Dabao** (USB-C HID) | Primary silicon enclave (`HMBL-HID` v1, RRAM slots `199..264`) |
| **ESP32-WROOM-32** (BLE ↔ UART2) | Optional wireless bridge (`Humbled-ESP32-BLE`) |
| **Linux · macOS · Windows** | Native `humbled` agent and CLI binaries |
| **Chromium** | Direct WebHID and Web Bluetooth onboarding and signing |

See the [hardware guide](docs/humbled/hardware/README.md) for wiring, pinouts, and UF2 flashing.

## The 1P* paper

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.25626200.svg)](https://doi.org/10.5281/zenodo.25626200)

The visual challenge-response protocol behind Humbled is published as a preprint with reproducible verification scripts:

> **1P\*: Visual Challenge-Response Leakage Analysis, Retry-Escalating Protocol Specification, and a Hardware Feasibility Study**  
> Hiro A.H · December 2026 · CC BY 4.0  
> DOI: [https://doi.org/10.5281/zenodo.25626200](https://doi.org/10.5281/zenodo.25626200) · ORCID: [0009-0005-7786-9542](https://orcid.org/0009-0005-7786-9542)

*Supersedes the original 1P paper ([doi:10.5281/zenodo.25687619](https://doi.org/10.5281/zenodo.25687619)).*

The paper proves single-channel independence under independent challenge boards, derives exact dual-channel prefix mutual information leakage for a hidden legend, specifies a retry-escalating protocol with explicit anti-rollback profiles (`Path B`), and maps the design onto Baochip-1x hardware primitives alongside a bounded FSM model checker (`verify_1p_star_fsm.py`) and math harness (`reproduce_1p_star_math.py`).

For the repo copy of the paper, LaTeX source, and Python verification scripts, see [`docs/protocols/1p-star-paper/`](docs/protocols/1p-star-paper/). For how Humbled implements `1P*`, see [`docs/protocols/1p-star-protocol.md`](docs/protocols/1p-star-protocol.md).

## What doesn't work yet

- **Post-reset interactive bench check & browser-only WebHID:** Final end-to-end silicon checks without `humbled-agent` are tracked in [`docs/humbled/status.md`](docs/humbled/status.md).
- **Direct browser transports require Chromium:** WebHID and Web Bluetooth are not supported in Safari or Firefox.
- **Not a certified HSM:** The Baochip-1x mapping in the `1P*` paper is a design feasibility study, not a FIPS or Common Criteria evaluation. If hardware is lost, revoke its SSH public key immediately.

## Get started

**Linux / macOS**

```sh
curl -sSL https://raw.githubusercontent.com/ideo-org/humbled/main/install.sh | sudo bash
```

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/ideo-org/humbled/main/install.ps1 | iex
```

Then start the agent and open [app.humbled.ideomind.org/onboarding](https://app.humbled.ideomind.org/onboarding) — or run `humbled simulator` if you don't have hardware yet.

Full setup, firmware flashing, SSH config, and troubleshooting live in **[`llms.txt`](llms.txt)** (also served at [app.humbled.ideomind.org/llms.txt](https://app.humbled.ideomind.org/llms.txt) for AI agents) and the **[installation guide](docs/INSTALLATION.md)**.

[Motivation](MOTIVATION.md) · [V2 migration](V2_MIGRATION.md) · [Architecture](docs/humbled/architecture.md) · [Threat model](docs/humbled/threat-model.md) · [Security audits](docs/audit/README.md) · [Protocol spec](docs/protocols/protocol.md) · [Dev setup](docs/DEV.md) · [Changelog](CHANGELOG.md) · [Website](https://humbled.ideomind.org)

## License

[GPLv3](LICENSE). Full source for the Rust workspace, Xous enclave, SvelteKit console, and ESP32 firmware. We sell the silicon; you own the stack. Dev chips remain reprogrammable via Slot 3 ([Audit 004](docs/audit/v1/004-baochip-dev-chip-security-audit.md)).
