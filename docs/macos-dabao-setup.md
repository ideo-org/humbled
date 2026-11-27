# macOS Hardware & Host Setup Guide (Baochip Dabao)

This guide covers everything required to connect, flash, monitor, and run **Baochip-1x (Dabao)** hardware and the **Humbled** host stack on **macOS** (Apple Silicon & Intel).

---

## 1. Drivers on macOS

**No third-party kernel drivers or kernel extensions (kexts) are required.**

The **Baochip Dabao** (`bao1x` RISC-V SoC) uses standard USB device classes supported natively by macOS:

| Interface | Mode | macOS Native Driver | Resulting Device / Mount |
|---|---|---|---|
| **USB Mass Storage** | UF2 Bootloader (`PROG` held on plug-in) | Built-in USB MSC | `/Volumes/BAOCHIP` (or `ALTCHIP`) |
| **USB CDC-ACM** | Virtual Serial Console / REPL | Built-in `AppleUSBCDC` / `AppleUSBACM` | `/dev/cu.usbmodem*` |
| **External 3.3V UART** *(Optional)* | Physical debug pins (`PB13` RX / `PB14` TX) | Built-in Apple DriverKit FTDI / USB-Serial | `/dev/cu.usbserial*` |

---

## 2. Installing Required Tools (Homebrew, `uv`, Rust)

### A. Serial Monitor & Utilities (Homebrew)
Install `picocom` (clean serial monitor that exits without leaving zombie port locks like `screen`) and `socat` (optional TCP-to-UNIX socket bridge):

```bash
brew install picocom socat
```

*(Optional)* Install `go-task` if you want to use `Taskfile.yml` macOS tasks (`task dev:mac`, `task up:mac`, `task down:mac`):

```bash
brew install go-task
```

### B. Rust Toolchain & RISC-V Target
If you are building Humbled host binaries (`cargo build --workspace`) or Baochip/Xous firmware from source:

```bash
rustup update stable
rustup target add riscv32imac-unknown-none-elf
```

*(Optional, for firmware ELF/binary inspection & image generation)*:

```bash
cargo install cargo-binutils
rustup component add llvm-tools-preview
```

### C. Python Hardware & Serial Tools (`uv`)
Install `esptool` as an isolated CLI tool via `uv` (this also pulls in `pyserial` and `cryptography` for ESP32 bridge flashing):

```bash
uv tool install esptool
```

For running any Python serial or verification scripts directly without polluting global Python:

```bash
uv run --with pyserial <script.py>
```

---

## 3. Connecting & Verifying Dabao Hardware

### Mode 1: UF2 Bootloader (Flashing Firmware)
1. **Hold down the `PROG` button** (closest to the USB-C connector on the Dabao board).
2. While holding `PROG`, **plug the USB-C cable into your Mac**, then release `PROG`.
3. Verify that macOS mounted the bootloader drive:
   ```bash
   ls -la /Volumes/BAOCHIP
   ```
4. Copy the UF2 firmware images (`loader.uf2`, `xous.uf2`, `apps.uf2`) into `/Volumes/BAOCHIP`, then flush disk buffers before booting:
   ```bash
   cp loader.uf2 xous.uf2 apps.uf2 /Volumes/BAOCHIP/
   sync
   ```
5. Press `PROG` (or `RESET`) to boot into the firmware.

### Mode 2: Serial REPL & Debug Console
1. Verify macOS sees the USB device:
   ```bash
   ioreg -p IOUSB -l -w 0 | grep -i -E "baochip|dabao"
   # or inspect full USB tree:
   system_profiler SPUSBDataType
   ```
2. Find the serial device node:
   ```bash
   ls -l /dev/cu.usbmodem* /dev/cu.usbserial*
   ```
3. Connect at **1,000,000 baud (8N1)**:
   ```bash
   picocom -b 1000000 /dev/cu.usbmodem*
   ```
   > **Exiting `picocom`:** Press `Ctrl+A`, release, then press `Ctrl+X`.

*(Note: Physical UART debug pins `PB13` RX / `PB14` TX on Dabao also operate at 3.3V logic and 1,000,000 baud 8N1. Standard genuine FTDI 3.3V cables work natively on macOS.)*

---

## 4. Configuring Stock OpenSSH (`~/.ssh/config`)

Windows named pipes (`//./pipe/humbled-ssh-agent`) do **not** work on macOS. On macOS/Linux, `humbled-agent` natively listens on a POSIX UNIX domain socket at **`/tmp/humbled-ssh-agent.sock`** (configurable via `--socket` / `-S`).

Ensure your `~/.ssh/config` uses the UNIX domain socket path:

```ssh-config
Host humbled
    HostName <your-server-ip-or-host>
    User humbled-test
    IdentityAgent /tmp/humbled-ssh-agent.sock
    IdentityFile ~/.humbled/keys/demo.pub
    IdentitiesOnly yes
    StrictHostKeyChecking no
```

If using `ssh-add` or `ssh` directly in a terminal without `~/.ssh/config`:

```bash
export SSH_AUTH_SOCK="/tmp/humbled-ssh-agent.sock"
ssh-add -l
```

---

## 5. Running the Humbled Stack on macOS

### Option A: Using `Taskfile.yml`
```bash
task dev:mac     # Clean stale state, build Rust + web2, and start stack
task down:mac    # Stop services and remove /tmp/humbled-ssh-agent.sock
```

### Option B: Manual Launch
```bash
# 1. Build workspace binaries
cargo build --workspace

# 2. Start the Signer Microkernel
./target/debug/humbled-signer --listen 127.0.0.1:44555 --dabao --secret-char K &

# 3. Start the Web UI / Diagnostics Relay
python3 apps/web/server.py --port 9999 --signer 127.0.0.1:44555 --client web2 &

# 4. Start the Native SSH Agent on the macOS UNIX domain socket
./target/debug/humbled-agent \
  --signer 127.0.0.1:44555 \
  --socket /tmp/humbled-ssh-agent.sock \
  --web-ui http://127.0.0.1:9999 &
```

### Verify Agent & SSH Login
```bash
SSH_AUTH_SOCK=/tmp/humbled-ssh-agent.sock ssh-add -l
# Expected: 256 SHA256:... dabao@humbled-chip (ED25519)

ssh humbled
```
