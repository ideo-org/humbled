#!/usr/bin/env python3
import os
import sys
import time
import shutil
import glob

UF2_PATH = ".ai/references/xous-core/target/riscv32imac-unknown-xous-elf/release/dabao-humbled-all.uf2"
MOUNT_PATH = "/Volumes/BAOCHIP"

print("Hardware monitor started. Listening for Dabao (UF2/serial) and ESP32...")
sys.stdout.flush()

while True:
    # 1. Check for Dabao UF2 bootloader
    if os.path.exists(MOUNT_PATH) and os.path.isdir(MOUNT_PATH):
        print(f"\n[DABAO] Found {MOUNT_PATH}! Flashing unified image {UF2_PATH}...")
        sys.stdout.flush()
        try:
            dest = os.path.join(MOUNT_PATH, "firmware.uf2")
            shutil.copyfile(UF2_PATH, dest)
            os.sync()
            print("[DABAO] Write completed successfully! Rebooting...")
            sys.stdout.flush()
            time.sleep(3)
        except Exception as e:
            print(f"[DABAO] Flash write notification: {e}")
            sys.stdout.flush()

    # 2. Check for serial devices
    ports = glob.glob("/dev/cu.usb*")
    for p in ports:
        if "Bluetooth" in p or "Airbass" in p or "TW4" in p or "debug-console" in p:
            continue
        print(f"\n[USB DEVICE DETECTED] Port: {p}")
        sys.stdout.flush()

    time.sleep(1)
