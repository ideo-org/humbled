# Humbled ESP32 Web Bridge Firmware

**Target:** Espressif ESP32 (Xtensa dual-core)  
**Framework:** ESP-IDF v5.x / v4.4+  
**Flash Layout:** 4MB Flash (1.5MB SPIFFS partition labeled `storage`)

---

## 1. Overview

This firmware turns an ESP32 into a dedicated visual challenge display bridge:
1. Mounts a `1.5 MB` SPIFFS partition containing pre-packaged `apps/web2` static assets.
2. Serves static HTML, JavaScript, and CSS via ESP-IDF's lightweight HTTP server (`esp_http_server`).
3. Relays REST API requests (`/api/challenge`, `/api/response`, `/api/cancel`) to the authoritative Humbled hardware signer over TCP.
4. Enforces embedded constraints: strict 404 for missing assets (no HTML fallback) and 64KB bounded input buffers.

---

## 2. Building and Flashing

Prerequisites: ESP-IDF installed and exported in shell environment (`get_idf`).

```bash
# 1. Package static assets into spiffs_root
python ../../tools/package-esp32-assets/package.py

# 2. Build firmware and SPIFFS image
idf.py build

# 3. Flash to connected ESP32 board
idf.py -p COM3 flash
```

---

## 3. Desktop Simulation Path

For continuous integration, VM testing, and environments without physical boards:
Use `sim/esp32/runner.py`, which implements the identical HTTP server, SPIFFS root asset serving, 404 enforcement, and backend bridge logic.
