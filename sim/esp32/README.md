# Humbled ESP32 Embedded Simulator & Bridge

**Component:** `sim/esp32`  
**Purpose:** Simulates an ESP32 microcontroller hosting the Humbled v0.3 `apps/web2` static client from SPIFFS flash and bridging visual authentication requests to the authoritative Humbled signer microkernel.

---

## 1. Architecture & Capabilities

```
+-------------------------------------------------------------------------+
|                              Host Browser                               |
|              http://127.0.0.1:8080 (apps/web2 client UI)                |
+------------------------------------+------------------------------------+
                                     | HTTP (Static Assets & REST API)
                                     v
+-------------------------------------------------------------------------+
|                  Simulated ESP32-WROOM-32 Device                        |
|                                                                         |
|  [SPIFFS Flash Filesystem]                  [REST / HMBL Bridge]        |
|  - 1.5 MB Storage Partition                 - Strict 64 KB Payload Bound|
|  - Packaged SvelteKit Build                 - Relays /api/* Endpoints   |
|  - Strict 404 for Missing Assets            - No Signing Authority      |
+------------------------------------+------------------------------------+
                                     | TCP (Framed HMBL Wire Protocol)
                                     v
+-------------------------------------------------------------------------+
|                     Authoritative Humbled Signer                        |
|                127.0.0.1:44555 (Xous / Bao Simulation)                  |
|  - Owns Ed25519 Private Key                                             |
|  - Generates Visual Challenges                                          |
|  - Verifies Directional Inputs & Grants Single-Use Signatures           |
+-------------------------------------------------------------------------+
```

---

## 2. Quickstart & Usage

### Step 1: Package Static Assets into SPIFFS
```powershell
python tools/package-esp32-assets/package.py
```
This generates `sim/esp32/fixtures/spiffs_root/` and `manifest.json`. Total asset size is checked against the 1.5 MB budget.

### Step 2: Start the Simulated ESP32 Server
```powershell
python sim/esp32/runner.py --port 8080 --signer 127.0.0.1:44555
```

### Step 3: Verify Diagnostics Endpoint
```powershell
curl http://127.0.0.1:8080/api/esp32/diagnostics
```

Response:
```json
{
  "ok": true,
  "simulation": {
    "active": true,
    "target": "simulated",
    "device": "ESP32-WROOM-32",
    "firmware": "humbled-esp32-web-bridge-v0.3.0",
    "storage": "SPIFFS",
    "flash_budget_bytes": 1572864,
    "used_bytes": 229544,
    "file_count": 19,
    "utilization_pct": 14.59
  },
  "backend_bridge": {
    "signer_addr": "127.0.0.1:44555",
    "protocol_version": 1,
    "payload_limit_bytes": 65536
  }
}
```

---

## 3. Embedded Constraints & Invariants

1. **Storage Budget:** Total static assets must not exceed 1.5 MB (`1,572,864 bytes`). Current build: $\sim 230$ KB (14.6% utilization).
2. **Strict FR-08 Routing:** Missing `.js` or `.css` assets return HTTP 404 and never fallback to `index.html`.
3. **Payload Bounds:** Input buffers are capped at 64 KB (`MAX_PAYLOAD_LEN`).
4. **Zero Key Storage:** The ESP32 device stores zero private keys and cannot self-authorize sessions.

---

## 4. Hardware & Wokwi Simulation Path

- Real ESP-IDF C source code is provided in `firmware/esp32-web-bridge/`.
- Configuration files for Wokwi simulation (`wokwi.toml`, `diagram.json`, `partitions.csv`) are stored in `configuration/`.
- Note: Wokwi network simulation between virtual ESP32 and host loopback requires a paid Wokwi Club subscription for the Wokwi IoT Gateway (`host.wokwi.internal`). The desktop simulator (`runner.py`) provides zero-cost local execution for standard Windows VM environments.
