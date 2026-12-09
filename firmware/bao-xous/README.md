# Humbled Baochip-1x / Xous Enclave (`humbled-bao-xous`)

`firmware/bao-xous` exposes `DabaoConsoleEnclave` and `dispatch_humbled_line` for the Baochip-1x Xous `dabao-console` REPL, executing the entire `1P*` superposition state machine, TRNG chaff/challenges, and Ed25519 signing on-chip.

## Hardware Build Machine Steps

1. Ensure the Xous RISC-V target and PlatformIO are installed:
   - Rust target: `rustup target add riscv32imac-unknown-xous-elf`
   - ESP32 bridge: `pio` (PlatformIO Core)
2. Sync / verify the three `dabao-console` integration points inside `xous-core/apps-dabao/dabao-console/` (stored under `.ai/references/xous-core/` locally, which is gitignored):
   - `Cargo.toml`: path dependency `humbled-bao-xous = { path = "../../../../firmware/bao-xous" }`
   - `src/cmds.rs`: `mod humbled;` and `&mut humbled_cmd` registered in the REPL command list
   - `src/cmds/humbled.rs`: `HumbledCmd` wrapping `humbled_bao_xous::DabaoConsoleEnclave`
3. Compile Xous firmware (`apps.uf2`) from `xous-core`:
   ```bash
   cargo xtask compile-apps dabao-console
   ```
4. Build & flash the ESP32-C3 BLE bridge from `firmware/esp32-ble-bridge`:
   ```bash
   pio run -t upload
   ```
5. Provision non-volatile RRAM/PDDB seed & `OneWayCounter` slot on the target board image before production deployment.
