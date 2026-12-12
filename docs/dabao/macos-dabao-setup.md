# macOS Hardware & Host Setup Guide (Baochip Dabao)

This guide covers everything required to connect, flash, monitor, and run **Baochip-1x (Dabao)** hardware and the **Humbled** host stack on **macOS** (Apple Silicon & Intel).

---

## 1. Drivers on macOS

**No third-party kernel drivers or kernel extensions (kexts) are required.**

The **Baochip Dabao** (`bao1x` RISC-V SoC) uses standard USB device classes supported natively by macOS:

| Interface | Mode | macOS Native Driver | Resulting Device / Mount |
|---|---|---|---|
| **USB HID (`HMBL-HID`)** | Primary `humbled-enclave` RPC (`0x1D50:0x6197`, `UsagePage=0xF1D0`) | Built-in `IOHIDManager` / `AppleUserUSBHostHIDDevice` | Accessed via `hidapi` (`--serial hid` / `auto`) & Chrome **WebHID** |
| **USB Mass Storage** | UF2 Bootloader (`PROG` held on plug-in) | Built-in USB MSC | `/Volumes/BAOCHIP` (or `ALTCHIP`) |
| **USB CDC-ACM** | Serial Console / `boot1` / Fallback | Built-in `AppleUSBCDC` / `AppleUSBACM` | `/dev/cu.usbmodem*` |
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

### B. Rust Toolchain & Xous RISC-V Target
If you are building Humbled host binaries (`cargo build --workspace`) or standalone `humbled-enclave` Baochip/Xous firmware from source:

```bash
just setup-riscv
```
This installs the Xous RISC-V toolchain (`cargo xtask install-toolkit`), provisions the required annotated SemVer tag in `lib/xous-core`, and adds `wasm32-unknown-unknown`.

To build the firmware (`loader.uf2`, `xous.uf2`, and standalone `humbled-enclave` `apps.uf2`):

```bash
just bao-build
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
   - **Recommended (`just bao-deploy`, uses `uf2send.py` and avoids macOS FAT32 UMS buffering stalls):**
     ```bash
     just bao-deploy
     ```
   - **Alternative (manual `uf2send.py` invocation):**
     ```bash
     REL_DIR="lib/xous-core/target/riscv32imac-unknown-xous-elf/release"
     PORT=$(ls /dev/cu.usbmodem* | head -n1)
     for img in loader.uf2 xous.uf2 apps.uf2; do
       uv run --with pyserial --with progressbar2 \
         python3 lib/xous-core/bao1x-boot/uf2send.py "$REL_DIR/$img" --port "$PORT"
     done
     ```
   - **Alternative (USB Mass Storage):** Copy one `.uf2` at a time to `/Volumes/BAOCHIP/` and run `sync`.
5. Boot into Xous OS (either tap `RESET` without holding `PROG`, or send `boot\r` over the `boot1` serial port; `flash_dabao.sh` sends `boot\r` automatically):
   ```bash
   uv run --with pyserial python3 -c "import serial; s=serial.Serial('/dev/cu.usbmodemZN1ZB01', 1000000); s.write(b'boot\r'); s.close()"
   ```
   *(Note: After booting Xous, `humbled-enclave` exposes USB HID `0x1D50:0x6197` (`UsagePage=0xF1D0`) alongside the CDC-ACM device `/dev/cu.usbmodem*`.)*

> **Resetting Enclave State on v2:** Because `humbled-enclave` runs standalone (outside `dabao-console`), use `just bao-reset` (which issues USB HID `Opcode::ResetEnclave`) rather than `dabao-console` text commands.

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
    IdentityFile ~/.ssh/humbled.pub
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

### Option A: `humbled` CLI (Recommended — USB HID First with CDC-ACM Fallback)
```bash
just install-dev
humbled start     # Probes USB HID (0x1D50:0x6197) first, falls back to CDC-ACM
# Or run in background:
humbled daemon
```
Then open `http://127.0.0.1:44556/onboarding` (or `https://app.humbled.ideomind.org/onboarding`) to complete `1P*` onboarding (`HB03` KEK seals your key in RRAM so you never re-enter your passphrase after reboot).

### Option B: `just stack-up` / `Taskfile.yml`
```bash
just stack-up    # Starts signer + agent + web2 UI on http://127.0.0.1:9999/
just stack-down  # Stops signer + agent and removes /tmp/humbled-ssh-agent.sock
```

### Option C: Manual Launch (USB HID / CDC-ACM + Built-in `web2` Host)
```bash
# 1. Build workspace binaries and web2 static bundle
cargo build --workspace
just web-build

# 2. Start the Signer attached to physical Dabao silicon (--serial auto prefers USB HID)
./target/debug/humbled-signer --listen 127.0.0.1:44555 --serial auto &

# 3. Start the Native SSH Agent with built-in HTTP bridge (--transport usb for USB-only isolation, or 'both')
./target/debug/humbled-agent \
  --signer 127.0.0.1:44555 \
  --socket /tmp/humbled-ssh-agent.sock \
  --http-listen 127.0.0.1:44556 \
  --web-dir apps/web2/build \
  --transport usb &
```

When connecting via `humbled ssh humbled` (or stock `ssh humbled`), the terminal displays a single-use 6-digit PIN and opens `/oauth/device?code=XXXXXX`. The code is **not burned on load** — click **Connect & Authorize** in the browser to claim the session once in Dabao OWC memory and complete the `1P*` visual verification matrix (per-round rotated legend across 16+ hues / CVD-safe mode).

### Verify Agent & SSH Login
```bash
SSH_AUTH_SOCK=/tmp/humbled-ssh-agent.sock ssh-add -l
# Expected before onboarding: 256 SHA256:... dabao@humbled-chip (ED25519)
# Expected after onboarding:  256 SHA256:... enterprise@humbled-chip (ED25519)

ssh humbled
```
