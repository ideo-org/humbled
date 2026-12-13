# Humbled Security Audit Registry

This directory maintains transparent, commit-anchored security audits and remediation verification reports for **Humbled** and its underlying **1P / 1P\*** authentication protocols.

---

## Why Publish Audits Openly?

Hardware-backed authentication systems only deserve trust when their protocol assumptions are challenged, weaknesses are disclosed without hand-waving, and fixes are backed by reproducible automated verification. Every finding below tracks the exact baseline commit where it was discovered, the concrete attack vector, and the corresponding code and test evidence resolving it.

---

## Audit & Verification Index

| ID | Date | Target / Baseline Commit | Scope | Outcome |
|---|---|---|---|---|
| **[001](v1/001-1p-protocol-security-audit.md)** | 2026-11-28 | `95f2142220732b76c5f0dc9bfc5888c4656b86dd` (`95f2142`) | Base 1P protocol (`1p-whitepaper.pdf`), `crates/protocol`, `services/signer`, `apps/web2` | **5 findings identified** (1 Critical, 2 High, 2 Medium) |
| **[002](v1/002-1p-star-remediation-verification.md)** | 2026-11-29 | Baseline `95f2142` -> `52f45a2` | Full remediation to **1P\*** protocol ([`docs/protocols/1p-star-protocol.md`](../protocols/1p-star-protocol.md)) & regression verification | **5 / 5 findings remediated & verified** |
| **[003](v1/003-post-onboarding-security-audit.md)** | 2026-11-29 | `52f45a2` | Post-onboarding deep audit (admin reset, CORS TODO, `1–30` rounds / `10–60s` window, anti-oracle wrong-PIN shadow sessions) | **4 remediated, 1 tracked CORS TODO** |
| **[004](v1/004-baochip-dev-chip-security-audit.md)** | 2026-11-29 | `a4331eb` | Baochip-1x / Dabao dev chip (`Slot 3`) threat model, KDF vs static key boundary & full-stack simulator E2E proof | **Documented & 128/128 + OpenSSH E2E verified** |
| **[005](v1/005-v1.1.0-ble-wireless-audit.md)** | 2026-12-01 | `47014a9` | v1.1.0 browser-mediated BLE wireless, local origin-restricted server, paste fallback & ESP32 `XX5R69` 30-pin bridge/emulator | **7 findings identified** (1 Critical gap, 3 High, 2 Medium, 1 Open-Pairing exception) |
| **[006](v1/006-v1.1.0-ble-remediation-verification.md)** | 2026-12-01 | `47014a9` -> `23467ba` | Remediation of `HMB-2026-016` through `021` (virtual BLE GATT, NimBLE UART2 firmware, `#port=` / `tok=` / pure `--ble` fixes); `HMB-2026-015` open pairing retained | **6 / 7 remediated & E2E verified** (1 policy exception kept open) |
| **[007](v1/007-v1.3.0-ui-revamp-and-wasm-audit.md)** | 2026-12-04 | `e8f6592` | v1.3.0 desktop UI revamp, Rust WASM enclave (`crates/wasm-enclave`), Service Worker, `/sign` flow & physical ESP32 BLE firmware (`main.cpp`) | **6 findings identified** (`2` Critical, `2` High, `1` Medium, `1` Verified Control; `139/139` Rust + `20/20` Playwright green) |
| **[008](v1/008-v1.3.0-remediation-and-roadmap-verification.md)** | 2026-12-04 | `e8f6592` -> remediated | Fixes for `HMB-2026-022..026`, ESP32 JSON escaping, proximity confirmation UX, lost-device cooldown SLA & Trusted Devices roadmap | **Remediated & verified** (`140/140` Rust + BLE/ESP32/Playwright CI suites) |
| **[009](v1/009-v1.3.0-multi-hue-skip-and-bruteforce-audit.md)** | 2026-12-04 | `v1.3.0` Multi-Hue `1P*` | `12`-hue / `4`-active legend (`11,880` legends, `<= 20%` `Skip`), TRNG Skip quota (`0%` Skip-spam), zero-24h-reset persistent escalation & exponential step-down, entangled round superposition (`HMB-2026-030`) | **Verified** (`148/148` Rust, WASM, `20/20` Playwright, BLE/ESP32 CI suites green) |
| **[010](v1/010-ble-device-absent-and-boot1-incident.md)** | 2026-12-08 | `boot1` / BLE `DEVICE_ABSENT` | Physical ESP32 `DEVICE_ABSENT` root-cause (`boot1` cold-boot halt), power-bank safety, `boot1` auto-boot in `dabao_serial.rs`, and `~/.ssh/humbled.pub` canonicalization | **Verified** (`34` signer + `19` agent Rust tests, `web2` check, live ESP32 `STATUS=READY`) |
| **[011](v1/011-jcode-automated-security-review.md)** | 2026-12-05 | `6584d84` | Automated Jcode security review: CORS wildcard fix (M-01), `.unwrap()` audit (L-01), unsafe code review (L-02), git history secrets analysis | **1 Medium fixed, 3 Low tracked** |
| **[v2-001](v2/001-dabao-console-and-hid-migration-audit.md)** | 2026-12-11 | `dabao-console` -> `humbled-enclave` | `dabao-console` 16-entry CDC queue stall, `1024`-byte `println!` truncation, swapless SRAM budget (`1.54 MB` -> `1.2 MB`), extraction to standalone Xous app + `HMBL-HID` (`0x1D50:0x6197`) | **Architectural migration complete** (`dabao-emu` PASS; physical `hid_read` fixed in `v2-002`) |
| **[v2-002](v2/002-usb-hid-multipacket-overflow-and-rram-persistence.md)** | 2026-12-11 | `b4578eb25` (`xous-core`) | Physical silicon `GetPublicKey` (`10` packets) timeout after `seq=7` due to `u2f.write_report().ok()` FIFO overflow; fixed with `5 ms` IN pacing & verified RRAM persistence across hardware `RESET` | **Resolved & Verified on Silicon** (`2659/2659` blocks, persistent identity across `RESET`) |
| **[v2-003](v2/003-v2-final-1p-star-and-silicon-security-audit.md)** | 2026-12-13 | Final v2 Audit (`b18da92`+) | `1P*` anti-correlation, `Begin*`/`CancelRequest` burst & lockout limiting, brute-force math (`1`-char vs `5+`-char), TRNG & `HB03` devchip key isolation | **Challenge limiting fixed & verified; full workspace green** |
| **[v2-004](v2/004-failed-challenge-caching-and-timeout-replay-audit.md)** | 2026-12-13 | `ab967a3` | `get_session_status` timeout penalty bypass (`HMB-v2-006`) & Round-1 grid regeneration across failed/timed-out retries (`HMB-v2-007`) | **Verified in code; mitigation tracked in [`ROADMAP.md`](../../ROADMAP.md)** |
| **[v2-005](v2/005-host-side-throttling-and-round-escalation-bypass.md)** | 2026-12-13 | Host-side throttling | Host-side throttling & 1P* round escalation bypass via custom `humbled-signer` / direct USB-HID | **Open (tracked in [`docs/security/HMB-SA-2026-004.md`](../security/HMB-SA-2026-004.md))** |

---

## Tracked Milestone Commits

- `a234de6dc634c4b1619e30facd7f8e16e17458ee` (`a234de6`, tag `v0.7.0`) — Pre-hardware freeze, cross-platform CI, Dabao enclave simulation.
- `94aac97dd5d051c7459e447a2b5496ac1fdafcbf` (`94aac97`) — Physical Baochip Dabao USB CDC-ACM serial hardware support.
- `95f2142220732b76c5f0dc9bfc5888c4656b86dd` (`95f2142`) — Single-use 6-digit device PIN & direct USB serial surface (**audited baseline for Report 001**).
- `52f45a2` — `1P*` protocol, one-time accessible onboarding, and single-key UX (**audited baseline for Report 003**).
- `a4331eb` — Anti-oracle shadow sessions, `1–30` rounds, light header theme & crack flow (**audited baseline for Report 004**).
- `47014a9` — Browser-mediated v1.1.0 BLE signing, origin-restricted local server, and `HMBL1:` paste fallback (**audited baseline for Report 005**).
- `e8f6592` — v1.3.0 desktop OS UI revamp, browser WASM enclave, Service Worker, and Bluetooth Setup Assistant (**audited baseline for Report 007**).
