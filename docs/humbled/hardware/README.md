# Hardware Setup, Pinout & Circuit Diagrams

Hardware reference for wiring, powering, and flashing **Baochip-1x (Dabao)** and the optional **ESP32-WROOM-32 BLE GATT Bridge**.

- **Baochip-1x / Dabao Reference Hub:** [`../../baochip/README.md`](../../baochip/README.md) (official docs, RTL, Xous OS, and silicon specs)
- **Interactive Dabao Pinout:** [baochip.github.io/dabao/pinout/](https://baochip.github.io/dabao/pinout/) (overlays for `GPIO`, `UART`, `SPI`, `I2C`, `PWM`, `ADC`, `SD`, and `BIO`)
- **macOS / Host USB-C Setup & Flashing:** [`docs/dabao/macos-dabao-setup.md`](../../dabao/macos-dabao-setup.md)
- **BLE GATT Bridge Specification:** [`docs/protocols/v1.1.0-ble-spec.md`](../../protocols/v1.1.0-ble-spec.md)
- **ESP32 Bridge Firmware:** [`firmware/esp32-ble-bridge/src/main.cpp`](../../../firmware/esp32-ble-bridge/src/main.cpp)

---

## 1. Electrical Warnings (Read Before Wiring)

> **3.3V Logic Only — NOT 5V Tolerant**
> - Baochip-1x / Dabao I/O pins operate strictly at **3.3V** (maximum ~3.63V, up to 12 mA drive).
> - Never connect `5V` / `VBUS` / `VIN` directly to Dabao `PB13`, `PB14`, `PC0`, or any GPIO pin.
> - Dabao I/O cells support internal pull-ups, but do **not** have native internal pull-downs.
> - Always share a common **`GND`** between the ESP32 and Baochip Dabao before powering either board over USB.

---

## 2. System Setup Diagrams

Humbled supports two physical hardware topologies:

```mermaid
flowchart LR
    subgraph Host["Host Workstation & Browser"]
        SSH["OpenSSH (ssh / ssh-add / git)"]
        Agent["humbled-agent (IPC + HTTP :44556 / :9999)"]
        Signer["humbled-signer (--serial auto: HID first, CDC fallback)"]
        Web["apps/web2 (Chrome WebHID / Web Bluetooth / Local UI)"]
        SSH <-->|Named Pipe / Unix Socket| Agent
        Agent <-->|HMBL TCP :44555| Signer
        Web <-->|HTTP| Agent
    end

    subgraph ModeA["Mode A: Direct USB-C (Zero Wiring)"]
        DabaoA["Baochip-1x Dabao (humbled-enclave)"]
    end

    subgraph ModeB["Mode B: Wireless BLE Bridge"]
        ESP32["ESP32-WROOM-32 (esp32dev) Untrusted Relay"]
        DabaoB["Baochip-1x Dabao (humbled-enclave)"]
        ESP32 <-->|"3.3V UART2 (1,000,000 baud 8N1)"| DabaoB
    end

    Signer <-->|"USB HID 64B (0x1D50:0x6197)"| DabaoA
    Web <-->|"Chrome WebHID (0xF1D0)"| DabaoA
    Web <-->|"BLE GATT (Humbled-ESP32-BLE)"| ESP32
```

### Mode A — Direct USB-C (Zero Wiring)
Plug the **Baochip-1x Dabao** directly into your laptop over USB-C. No jumper wires, breadboard, or ESP32 are required. `humbled-signer` (`--serial auto`) and Chrome **WebHID** (`apps/web2`) communicate over binary 64-byte **USB HID (`HMBL-HID` v1)** (`VID=0x1D50`, `PID=0x6197`, `UsagePage=0xF1D0`) with CDC-ACM serial fallback. See [`docs/dabao/macos-dabao-setup.md`](../../dabao/macos-dabao-setup.md) for firmware building (`just bao-build`), UF2 flashing (`just bao-deploy`), and `humbled` CLI setup.

### Mode B — Wireless BLE GATT via ESP32-WROOM-32
The ESP32 acts as an **untrusted BLE GATT <-> UART2 relay** (`Humbled-ESP32-BLE`), forwarding length-prefixed `HMBL` frames between Chrome Web Bluetooth (`apps/web2`) and the Baochip Dabao's `_humbled-enclave-uart2_` listener (`PB13`/`PB14`). Private keys and `1P*` authorization remain exclusively inside the Dabao (`HB03` KEK-sealed RRAM slots `199..264`).

---

## 3. Circuit & Wiring Diagram (ESP32 <-> Baochip Dabao)

```text
  +---------------------------+               +---------------------------+
  |     ESP32-WROOM-32        |               |    Baochip-1x (Dabao)     |
  |      (board: esp32dev)    |               |    (3.3V Logic ONLY!)     |
  |                           |               |                           |
  |  GPIO 4  (D4 / UART2 TX)  |-------------->| PB13  (UART2_RX / BIO13)  |
  |                           |  3.3V TTL     |                           |
  |  GPIO 2  (D2 / UART2 RX)  |<--------------| PB14  (UART2_TX / BIO14)  |
  |                           |  1,000,000    |                           |
  |  GPIO 15 (D15)            |<------------->| PC0   (Auxiliary Signal)  |
  |                           |  8N1          |                           |
  |  GND                      |<------------->| GND   (Common Ground)     |
  |                           |               |                           |
  |  [USB-C / 5V Power]       |               | [USB-C / 3.3V Power]      |
  +---------------------------+               +---------------------------+
             ^                                               ^
             | BLE GATT                                      |
             v                                      Xous Signer Enclave
   Browser (Web Bluetooth)
```

### Pin-to-Pin Wiring Table

| ESP32-WROOM-32 (`esp32dev`) | Direction | Baochip Dabao (`bao1x`) | Function / Notes |
|---|---|---|---|
| `GPIO 4` (`D4`, TX) | `--->` | `PB13` (`UART2_RX`) | Host/BLE to Dabao serial RX (`3.3V` TTL) |
| `GPIO 2` (`D2`, RX) | `<---` | `PB14` (`UART2_TX`) | Dabao to Host/BLE serial TX (`3.3V` TTL) |
| `GPIO 15` (`D15`) | `<-->` | `PC0` | Auxiliary / handshake GPIO |
| `GND` | `<-->` | `GND` | Mandatory common ground reference |

### Serial & BLE Parameters

| Parameter | Value | Source |
|---|---|---|
| **UART Port & Baud** | `UART2` @ `1,000,000` baud (`8N1`) | `firmware/esp32-ble-bridge/src/main.cpp` (`DABAO_UART_BAUD`) |
| **Byte Pacing** | `1` byte / `3 ms` (`15 ms` after `\r` flush) | Prevents Xous `Uart2` RX IRQ overrun |
| **BLE Device Name** | `Humbled-ESP32-BLE` | `BLE_DEVICE_NAME` |
| **BLE Service UUID** | `7a540001-686d-626c-6564-313130000001` | [`docs/protocols/v1.1.0-ble-spec.md`](../../protocols/v1.1.0-ble-spec.md) |
| **RX Char UUID** | `7a540001-686d-626c-6564-313130000002` | Write / Write Without Response (`512 B` chunks, `4096 B` max frame) |
| **TX Char UUID** | `7a540001-686d-626c-6564-313130000003` | Notify / Read |
| **STATUS Char UUID** | `7a540001-686d-626c-6564-313130000004` | Read / Notify (`DEVICE_ABSENT` / online state) |

---

## 4. Flashing & Bring-Up

### Flash the ESP32 BLE Bridge
Configuration is defined in [`firmware/esp32-ble-bridge/platformio.ini`](../../../firmware/esp32-ble-bridge/platformio.ini) (`platform = espressif32`, `board = esp32dev`, `huge_app.csv`):

> **GPIO 2 (`D2`) Strapping Warning:** While flashing the ESP32, **disconnect ESP32 `D2` (`GPIO 2`) from Baochip `PB14`**. Because `PB14` idles HIGH (3.3V), leaving it connected interferes with ESP32 bootloader strapping and causes `esptool` flash failures. Reconnect `D2 <-> PB14` after flashing finishes.

```bash
just deploy-esp32
# Or directly via PlatformIO:
cd firmware/esp32-ble-bridge
pio run -t upload
pio device monitor -b 115200
```

### Build, Flash & Reset Baochip Dabao (`humbled-enclave`)
```bash
just setup-riscv   # One-time RISC-V Xous toolchain + SemVer tag
just bao-build     # Compile loader.uf2, xous.uf2, apps.uf2 (standalone humbled-enclave)
just bao-deploy    # Flash UF2 images in PROG bootloader mode (preserves Slot 3 dev.key)
just bao-reset     # Erase/reset enclave state via USB HID Opcode::ResetEnclave
```
Follow [`docs/dabao/macos-dabao-setup.md`](../../dabao/macos-dabao-setup.md) for detailed macOS/host verification steps.

> **Hardware Caution:** Do **not** revoke `Slot 3` on developer Dabao boards unless intentionally locking down production silicon — revoking `Slot 3` permanently prevents flashing custom developer images.
