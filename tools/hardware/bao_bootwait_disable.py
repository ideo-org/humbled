#!/usr/bin/env python3
"""Disable `bootwait` in the Baochip `boot1` REPL and boot into Xous OS."""

from __future__ import annotations

import argparse
import glob
import sys
import time
import serial


def find_baochip_port() -> str | None:
    candidates = sorted(glob.glob("/dev/cu.usbmodem*") + glob.glob("/dev/ttyACM*"))
    return candidates[0] if candidates else None


def read_available(ser: serial.Serial, wait_s: float = 0.35) -> str:
    time.sleep(wait_s)
    buf = bytearray()
    while ser.in_waiting:
        buf.extend(ser.read(ser.in_waiting))
        time.sleep(0.05)
    if not buf:
        buf.extend(ser.read(2048))
    return buf.decode("utf-8", errors="replace")


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Disable bootwait in Baochip boot1 REPL and boot Xous OS."
    )
    parser.add_argument("--port", default="", help="Explicit serial device (e.g. /dev/cu.usbmodemZN1ZB01)")
    args = parser.parse_args()

    port = args.port or find_baochip_port()
    if not port:
        print("[ERROR] No Baochip serial port detected (/dev/cu.usbmodem* or /dev/ttyACM*).", file=sys.stderr)
        return 1

    print(f"[INFO] Connecting to Baochip on {port}...")
    with serial.Serial(port, 1_000_000, timeout=0.5) as ser:
        ser.reset_input_buffer()
        ser.write(b"bootwait check\r")
        ser.flush()
        out = read_available(ser)
        print(out, end="" if out.endswith("\n") else "\n")

        if "bootwait is" not in out:
            print(
                f"[ERROR] {port} did not respond with a boot1 `bootwait` status (is it already booted into Xous?).",
                file=sys.stderr,
            )
            return 1

        ser.write(b"bootwait disable\r")
        ser.flush()
        disable_out = read_available(ser)
        if disable_out.strip():
            print(disable_out, end="" if disable_out.endswith("\n") else "\n")

        ser.write(b"bootwait check\r")
        ser.flush()
        verify_out = read_available(ser)
        print(verify_out, end="" if verify_out.endswith("\n") else "\n")

        if "Disable" not in verify_out:
            print("[ERROR] Failed to confirm `bootwait is Disable`.", file=sys.stderr)
            return 1

        print("[INFO] Issuing `boot` to start Xous OS...")
        try:
            ser.write(b"boot\r")
            ser.flush()
        except serial.SerialException:
            pass

    print("[OK] bootwait disabled and Xous boot issued.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
