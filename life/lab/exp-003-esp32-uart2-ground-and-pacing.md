# Lab Report EXP-003: ESP32-to-Dabao `UART2` (`1,000,000` Baud) Pacing, Grounding & Strapping Pins

**Date:** 2026-12-02 to 2026-12-03  
**Hardware:** ESP32-D0WD-V3 (`/dev/cu.usbserial-0001`) + Baochip Dabao (`/dev/cu.usbmodemZN1ZB03`)  
**Connection:** `D4 (GPIO 4 TX) -> PB13 (RX)`, `D2 (GPIO 2 RX) <- PB14 (TX)`, `GND <-> GND`, `1,000,000` baud 8N1

---

## 1. Aim
Establish reliable bidirectional `1,000,000` baud UART communication between the ESP32 (`Serial2`) and Baochip Dabao (`Uart2` on `PB13`/`PB14`) so the ESP32 can send `humbled` console commands and parse silicon responses.

## 2. Hypothesis
Because `dabao_serial.rs` works reliably over USB CDC-ACM with 8-byte chunks and `3ms` delays, sending 8-byte chunks over ESP32 `Serial2` at `1,000,000` baud without a dedicated `GND` jumper (relying on shared MacBook USB ground) will also work.

## 3. Apparatus & Setup
- Firmware: `firmware/esp32-ble-bridge/src/main.cpp`
- Baochip `xous-log` (`services/xous-log/src/platform/bao1x/implementation.rs`): `Uart2` RX interrupt reads 1 byte per IRQ and forwards via Xous IPC to `keyboard_bouncer`.

## 4. Procedure
1. Tested 8-byte `Serial2.write` bursts without a direct `GND <-> GND` jumper while monitoring Dabao USB console.
2. Updated `dabao_send_paced()` to 1-byte writes with `3ms` delay and re-tested without `GND <-> GND`.
3. Added a leading `\r` flush before each command, plus a direct `GND <-> GND` jumper wire.
4. Observed `esptool` flashing behavior while `D2` (`GPIO 2`) and `D15` (`GPIO 15`) were connected to Dabao.

## 5. Observation
- **Trial 1 (8-byte bursts, no direct `GND`):**
  - Dabao console received truncated command:
    `[console] hei` (dropped 9 of 12 bytes from `"humbled info"`).
- **Trial 2 (1-byte `3ms` pacing, no direct `GND`):**
  - Full command arrived, **but** spurious `0xFF` (`ÿ`) bytes appeared mid-stream:
    `[console] humbled infoÿ` and `[console] humÿbled info`.
- **Trial 3 (1-byte `3ms` pacing + leading `\r` + direct `GND <-> GND`):**
  - Zero `0xFF` glitches; Dabao responded cleanly with `HUMBLED_INFO:...` and `HUMBLED_SIG:...`.
- **Flashing with `D2`/`D15` connected:**
  - `esptool` failed with:
    `WARNING: Failed to communicate with the flash chip, read/write operations will fail. Try checking the chip connections or removing any other hardware connected to IOs.`
  - Removing `D2`/`D15` during flashing allowed `esptool` to write and verify cleanly.

## 6. Inference
1. **Mistake 1 (Burst size on hardware UART):** USB CDC-ACM buffers packets in USB endpoint RAM, whereas Dabao's physical `Uart2` RX services 1 byte per interrupt. At `1,000,000` baud (10 µs/byte), an 8-byte burst overruns `Uart2` RX before Xous dispatches the IRQ. **1-byte `3ms` pacing** is required for physical `UART2`.
2. **Mistake 2 (Skipping `GND <-> GND`):** At `1,000,000` baud (1 µs/bit), returning ground current through two separate USB cables and a host hub introduces ground-bounce noise that injects `0xFF` framing glitches. A direct **`GND <-> GND` jumper** is mandatory.
3. **Mistake 3 (Strapping pins during upload):** `GPIO 2` (`D2`) and `GPIO 15` (`D15`) are ESP32 boot/flash strapping pins. Leaving them driven by external hardware blocks `esptool` flash communication (must disconnect during upload, or use non-strapping UART pins such as `GPIO 16`/`GPIO 17` on future revisions).

## 7. Outcome
**PASS.** With 1-byte `3ms` pacing, leading `\r`, and `GND <-> GND`, `UART2` between ESP32 and Baochip Dabao operates cleanly at `1,000,000` baud.
