# Humbled ESP32 BLE & Web Bridge Firmware

**Target:** ESP32-WROOM-32 (`XX5R69` 30-pin DevKit V1, Xtensa dual-core)  
**Framework:** ESP-IDF v5.x (NimBLE + ESP HTTP Server + UART2)  
**Flash Layout:** 4MB Flash (`1.5MB` SPIFFS partition labeled `storage`)

---

## 1. Overview

This firmware turns an **ESP32-WROOM-32 (`XX5R69`) 30-pin Wi-Fi + BLE** board into an untrusted wireless + visual challenge bridge:
1. Exposes NimBLE GATT service `7a540001-686d-626c-6564-313130000001` (`RX`, `TX`, `STATUS` characteristics, max chunk `512` B, max frame `4096` B).
2. Reassembles length-prefixed `HMBL` frames and forwards them over `UART2` (`TX=GPIO17`, `RX=GPIO16`, `1,000,000` baud) to Baochip Dabao / Xous (keeping strapping pins `GPIO0/2/5/12` untouched).
3. Mounts a `1.5 MB` SPIFFS partition containing pre-packaged `apps/web2` static assets and enforces FR-08 strict 404.
4. Currently uses open Just-Works pairing (`HUMBLED_BLE_OPEN_PAIRING 1`, `HMB-2026-015`) for M0 bring-up.

---

## 2. Building and Flashing

Prerequisites: ESP-IDF installed and exported (`get_idf`) with NimBLE enabled in `sdkconfig` (`CONFIG_BT_ENABLED=y`, `CONFIG_BT_NIMBLE_ENABLED=y`).

```bash
# 1. Package static assets into spiffs_root
python ../../tools/package-esp32-assets/package.py

# 2. Build firmware and SPIFFS image
idf.py build

# 3. Flash to connected 30-pin ESP32-WROOM-32 (XX5R69)
idf.py -p COM3 flash
```

---

## 3. Desktop Simulation Path (`sim/esp32/runner.py`)

For continuous integration, VM testing, and environments without physical boards:
`sim/esp32/runner.py` emulates both the HTTP/SPIFFS bridge and the BLE GATT `RX`/`TX`/`STATUS` chunking + raw `HMBL` forwarding endpoints (`/api/esp32/ble/status`, `/api/esp32/ble/rx`).
