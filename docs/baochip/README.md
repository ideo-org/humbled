# Baochip-1x & Dabao Reference Hub

Upstream reference links and architectural notes for the **Baochip-1x** RISC-V (`RV32`) SoC and the **Dabao** evaluation board, maintained here so contributors and AI agents have a single starting point for silicon, pinout, and Xous OS details.

For **Humbled-specific** wiring, circuit diagrams, host setup, and firmware customization, see the cross-references below:
- **Humbled Wiring & Circuit Diagrams:** [`../humbled/hardware/README.md`](../humbled/hardware/README.md)
- **Dabao Host & Simulator Guides:** [`../dabao/macos-dabao-setup.md`](../dabao/macos-dabao-setup.md), [`../dabao/simulator-bringup.md`](../dabao/simulator-bringup.md), [`../dabao/hosted-development.md`](../dabao/hosted-development.md)
- **Enterprise Firmware Customization:** [`../humbled/enterprise-firmware-customization.md`](../humbled/enterprise-firmware-customization.md)
- **Dabao Hackathon Hub:** [`../hackathon/README.md`](../hackathon/README.md)

---

## Official Baochip & Dabao Resources

| Resource | URL | What It Covers |
|---|---|---|
| **Baochip Home** | [baochip.com](https://baochip.com) | Project overview, hardware purchasing, and Dabao board guides |
| **Interactive Dabao Pinout** | [baochip.github.io/dabao/pinout/](https://baochip.github.io/dabao/pinout/) | Visual front/rear pinout with overlays for `GPIO`, `UART`, `SPI`, `I2C`, `PWM`, `ADC`, `SD`, and `BIO` |
| **Coder's Guide to Baochip-1x** | [baochip.github.io/baochip-1x](https://baochip.github.io/baochip-1x) | SoC block diagrams, UDMA/UART/I2C/SPI peripherals, cryptoprocessors, and memory map |
| **Baochip-1x RTL & Docs** | [github.com/baochip/baochip-1x](https://github.com/baochip/baochip-1x) | Open-source SystemVerilog RTL, VexRiscv config, and peripheral docs |
| **Dabao Board Hardware** | [github.com/baochip/dabao](https://github.com/baochip/dabao) | KiCad schematics, PCB layout, and board design files |
| **Xous OS Core** | [github.com/betrusted-io/xous-core](https://github.com/betrusted-io/xous-core) | Pure-Rust microkernel OS with MMU isolation ([`README-baochip.md`](https://github.com/betrusted-io/xous-core/blob/dev/README-baochip.md)) |
| **Devcon 8 Dabao Workshop** | [github.com/btchip/devcon8](https://github.com/btchip/devcon8) | Onboarding slides and examples for building apps on Dabao |

---

## Key Hardware & Electrical Notes

- **Architecture:** RISC-V (`RV32`) with MMU, BIO (Bao I/O co-processor), RRAM non-volatile storage, hardware TRNG, and OWC (one-way monotonic counters).
- **Logic Levels:** Strictly **3.3V** (max ~3.63V, up to 12 mA drive). **Not 5V tolerant** — never connect 5V logic directly to Dabao pins.
- **Pin Pulls:** Internal pull-ups are supported; internal pull-downs are not natively supported in hardware.
- **UART2 Pins Used by Humbled:** `PB13` (`UART2_RX` / `BIO13`) and `PB14` (`UART2_TX` / `BIO14`) at `1,000,000` baud (`8N1`). See [`../humbled/hardware/README.md`](../humbled/hardware/README.md) for the full ESP32 <-> Dabao circuit diagram.
- **Developer `Slot 3` Warning:** Developer boards keep `Slot 3` active so custom firmware images can be flashed. Revoking `Slot 3` permanently locks out custom developer images (see [`../audit/004-baochip-dev-chip-security-audit.md`](../audit/004-baochip-dev-chip-security-audit.md)).
