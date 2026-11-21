# Humbled ESP32 Embedded Simulation & Bridge Guide (v0.3)

**Component:** `sim/esp32` & `firmware/esp32-web-bridge`  
**Target:** ESP32 Microcontroller (Simulated on Windows VM & Real Xtensa Hardware)  
**Storage:** 1.5 MB SPIFFS Flash Partition (`storage`)

---

## 1. Architectural Role

The ESP32 acts strictly as:
1. **Static Asset Host:** Delivers `apps/web2` pre-built HTML, CSS, and JS bundles to client web browsers from flash storage (SPIFFS).
2. **Communication Relay:** Passes REST API queries (`/api/challenge`, `/api/response`, `/api/cancel`) across the transport boundary to the Humbled authoritative signer microkernel.

### Security Guarantees
- The ESP32 holds **zero** cryptographic keys.
- The ESP32 does **not** evaluate challenge correctness.
- The ESP32 cannot generate or approve signatures independently.
- All signing authority remains inside the authoritative backend.

---

## 2. Flash Budget & SPIFFS Layout

The ESP-IDF partition table (`partitions.csv`) allocates 1.5 MB (`1,572,864 bytes`) to SPIFFS:

```csv
# ESP-IDF Partition Table for Humbled ESP32 Web Bridge
# Name,   Type, SubType, Offset,  Size, Flags
nvs,      data, nvs,     0x9000,  0x6000,
phy_init, data, phy,     0xf000,  0x1000,
factory,  app,  factory, 0x10000, 0x180000,
storage,  data, spiffs,  0x190000,0x180000,
```

### Static Build Sizing & Utilization
| Asset Type | Uncompressed Size | Gzip Size | SPIFFS Utilization |
|---|---|---|---|
| CSS Stylesheet (`0.D_dPsYuO.css`) | 66.9 KB | 10.2 KB | 4.25% |
| JavaScript Chunks (`_app/immutable/*`) | 160.1 KB | 48.3 KB | 10.18% |
| HTML & Manifests (`index.html`, etc.) | 2.5 KB | 1.1 KB | 0.16% |
| **Total Web2 Bundle** | **229.5 KB** | **59.6 KB** | **14.59% (Budget: 1.5 MB)** |

Static asset packaging is automated via:
```powershell
python tools/package-esp32-assets/package.py
```
This tool validates that total asset size does not exceed the 1.5 MB budget, generates SHA-256 integrity hashes, and creates `sim/esp32/fixtures/manifest.json`.

---

## 3. Desktop Simulator (`sim/esp32/runner.py`)

To enable testing on developer machines and headless VMs without physical ESP32 boards:
- `sim/esp32/runner.py` replicates the HTTP server and bridge behavior of the embedded firmware.
- Features:
  - Serves assets directly from `sim/esp32/fixtures/spiffs_root/`.
  - Injects embedded diagnostics headers (`X-ESP32-Simulation: true`, `X-ESP32-Device: ESP32-WROOM-32`).
  - Enforces strict FR-08 404 responses for missing assets.
  - Enforces 64 KB payload bounds (`MAX_PAYLOAD_LEN`).
  - Provides `/api/esp32/diagnostics` endpoint for telemetry.

### Running the Simulator
```powershell
python sim/esp32/runner.py --port 8080 --signer 127.0.0.1:44555
```

---

## 4. Hardware Migration Path

The firmware in `firmware/esp32-web-bridge/` is ready for real ESP32 hardware:
1. Connect ESP32 via USB (e.g. `COM3`).
2. Run `tools/package-esp32-assets/package.py` to populate SPIFFS assets.
3. Build and flash with ESP-IDF:
   ```bash
   cd firmware/esp32-web-bridge
   idf.py build
   idf.py -p COM3 flash
   ```
4. Configure Wi-Fi SSID and backend IP in menuconfig or via serial CLI.
