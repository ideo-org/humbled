#!/usr/bin/env python3
import os
import sys
import time
import shutil

UF2_PATH = ".ai/references/xous-core/target/riscv32imac-unknown-xous-elf/release/dabao-humbled-all.uf2"
MOUNT_PATH = "/Volumes/BAOCHIP"

if not os.path.exists(UF2_PATH):
    print(f"Error: {UF2_PATH} does not exist", file=sys.stderr)
    sys.exit(1)

print(f"Waiting for {MOUNT_PATH} to mount...")
print("Hold PROG button and press RESET on Dabao (or hold PROG while plugging in USB).")

start = time.time()
while time.time() - start < 180:
    if os.path.exists(MOUNT_PATH) and os.path.isdir(MOUNT_PATH):
        print(f"\nFound {MOUNT_PATH}! Flashing unified image...")
        try:
            dest = os.path.join(MOUNT_PATH, "firmware.uf2")
            shutil.copyfile(UF2_PATH, dest)
            os.sync()
            print("Successfully written dabao-humbled-all.uf2! Chip will reboot automatically.")
            sys.exit(0)
        except Exception as e:
            print(f"Flash write error or reboot triggered: {e}")
            sys.exit(0)
    time.sleep(1)
    print(".", end="", flush=True)

print("\nTimed out waiting for /Volumes/BAOCHIP")
sys.exit(1)
