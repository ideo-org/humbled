#!/usr/bin/env bash
# Humbled Physical Baochip Dabao Flashing Script
#
# Flashes loader.uf2, xous.uf2, and apps.uf2 to physical Baochip-1x hardware in boot1.
# CRITICAL SAFETY: Slot 3 (dev.key) is preserved. NEVER revoke Slot 3.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORKSPACE_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
XOUS_RELEASE="$WORKSPACE_ROOT/.ai/references/xous-core/target/riscv32imac-unknown-xous-elf/release"
UF2SEND="$WORKSPACE_ROOT/.ai/references/xous-core/bao1x-boot/uf2send.py"

echo "================================================================================"
echo "Humbled Baochip Dabao Hardware Flasher (Dev Silicon Safe)"
echo "Target: Baochip-1x RISC-V SoC (Dabao Evaluation Board)"
echo "================================================================================"

# Verify safety
echo "[SAFETY] Slot 3 (dev.key) will NOT be modified or revoked."

# Find serial port
PORT=""
if [[ "$OSTYPE" == "darwin"* ]]; then
    PORT=$(ls -1 /dev/cu.usbmodem* 2>/dev/null | head -n 1 || true)
elif [[ "$OSTYPE" == "linux"* ]]; then
    PORT=$(ls -1 /dev/ttyACM* 2>/dev/null | head -n 1 || true)
fi

if [[ -z "$PORT" ]]; then
    echo "[!] No Baochip serial port detected (/dev/cu.usbmodem* or /dev/ttyACM*)."
    echo "[!] Please plug in Dabao while holding PROG button (or hold PROG and tap RESET)."
    exit 1
fi

echo "[INFO] Detected Baochip serial port: $PORT"

# Check if UF2 artifacts exist
for f in loader.uf2 xous.uf2 apps.uf2; do
    if [[ ! -f "$XOUS_RELEASE/$f" ]]; then
        echo "[ERROR] Missing firmware artifact: $XOUS_RELEASE/$f"
        echo "[HINT] Build firmware first: cd .ai/references/xous-core && cargo xtask dabao dabao-console --no-timestamp --kernel-feature debug-proc"
        exit 1
    fi
done

echo "[INFO] Flashing firmware artifacts via serial uf2send.py..."
for f in loader.uf2 xous.uf2 apps.uf2; do
    echo "--- Flashing $f ---"
    uv run --with pyserial --with progressbar2 python3 "$UF2SEND" "$XOUS_RELEASE/$f" --port "$PORT"
done

echo "[INFO] All 3 UF2 firmware images flashed successfully."
echo "[INFO] Booting Xous OS..."

# Send boot command to boot1 REPL
uv run --with pyserial python3 -c "
import serial, time
try:
    s = serial.Serial('$PORT', 1000000, timeout=1)
    s.write(b'boot\r')
    s.flush()
    time.sleep(0.5)
    s.close()
    print('[OK] Boot command issued.')
except Exception as e:
    print(f'[NOTE] Serial closed on reset: {e}')
" || true

echo "================================================================================"
echo "[SUCCESS] Dabao firmware flashed and booted into Xous OS!"
echo "================================================================================"
