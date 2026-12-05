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

> [!CAUTION]
> **DEVELOPER BOARD SAFETY: NEVER REVOKE KEY SLOT 3 / NEVER RUN `lockdown`**
> On Baochip-1x development evaluation hardware, **Slot 3** contains the public `dev.key`. Key slot revocations in Baochip silicon are enforced by **irreversible hardware eFuses (OTP)**.
> - **NEVER** run `lockdown` or commands that increment revocation counters for `Slot 3`.
> - Revoking `Slot 3` permanently bricks custom developer builds on this silicon forever (unless you possess factory private keys for Slots 0–2).
> - Keep `audit` reporting `Stage: next stage -> key3: enabled`.

### Mode 1: UF2 Bootloader (Flashing Firmware)
1. **Hold down the `PROG` button** (closest to the USB-C connector on the Dabao board).
2. While holding `PROG`, **plug the USB-C cable into your Mac** (or tap `RESET` while holding `PROG`), then release `PROG`.
3. Verify that macOS mounted the bootloader drive and serial port:
   ```bash
   ls -la /Volumes/BAOCHIP /dev/cu.usbmodem*
   ```
4. **Flash firmware images (`loader.uf2`, `xous.uf2`, `apps.uf2`):**
   - **Recommended on macOS (reliable serial UF2 transfer, avoids macOS FAT32 UMS buffering stalls):**
     ```bash
     REL_DIR=".ai/references/xous-core/target/riscv32imac-unknown-xous-elf/release"
     PORT=$(ls /dev/cu.usbmodem* | head -n1)
     for img in loader.uf2 xous.uf2 apps.uf2; do
       uv run --with pyserial --with progressbar2 \
         python3 .ai/references/xous-core/bao1x-boot/uf2send.py "$REL_DIR/$img" --port "$PORT"
     done
     ```
   - **Alternative (USB Mass Storage):** Copy one `.uf2` at a time to `/Volumes/BAOCHIP/` and run `sync`.
5. Boot into Xous OS (either tap `RESET` without holding `PROG`, or send `boot\r` over the `boot1` serial port):
   ```bash
   uv run --with pyserial python3 -c "import serial; s=serial.Serial('/dev/cu.usbmodemZN1ZB01', 1000000); s.write(b'boot\r'); s.close()"
   ```
   *(Note: After booting Xous, USB re-enumerates to the application console port, e.g. `/dev/cu.usbmodemZN1ZB03`.)*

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

### Option B: Manual Launch (Direct USB to Baochip Dabao + Built-in `web2` Host, No ESP32 Required)
No physical ESP32 or LCD display is required when your Mac hosts the static `web2` bundle directly and communicates with Baochip Dabao over USB CDC-ACM (`--hardware`). You can keep both `/esp32` and `/usb` routes enabled (default) or pass `--transport usb` to disable ESP32 bridge routes and strictly enforce physical USB serial communication:

```bash
# 1. Build workspace binaries and web2 static bundle
cargo build --workspace
(cd apps/web2 && bun install && bun run build:static)

# 2. Start the Signer attached to physical Dabao silicon over USB (--hardware)
./target/debug/humbled-signer --listen 127.0.0.1:44555 --hardware --secret-char K &

# 3. Start the Native SSH Agent with built-in HTTP bridge (--transport usb for USB-only isolation, or 'both')
./target/debug/humbled-agent \
  --signer 127.0.0.1:44555 \
  --socket /tmp/humbled-ssh-agent.sock \
  --http-listen 127.0.0.1:9999 \
  --web-dir apps/web2/build \
  --transport usb &
```

When connecting via `humbled ssh humbled` (or stock `ssh humbled`), the terminal displays a single-use 6-digit PIN and opens `http://127.0.0.1:9999/oauth/device?code=XXXXXX`. The code is **not burned on load** — click **Connect & Authorize** in the browser to claim the session once in Dabao OWC memory and complete the visual verification matrix. Visit `http://127.0.0.1:9999/usb` at any time to check USB CDC-ACM status and toggle between Hybrid (`/esp32` + `/usb`) and Strict USB-Only modes.

> **Visual Challenge Defaults & Legend:**
> - Active Secret Character (when started with `--secret-char K`): **`K`** *(code default in `crates/protocol/src/lib.rs` `DEFAULT_SECRET_CHAR` is `'1'` if `--secret-char` is omitted)*.
> - Direction Legend (`default_direction_legend()`): **Yellow → `U` (Up)**, **Green → `D` (Down)**, **Blue → `R` (Right)**, **Red → `L` (Left)**, **Skip → `S`**.

### Verify Agent & SSH Login
```bash
SSH_AUTH_SOCK=/tmp/humbled-ssh-agent.sock ssh-add -l
# Expected: 256 SHA256:... dabao@humbled-chip (ED25519)

ssh humbled
```
