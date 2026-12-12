# Enterprise Firmware Customization Guide

> *"We sell the chip. You own the stack."*

## Overview

Humbled is published under the **GNU General Public License v3.0 (GPLv3)**, which means enterprises that purchase Baochip-1x / Dabao development boards have the full legal right to:

1. **Fork** the Humbled repository
2. **Modify** the Rust workspace, signer enclave, 1P\* protocol, ESP32 bridge firmware, and SvelteKit console
3. **Build** custom firmware images tailored to their compliance and security requirements
4. **Flash** their own boards with custom firmware via the reprogrammable `Slot 3` developer bootloader
5. **Redistribute** modifications under GPLv3 terms, contributing improvements back to the community

---

## Why Dev Chips Stay Reprogrammable

Per [Security Audit 004 (`HMB-AUD-2026-004`)](../audit/v1/004-baochip-dev-chip-security-audit.md), developer Baochip-1x boards intentionally keep `Slot 3` active:

```text
+-----------------------------------------------------------------------------+
| Baochip-1x Silicon boot0 ROM (4 Ed25519 Key Slots)                          |
+-----------------------------------------------------------------------------+
| Slot 0..2 : Factory / Vendor Production Signing Keys                        |
| Slot 3    : Public Developer Key (dev.key)                                  |
|             -> Booting a Slot 3 image marks the unit as a Dev Chip          |
|             -> Revoking Slot 3 is IRREVERSIBLE (eFuse — no going back)      |
|             -> We DO NOT revoke Slot 3 on dev boards, by design             |
+-----------------------------------------------------------------------------+
```

**Key principle:** Revoking `Slot 3` permanently bricks custom firmware builds. We keep it active so your purchased silicon is **never waste** — re-flash, re-provision, re-purpose.

### Security Is Not Compromised

Even with `Slot 3` active, the system remains secure because Humbled protects secrets through **architecture**, not through firmware exclusivity:

| Defense Layer | Mechanism |
|---|---|
| **1P\* Zero-Knowledge Challenges** | Per-round TRNG-rotated color legend leaks 0 bits of user secret |
| **User-Secret KDF Wrapping** | At-rest RRAM is indistinguishable ciphertext without user input |
| **Volatile SRAM Keys** | Private keys exist only in powered SRAM; power loss = auto-erase |
| **Monotonic OWC Counters** | Hardware rejects firmware rollback and replay attacks |
| **DPA Chaff Masking** | 16 chaff + 8 nuisance key slots mask power side-channel traces |
| **Active Mesh Tamper** | Physical breach triggers instant key zeroization |

---

## How to Build Custom Firmware

### 1. Fork & Clone

```bash
# Fork on GitHub, then:
git clone https://github.com/<your-org>/humbled.git
cd humbled
```

### 2. Modify What You Need

Common customization targets:

| Component | Path | What to Customize |
|---|---|---|
| **1P\* Protocol Policy** | `crates/protocol/` | Challenge rounds, difficulty, timeout thresholds |
| **Signer Enclave** | `services/signer/` | Key management policy, TOTP configuration, slot allocation |
| **Dabao Silicon Model** | `services/signer/src/dabao_enclave.rs` | TRNG parameters, chaff slot counts, tamper thresholds |
| **OpenSSH Agent** | `apps/agent/` | IPC configuration, ACL policy, key pinning |
| **Console UI** | `apps/web2/` | Branding, layout, telemetry display |
| **ESP32 BLE Bridge** | `firmware/esp32-ble-bridge/` | BLE GATT UUIDs, UART pins, pairing policy |
| **WASM Sandbox** | `crates/wasm-enclave/` | In-browser evaluation enclave |
| **Landing / Marketing** | `apps/landing/` | Your own branding and messaging |

### 3. Build & Test

```bash
# Full workspace build + lint + test
just ci

# Or individually:
cargo test --workspace              # Workspace unit, protocol & acceptance tests
cargo clippy -- -D warnings         # Lint
cargo build --release               # Release binaries

# ESP32 BLE bridge firmware
cd firmware/esp32-ble-bridge
pio run
```

### 4. Flash Your Board

```bash
# ESP32 BLE bridge
pio run -t upload

# Xous signer to Baochip-1x (via Slot 3 dev.key bootloader)
# See docs/dabao/macos-dabao-setup.md for UF2/serial flashing
```

### 5. Onboard & Provision

After flashing custom firmware, run the onboarding ceremony to generate fresh enclave keys:

```bash
task dev        # Start the stack
# Navigate to http://127.0.0.1:9999/ and complete onboarding
# This replaces the dev seed with TRNG-backed production identity
```

---

## GPLv3 Obligations

When redistributing modified Humbled firmware (whether as source code or compiled binaries flashed onto boards you sell), GPLv3 requires:

1. **Source Availability:** Make the complete corresponding source code available to recipients
2. **License Preservation:** Retain the GPLv3 license and copyright notices
3. **Modification Notice:** Clearly mark files you have modified
4. **No Additional Restrictions:** Do not impose restrictions beyond those in GPLv3

This ensures the **community benefits** from every improvement — the same model that made Linux the foundation of modern infrastructure.

---

## Enterprise Support

For organizations that need:

- **Custom firmware build support** and integration review
- **Threat model walkthroughs** adapted to your compliance requirements
- **Bulk pilot batch allocation** of Baochip-1x / Dabao boards
- **Direct engineering channel** with Humbled maintainers

→ [Request enterprise access](https://humbled.dev/#request-access) or contact the team at the [GitHub repository](https://github.com/ideo-org/humbled).

---

## Philosophy

> *Like Linux for the kernel, like Dabao's crossbar for the silicon — we believe security hardware must be open, auditable, and community-driven.*

Proprietary security tokens ask you to blindly trust opaque firmware and closed attestation chains. Humbled takes the opposite approach: **publish everything, audit everything, let enterprises build on top**. When security is open, trust is earned — not demanded.

Your silicon lives forever. Your firmware is yours. Welcome to open hardware security.
