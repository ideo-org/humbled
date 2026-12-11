# Audit v2-001: Baochip-1x (`dabao-console`) Limitations, `1P*` Migration & USB HID Bring-Up

- **Date:** 2026-12-11
- **Scope:** Migration of `1P*` enclave from host `humbled-signer` into Baochip-1x Xous OS (`dabao-console` → standalone `humbled-enclave`), USB CDC-ACM vs USB HID (`RailBao` architecture), RRAM persistence (`Keystore` / `HB02`), and ESP32 BLE bridge.
- **Related Issue:** [ideo-org/humbled#1](https://github.com/ideo-org/humbled/issues/1)

---

## Executive Summary

Moving the authoritative `1P*` superposition state machine (`SignerService`) onto physical **Baochip-1x (Dabao)** silicon exposed a critical architectural bottleneck in Xous's default `dabao-console` REPL (`serial_console_input_injection` over USB CDC-ACM). While individual commands (`humbled info`, `GetVersion`, `ListKeys`, `CompleteOnboarding`) succeeded on silicon, rapid multi-round `HMBL` traffic and `>1024`-byte responses repeatedly triggered truncation and USB CDC-ACM endpoint stalls.

To eliminate the `dabao-console` bottleneck (following the `RailBao` architecture in [`.ai/references/RailBao/README.md`](../../../.ai/references/RailBao/README.md)), `humbled-enclave` was extracted into a standalone Xous application (`lib/xous-core/apps-dabao/humbled-enclave/`) using binary 64-byte **USB HID** (`RawFidoReport`, `VID=0x1D50`, `PID=0x6197`, `UsagePage=0xF1D0`) and `keystore::Keystore` RRAM persistence (`HB02` AES-256-GCM + PBKDF2 vault). This architecture **passed end-to-end in `cargo xtask dabao-emu`**, while physical silicon currently enumerates the `0xF1D0` HID interface but times out on `hid_read` pending debug-UART log inspection.

---

## 1. Critical `dabao-console` Limitations (Ref: [Issue #1](https://github.com/ideo-org/humbled/issues/1))

Running a cryptographic RPC protocol inside `dabao-console`'s text shell (`apps-dabao/dabao-console`) introduces three structural limitations that are easy to overlook during initial `humbled info` bring-up:

| Limitation | Root Cause in `xous-core` / `dabao` | Observed Failure Mode | Status / Mitigation |
|---|---|---|---|
| **16-Entry Console Input Queue Stall** | `usb-bao1x::serial_console_input_injection` feeds characters into a small keyboard/console queue. | Back-to-back host requests (`GET /api/info` + `GET /api/onboarding` firing `GetVersion`, `GetPublicKey`, `GetCapabilities`, `GetAuthPolicy`) stall `AppleUSBCDC` (`Timed out waiting for Dabao response to humbled hmbl_clear (buffer: )`; even `O_NONBLOCK` `open()` blocks). | **Architectural:** Replaced text REPL with binary USB HID (`humbled-enclave`). |
| **~1024-Byte `println!` Line Truncation** | `dabao-console/src/repl.rs` prints `println!("{}\r", res)` via Xous `log-server`, which truncates single lines at ~1024 bytes. | `GetPublicKey`, `ListKeys`, `CompleteOnboarding`, and `GetChallenge` hex frames (>1000 chars) were silently cut mid-frame (`Invalid HUMBLED_HMBL response hex from Dabao: Odd number of digits`). Also `dabao_serial.rs` `acc.lines()` matched incomplete lines before `\n`. | **Fixed:** Added `HUMBLED_HMBL_CHUNKED:<len>` + `hmbl_tx <offset>` in [`xous_enclave.rs`](../../../services/signer/src/xous_enclave.rs), [`dabao_serial.rs`](../../../services/signer/src/dabao_serial.rs), and [`main.cpp`](../../../firmware/esp32-ble-bridge/src/main.cpp), plus `\n`-terminated line gating. |
| **Swapless On-Chip SRAM Budget** | Unlike `baosec`, `dabao` runs Xous without off-chip swap ([`README-baochip.md`](../../../lib/xous-core/README-baochip.md#L83)). | Bundling `SignerService` + `serde_json` persistence + `BioLoader` + `ws2812`/`touch`/`aes_cmd` inside `dabao-console` inflated `apps.uf2` to `1.54 MB` on shared SRAM. | **Fixed:** Moved to standalone `humbled-enclave` (`apps.uf2` `1.2 MB`) and compact binary `HB01`/`HB02` persistence. |

---

## 2. Host & UI Integration Findings

1. **`hardware_key_protection` on `target_os = "xous"`:**
   - `services/signer/src/lib.rs` (`get_capabilities`) previously gated `hw_active = false` for `target_os = "xous"`.
   - Because `humbled-signer` forwards `GetCapabilities` to the chip, `/api/info` reported `hardware_serial_attached: false`, causing [`device.svelte.ts`](../../../apps/web2/src/lib/stores/device.svelte.ts#L320) to reject physical hardware as a software simulator (`sawSimulatorOnly = true`).
   - **Fixed:** Enabled `#[cfg(target_os = "xous")] let hw_active = true;` in [`services/signer/src/lib.rs`](../../../services/signer/src/lib.rs#L947-L957).

2. **Xous `lib/xous-core` Build & Submodule Tooling:**
   - `dabao` builds require `RUSTFLAGS='--cfg curve25519_dalek_backend="u32_backend"'` (because `xous-core` defaults `riscv32imac-unknown-xous-elf` to Precursor's `u32e_backend` FPGA engine) and `--no-verify`.
   - `xous-sign-image` requires an annotated SemVer git tag (`v0.10.1`) in `lib/xous-core` (`SemVer::from_git: no major version`).
   - Added `lib/xous-core` to `workspace.exclude` in [`Cargo.toml`](../../../Cargo.toml#L3) so `xous-core/locales` builds cleanly.

---

## 3. Companion ESP32 BLE Bridge Observations *(Deferred)*

- **GPIO 2 Boot-Strapping Pin Conflict:** [`firmware/esp32-ble-bridge/src/main.cpp`](../../../firmware/esp32-ble-bridge/src/main.cpp#L38) maps `ESP32 GPIO 2 (D2)` ← `Baochip PB14 (UART2 TX)`. Because `PB14` idles HIGH (3.3V), `esptool` fails with `Failed to communicate with the flash chip` unless `D2` is disconnected during flashing.
- **BLE GATT Verified:** Mac ↔ ESP32 BLE (`Humbled-ESP32-BLE`, service `7a540001-686d-626c-6564-313130000001`) connected via `bleak` and completed `HMBL` `GetVersion` (`{"name":"humbled-esp32-ble","version":"v1.4.0-dev","dabao_online":false}`).
- **UART2 Deferred:** ESP32 ↔ Baochip UART2 (`D4/D2` ↔ `PB13/PB14`) remained `DEVICE_ABSENT` and is deferred in [`TODO.md`](../../../TODO.md#L53-L56) until USB-C peripheral mode is complete.

---

## 4. Standalone `humbled-enclave` (USB HID + `Keystore` RRAM) Status

| Environment | Transport | Result | Notes |
|---|---|---|---|
| **Host Unit & Workspace Tests** | In-process (`cargo test --workspace`, `just web-check`) | **PASS** | All workspace tests + `svelte-check` (0 errors, 0 warnings). |
| **Xous Hosted (`cargo xtask dabao-emu`)** | TCP HID bridge (`127.0.0.1:6197`) | **PASS** | `humbled-enclave` booted, initialized `HMBLB001`, completed `GET /api/info`, `POST /api/onboarding`, and `ssh-add -l`. |
| **Physical Baochip-1x Silicon** | macOS `hidapi` (`0x1D50:0x6197`, `UsagePage=0xF1D0`) | **OPEN (Timeout on `hid_read`)** | `ioreg` shows `AppleUserUSBHostHIDDevice` (`0xF1D0`, 64B In/Out). `hid_write` succeeds (65B with `0x00` report ID and 64B raw), but `hid_read` returns `[]` (`Timed out waiting for Dabao HID response`). |

### Recommended Next Debug Steps for Physical HID
1. **Capture Baochip debug UART (`log-server` TX):** Observe `humbled-enclave` boot logs on silicon to confirm whether it reaches `USB HID configured, entering HMBL-HID packet loop` or panics in `board-dabao` initialization (`Trng::new`, `Keystore` slot write, or `PBKDF2` stack usage).
2. **Verify macOS `IOHIDDeviceSetReport` vs Interrupt OUT:** Confirm whether `hid_write` on macOS routes to `usb-bao1x`'s `RawFido::read_report()` Interrupt OUT endpoint or sends `SET_REPORT` on EP0.
