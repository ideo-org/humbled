# Lab Report EXP-004: ESP32 BLE GATT Bridge, `PC0 <-> 3V3` Brownout & NVS/PHY Recovery

**Date:** 2026-12-02 to 2026-12-03  
**Hardware:** ESP32-D0WD-V3 (`Humbled-ESP32-BLE`) + Baochip Dabao + MacBook CoreBluetooth  
**Spec:** [docs/v1.1.0-ble-spec.md](../../docs/v1.1.0-ble-spec.md)

---

## 1. Aim
Implement and verify the v1.1.0 BLE GATT service (`7a540001-686d-626c-6564-313130000001`) on the ESP32 so a MacBook / Chrome Web Bluetooth client can send `HMBL` frames over BLE, relay them to Baochip Dabao over `UART2`, and receive real silicon signatures back over BLE.

## 2. Hypothesis
1. Arduino-ESP32 4.0.0 (`BLE.h`) will expose `RX` (`...0002`), `TX` (`...0003`), and `STATUS` (`...0004`) GATT characteristics.
2. Connecting `PC0` on Dabao to `3V3` on ESP32 will allow Dabao to power or coexist with ESP32 without affecting BLE.

## 3. Apparatus & Setup
- `firmware/esp32-ble-bridge/platformio.ini` (`espressif32@9.0.0`, `BLE @ 4.0.0`)
- `firmware/esp32-ble-bridge/src/main.cpp`
- BLE GATT test runner: `tests/hardware/test_esp32_ble_gatt.py` (`bleak` / macOS CoreBluetooth)

## 4. Procedure
1. Built and flashed the initial BLE GATT server and inspected services via `bleak`.
2. Fixed characteristic permissions and tested with `PC0 <-> 3V3` connected.
3. Disconnected `PC0 <-> 3V3`, diagnosed persistent crash with `xtensa-esp32-elf-addr2line`, and ran `pio run -t erase` + `pio run -t upload`.
4. Reconnected `GND <-> GND`, `D4 -> PB13`, `D2 <- PB14` and ran `uv run --with bleak python3 tests/hardware/test_esp32_ble_gatt.py --sign-test`.

## 5. Observation
- **BLE Characteristic Validation:**
  - Creating `RX` with `BLEProperty::Write | BLEProperty::WriteNR` and `BLEPermission::ReadWriteOpen` caused Arduino-ESP32 4.0.0 to silently omit `...0002` from the GATT table. Changing permission to `BLEPermission::WriteOpen` exposed all three characteristics.
- **Brownout & NVS/PHY Corruption (`PC0 <-> 3V3`):**
  - With `PC0 <-> 3V3` connected, ESP32 entered an infinite reset loop at `BLE.begin()`:
    `E BOD: Brownout detector was triggered` (`rst:0x3 (SW_RESET)`).
  - After disconnecting `PC0 <-> 3V3` and bypassing `RTC_CNTL_BROWN_OUT_REG`, ESP32 crashed inside RF calibration (`Guru Meditation Error: Core 1 panic'ed (LoadProhibited)` at `PC: 0x4016f346`):
    `txcal_debuge_mode` $\rightarrow$ `txiq_cal_init`.
  - Running `pio run -t erase` (full 4 MB flash erase) followed by re-upload eliminated the panic immediately.
- **End-to-End BLE Signing Pass:**
  ```text
  [FOUND] Humbled-ESP32-BLE (7AC33E2E-E30D-8682-2FA9-AD7DE02725B0)
  [STATUS] READY
  [PING] status=0 req_id=1 resp={'ok': True, 'bridge': 'esp32-ble', 'dabao_online': True}
  [VERSION] status=0 req_id=2 resp={'name': 'humbled-esp32-ble', 'version': '1.1.0', 'dabao_online': True}
  [PUBKEY] status=0 resp={'ok': True, 'status': 'READY', 'owc': 1, 'pub_hex': '8514cf45...'}
  [SIGN] status=0 resp={'ok': True, 'sig_line': 'HUMBLED_SIG:636d89c3...:2:3ae89037'}
  [ALL PASS] Full Browser/Mac -> BLE GATT -> ESP32 -> UART2 -> Dabao Silicon Signing Verified!
  ```

## 6. Inference
1. **Mistake 1 (GPIO as power rail):** `PC0` is a digital GPIO (~4–12 mA max), not a power rail. Tying it to ESP32 `3V3` dragged down the supply during the ~150–300 mA BLE RF startup spike, causing brownout resets.
2. **Mistake 2 (Assuming disconnect alone repairs flash state):** Repeated brownout resets during `BLE.begin()` corrupted the ESP32's NVS / PHY calibration sector in flash, causing `txiq_cal_init` to panic even after removing the bad wire. A full `erase-flash` is required to recover corrupted RF calibration sectors.
3. **API Rule:** In Arduino-ESP32 4.0.0, `BLEProperty` and `BLEPermission` must match strictly (write-only characteristics require `BLEPermission::WriteOpen`, not `ReadWriteOpen`).

## 7. Outcome
**PASS.** Full **MacBook $\xrightarrow{\text{BLE GATT}}$ ESP32 $\xrightarrow{\text{UART2}}$ Baochip Dabao Silicon** `OP_PING`, `OP_GET_VERSION`, `OP_GET_PUBLIC_KEY`, and `OP_SIGN` verified end-to-end.
