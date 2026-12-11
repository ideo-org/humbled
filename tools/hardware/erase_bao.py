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


def erase_chip_via_hid() -> int | None:
    try:
        import hid  # type: ignore
    except ImportError:
        return None

    import struct

    devs = hid.enumerate(0x1D50, 0x6197)
    targets = [d for d in devs if d.get("usage_page") == 0xF1D0]
    if not targets:
        return None

    print("[bao] Found Baochip Dabao USB HID (0x1D50:0x6197, usage_page=0xF1D0). Sending Opcode::ResetEnclave (op=20)...")
    dev = hid.device()
    try:
        dev.open_path(targets[0]["path"])
        hmbl = b"HMBL" + struct.pack(">BBII", 1, 20, 1, 0)
        pkt = bytearray(65)
        pkt[0] = 0x00
        pkt[1:3] = b"HM"
        pkt[3] = 0x05
        struct.pack_into(">HI", pkt, 4, 0, len(hmbl))
        pkt[10 : 10 + len(hmbl)] = hmbl
        dev.write(bytes(pkt))

        first = bytes(dev.read(64, timeout_ms=4000))
        if len(first) < 9 or first[0:2] != b"HM" or first[2] != 0x05:
            print(f"[ERROR] Unexpected HID response from Baochip: {first[:16]!r}", file=sys.stderr)
            return 1
        total_len = struct.unpack_from(">I", first, 5)[0]
        frame = bytearray(first[9 : 9 + min(55, total_len)])
        while len(frame) < total_len:
            nxt = bytes(dev.read(64, timeout_ms=2000))
            if not nxt:
                print("[ERROR] Timed out reading ResetEnclave HID response", file=sys.stderr)
                return 1
            take = min(59, total_len - len(frame))
            frame.extend(nxt[5 : 5 + take])

        if len(frame) < 14 or frame[0:4] != b"HMBL":
            print(f"[ERROR] Invalid HMBL response: {bytes(frame[:16])!r}", file=sys.stderr)
            return 1
        status = frame[5]
        payload_len = struct.unpack_from(">I", frame, 10)[0]
        payload = bytes(frame[14 : 14 + payload_len]).decode("utf-8", errors="replace")
        print(f"[bao] > ResetEnclave status={status}: {payload}")
        return 0 if status == 0 else 1
    except Exception as exc:
        if "open failed" in str(exc).lower() and find_busy_signer_pids():
            print("[bao] USB HID is held by running humbled-signer; sending ResetEnclave via tcp://127.0.0.1:44555...")
            import socket
            try:
                hmbl = b"HMBL" + struct.pack(">BBII", 1, 20, 1, 0)
                with socket.create_connection(("127.0.0.1", 44555), timeout=4.0) as sock:
                    sock.sendall(hmbl)
                    hdr = sock.recv(14)
                    if len(hdr) == 14 and hdr[0:4] == b"HMBL":
                        status = hdr[5]
                        plen = struct.unpack_from(">I", hdr, 10)[0]
                        body = b""
                        while len(body) < plen:
                            chunk = sock.recv(plen - len(body))
                            if not chunk:
                                break
                            body += chunk
                        print(f"[bao] > ResetEnclave (via signer) status={status}: {body.decode('utf-8', errors='replace')}")
                        return 0 if status == 0 else 1
            except Exception as tcp_exc:
                print(f"[ERROR] TCP ResetEnclave fallback failed: {tcp_exc}", file=sys.stderr)
        print(f"[ERROR] USB HID ResetEnclave failed: {exc}", file=sys.stderr)
        return 1
    finally:
        try:
            dev.close()
        except Exception:
            pass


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
                f"[WARN] humbled-signer is running (PID {', '.join(busy)}) and may hold the USB HID/serial port.",
                file=sys.stderr,
            )
            print(
                "[HINT] Run `just stack-down` first or pass `--force` (`just bao-reset force=1`).",
                file=sys.stderr,
            )

    clean_host_state(repo_root)

    hid_rc = erase_chip_via_hid()
    if hid_rc is not None:
        if hid_rc == 0:
            print("[OK] Baochip Humbled enclave state reset cleanly via USB HID (onboarded=false, Slot 3 dev.key untouched).")
            print("[NEXT] Restart the stack with `just humbled start` (or `just stack-up`) to re-sync from chip.")
        return hid_rc

    port = detect_port(args.port.strip() or None)
    if not port:
        print("[WARN] No Baochip USB HID or serial port detected (/dev/cu.usbmodem* or /dev/ttyACM*).")
        print("[WARN] Cleared host state only. Plug in Baochip over USB-C and re-run to reset chip state.")
        return 1

    rc = erase_chip_via_serial(port)
    if rc == 0:
        print("[OK] Baochip Humbled enclave state erased/reset cleanly (Slot 3 dev.key untouched).")
        print("[NEXT] Restart the stack with `just stack-up` so host signer & onboarding lock re-sync from chip.")
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
