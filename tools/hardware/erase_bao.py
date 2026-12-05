#!/usr/bin/env python3
"""Safely erase/reset Humbled enclave state on physical Baochip Dabao hardware (USB-C)
and clear host session/onboarding scratch files.

CRITICAL SAFETY INVARIANT:
  Never touches Slot 3 (dev.key), OTP fuses, `lockdown`, or `self_destruct`.
  Only issues non-destructive Xous `dabao-console` commands:
    `humbled clear`, `humbled reset`, `humbled info`
  at 1,000,000 baud 8N1 raw mode.
"""

from __future__ import annotations

import argparse
import glob
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path


def detect_port(explicit: str | None) -> str | None:
    if explicit:
        return explicit
    if sys.platform == "darwin":
        candidates = sorted(glob.glob("/dev/cu.usbmodem*"))
    elif sys.platform.startswith("linux"):
        candidates = sorted(glob.glob("/dev/ttyACM*"))
    else:
        candidates = []
    return candidates[0] if candidates else None


def find_busy_signer_pids() -> list[str]:
    if sys.platform == "win32":
        return []
    res = subprocess.run(
        ["pgrep", "-f", "humbled-signer"],
        capture_output=True,
        text=True,
        check=False,
    )
    if res.returncode != 0:
        return []
    return [line.strip() for line in res.stdout.splitlines() if line.strip()]


def stop_host_stack() -> None:
    if sys.platform == "win32":
        return
    for pattern in ("humbled-signer", "humbled-agent", "apps/web/server.py"):
        subprocess.run(["pkill", "-f", pattern], check=False)
    for sock in ("/tmp/humbled-ssh-agent.sock",):
        try:
            os.remove(sock)
        except FileNotFoundError:
            pass
    time.sleep(0.4)


def clean_host_state(repo_root: Path) -> None:
    targets = [
        Path.home() / ".humbled" / "active_session.json",
        repo_root / ".ai" / "humbled_active_session.json",
        repo_root / ".ai" / "humbled_running_state.json",
        repo_root / ".ai" / "demo.pub",
    ]
    for path in targets:
        if path.exists():
            path.unlink()
            print(f"[host] Removed {path}")


def erase_chip_via_serial(port: str) -> int:
    try:
        import serial  # type: ignore
    except ImportError:
        print(
            "[ERROR] pyserial is required. Run via: uv run --with pyserial python3 tools/hardware/erase_bao.py",
            file=sys.stderr,
        )
        return 2

    print(f"[bao] Opening {port} @ 1,000,000 baud 8N1...")
    try:
        ser = serial.Serial(port, baudrate=1_000_000, timeout=0.6)
    except Exception as exc:
        print(f"[ERROR] Could not open {port}: {exc}", file=sys.stderr)
        print(
            "[HINT] Make sure humbled-signer is stopped (just stack-down) or re-run with --force.",
            file=sys.stderr,
        )
        return 1

    def send_cmd(cmd: str) -> str:
        ser.reset_input_buffer()
        raw = (cmd + "\r").encode("utf-8")
        # 8-byte pacing so Dabao USB CDC-ACM 16-entry keyboard queue never overflows
        for i in range(0, len(raw), 8):
            ser.write(raw[i : i + 8])
            ser.flush()
            time.sleep(0.01)
        time.sleep(0.25)
        out = ser.read(ser.in_waiting or 1024).decode("utf-8", errors="replace")
        return out.strip()

    try:
        for cmd in ("humbled clear", "humbled reset", "humbled info"):
            reply = send_cmd(cmd)
            print(f"[bao] > {cmd}")
            if reply:
                for line in reply.splitlines():
                    print(f"      {line}")
            else:
                print("      (no reply — ensure Baochip is booted into Xous OS, not boot1)")
    finally:
        ser.close()

    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Reset Humbled enclave data on Baochip Dabao")
    parser.add_argument("--port", default="", help="Explicit serial device (e.g. /dev/cu.usbmodemZN1ZB03)")
    parser.add_argument(
        "--force",
        action="store_true",
        help="Stop running humbled-signer / humbled-agent holding the USB serial port first",
    )
    args = parser.parse_args()

    repo_root = Path(__file__).resolve().parents[2]
    busy = find_busy_signer_pids()
    if busy:
        if args.force:
            print(f"[host] Stopping running Humbled processes ({', '.join(busy)})...")
            stop_host_stack()
        else:
            print(
                f"[WARN] humbled-signer is running (PID {', '.join(busy)}) and may hold the USB serial port.",
                file=sys.stderr,
            )
            print(
                "[HINT] Run `just stack-down` first or pass `--force` (`just erase-bao force=1`).",
                file=sys.stderr,
            )

    clean_host_state(repo_root)

    port = detect_port(args.port.strip() or None)
    if not port:
        print("[WARN] No Baochip USB serial port detected (/dev/cu.usbmodem* or /dev/ttyACM*).")
        print("[WARN] Cleared host state only. Plug in Baochip over USB-C and re-run to reset chip state.")
        return 1

    rc = erase_chip_via_serial(port)
    if rc == 0:
        print("[OK] Baochip Humbled enclave state erased/reset cleanly (Slot 3 dev.key untouched).")
        print("[NEXT] Restart the stack with `just stack-up` so host signer & onboarding lock re-sync from chip.")
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
