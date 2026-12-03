# Humbled Hardware Lab Records (`life/lab`)

Structured engineering lab reports documenting the physical **Baochip-1x (Dabao)** and **ESP32** hardware experiments, failures, root causes, and verified outcomes.

| Experiment | Title | Key Lesson | Status |
|---|---|---|---|
| [EXP-001](exp-001-dabao-uf2-flashing.md) | Baochip Dabao UF2 Flashing on macOS (`boot1` UMS vs. `uf2send.py`) | `boot1` does not auto-reboot on UF2 writes; macOS FAT32 UMS stalls on large writes; serial `uf2send.py` + `boot\r` is deterministic. | **Solved & Verified** |
| [EXP-002](exp-002-dabao-usb-ssh-signing.md) | Physical Dabao Silicon SSH Signing & `Slot 3` Safety | `LOCAL_PEERPID` TTY printing + `web2` + `--hardware` signs real OpenSSH logins on silicon; `Slot 3` must never be revoked. | **Solved & Verified** |
| [EXP-003](exp-003-esp32-uart2-ground-and-pacing.md) | ESP32 $\leftrightarrow$ Dabao `1,000,000` Baud `UART2` Pacing, Grounding & Strapping Pins | 1-byte `3ms` pacing prevents Xous `Uart2` RX IRQ overrun; direct `GND <-> GND` stops `0xFF` glitches; unplug `D2`/`D15` during `esptool` flash. | **Solved & Verified** |
| [EXP-004](exp-004-esp32-ble-gatt-and-brownout.md) | ESP32 BLE GATT Bridge, `PC0 <-> 3V3` Brownout & NVS/PHY Recovery | Never tie `3V3` to GPIO `PC0` (`E BOD` loop); brownout resets corrupt PHY cal in NVS (`txiq_cal_init` panic), fixed by `erase-flash`. | **Solved & Verified** |
