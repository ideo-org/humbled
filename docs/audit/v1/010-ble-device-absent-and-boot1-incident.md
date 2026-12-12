# 010 — Physical BLE `DEVICE_ABSENT` & `boot1` Boot-Hold Incident Analysis

**Date:** 2026-12-08  
**Scope:** Physical Baochip-1x (`Dabao`) + ESP32 BLE GATT Bridge (`firmware/esp32-ble-bridge/src/main.cpp`), host USB-C serial bridge (`services/signer/src/dabao_serial.rs`), and single-key `~/.ssh/humbled.pub` canonicalization (`apps/agent`, `apps/web2`)

---

## 1. Incident Summary

During physical hardware testing with the ESP32 BLE bridge connected over Web Bluetooth to `web2`, the browser reported:

> `Bluetooth BLE bridge is paired, but the Baochip UART peripheral is not responding (DEVICE_ABSENT).`

Live serial diagnostics against both attached boards showed:
- **ESP32 (`/dev/cu.usbserial-0001`, 115200 baud):**
  `[DIAG] BLE=connected | DABAO=absent | STATUS=DEVICE_ABSENT | OWC=0 | PUB=`
  `[DABAO] Timeout / not responding on UART2`
- **Baochip Dabao (`/dev/cu.usbmodemZN1ZB01`):**
  Responded to `humbled info` with `boot1` baremetal REPL:
  `Command not recognized: humbled`
  `Commands include: altboot, audit, boot, boardtype, bootwait, echo, idmode, ifr, localecho, lockdown, paranoid, reset, self_destruct, skipping, uf2`

---

## 2. Root Cause (`boot1` Cold-Boot Bypass)

In `.ai/references/xous-core/bao1x-boot/boot1/src/main.rs` (lines 188–199), `boot1` decides whether to chain-load Xous OS (`try_boot`) or halt in the `boot1` REPL:

```rust
let bu = BackupManager::new();
if bu.get_flags().warm_boot() || (boot_wait == BootWaitCoding::Disable && current_key.is_none()) {
    try_boot(false, &mut csprng);
}
```

On a cold power-on (`!warm_boot()`), `boot1` halts in the bootloader REPL whenever **either**:
1. **`bootwait == BootWaitCoding::Enable`** (persistent `OneWayCounter` flag — prints `"Boot bypassed because bootwait was enabled"`), **or**
2. **`current_key.is_some()`** (a hardware button/key pin is held during power-on — prints `"Boot bypassed with keypress: ..."`), **or**
3. **`try_boot` falls through** because no valid signed Xous image is present.

Because `boot1` never started Xous OS or `dabao-console`, UART2 (`PB13`/`PB14` at `1,000,000` baud) stayed silent and the ESP32 BLE bridge correctly reported `STATUS=DEVICE_ABSENT`.

After issuing `boot\r` to `/dev/cu.usbmodemZN1ZB01`, Dabao booted into Xous OS (`/dev/cu.usbmodemZN1ZB03`), and the ESP32 bridge immediately transitioned to:
`[DIAG] BLE=connected | DABAO=online | STATUS=READY | OWC=1 | PUB=8514cf45c1fe9c528180322839cca919589110a6385f5faaa01aad40017d8c89`

---

## 3. Power Bank & Standalone BLE Safety

- **Is powering Dabao from a USB-C power bank dangerous?**
  **No.** Powering Dabao from a standard 5V USB-C power bank does not damage the board or risk key material (secrets remain in non-volatile on-chip storage).
- **Operational caveat:** If `bootwait` is `Enable` in `OneWayCounter` on a given Dabao board, every cold power-on (including plugging into a power bank) will stop in `boot1` and require a `boot` command over USB-C before Xous starts, causing `DEVICE_ABSENT` in standalone BLE mode until `bootwait disable` is set in `boot1` (automated via `just bao-bootwait-disable`).

---

## 4. Remediations Implemented

1. **Automatic `boot1` recovery in USB-C host bridge** ([`services/signer/src/dabao_serial.rs`](../../../services/signer/src/dabao_serial.rs)):
   - `DabaoSerialHardware::exchange()` detects `boot1` REPL output (`"Commands include:"` + `"boot"`).
   - `DabaoSerialHardware::connect_inner()` automatically issues `boot\r`, waits 2.5s for Xous USB CDC re-enumeration, re-detects the serial port, and retries `query_info()`.
2. **Single canonical key path (`~/.ssh/humbled.pub`)** ([`apps/agent/src/main.rs`](../../../apps/agent/src/main.rs), [`apps/agent/src/lib.rs`](../../../apps/agent/src/lib.rs), [`apps/agent/src/bin/humbled.rs`](../../../apps/agent/src/bin/humbled.rs), [`apps/agent/src/http_bridge.rs`](../../../apps/agent/src/http_bridge.rs), [`apps/agent/tests/v11_ble_tests.rs`](../../../apps/agent/tests/v11_ble_tests.rs), [`tools/hardware/authorize_point_llm.sh`](../../../tools/hardware/authorize_point_llm.sh)):
   - Removed deprecated `demo.pub` export/lookup and standardized on `~/.ssh/humbled.pub` with a clear prompt to `https://app.humbled.ideomind.org/onboarding` when missing in `--ble` mode.
3. **Onboarding UI clarity** ([`apps/web2/src/routes/onboarding/+page.svelte`](../../../apps/web2/src/routes/onboarding/+page.svelte)):
   - Documented both automatic (`humbled-agent` export on `humbled start` restart) and manual (`Download humbled.pub` → `~/.ssh/humbled.pub`) options.
4. **Standalone power-bank boot helper (`just bao-bootwait-disable`)** ([`tools/hardware/bao_bootwait_disable.py`](../../../tools/hardware/bao_bootwait_disable.py), [`justfile`](../../../justfile)):
   - Added `just bao-bootwait-disable` to check `bootwait`, issue `bootwait disable`, verify `bootwait is Disable`, and boot into Xous OS from the `boot1` REPL.

---

## 5. Verification

- `cargo test -p humbled-signer`: **34 passed, 0 failed**
- `cargo test -p humbled-agent`: **19 passed, 0 failed**
- `pnpm --dir apps/web2 check`: **0 errors, 0 warnings**
- Live hardware verification (`/dev/cu.usbmodemZN1ZB03` + `/dev/cu.usbserial-0001`): ESP32 reported `BLE=connected | DABAO=online | STATUS=READY`.
