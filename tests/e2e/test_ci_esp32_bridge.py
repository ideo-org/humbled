#!/usr/bin/env python3
"""
Humbled Cross-Platform CI ESP32 BLE GATT Bridge Verification Suite
Verifies:
1. sim/esp32/runner.py diagnostic headers & BLE GATT status endpoint.
2. Chunked HMBL v1 RX/TX relay over /api/esp32/ble/rx to live humbled-signer.
3. Strict rejection (>512 B) on oversized BLE GATT RX chunks.
4. Fail-closed HTTP 502 error when backend signer is offline.
"""

import argparse
import base64
import json
import socket
import struct
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

WORKSPACE_ROOT = Path(__file__).resolve().parent.parent.parent
EXE_EXT = ".exe" if sys.platform == "win32" else ""
SIGNER_BIN = WORKSPACE_ROOT / "target" / "debug" / f"humbled-signer{EXE_EXT}"
ESP32_SCRIPT = WORKSPACE_ROOT / "sim" / "esp32" / "runner.py"


def find_free_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def wait_for_port(port: int, timeout: float = 12.0, proc=None) -> bool:
    deadline = time.time() + timeout
    while time.time() < deadline:
        if proc is not None and proc.poll() is not None:
            return False
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=0.5):
                return True
        except Exception:
            time.sleep(0.2)
    return False


def kill_proc(proc):
    if proc and proc.poll() is None:
        try:
            proc.terminate()
            proc.wait(timeout=3.0)
        except Exception:
            try:
                proc.kill()
            except Exception:
                pass


def main():
    parser = argparse.ArgumentParser(description="Humbled CI ESP32 BLE GATT Bridge Verification")
    parser.add_argument("--signer-port", type=int, default=0)
    parser.add_argument("--esp32-port", type=int, default=0)
    args = parser.parse_args()
    if args.signer_port == 0:
        args.signer_port = find_free_port()
    if args.esp32_port == 0:
        args.esp32_port = find_free_port()

    if not SIGNER_BIN.exists():
        raise FileNotFoundError(
            f"Signer binary missing: {SIGNER_BIN}. Run `cargo build --bin humbled-signer` first."
        )

    print("=" * 80)
    print("HUMBLED ESP32 BLE GATT BRIDGE VERIFICATION (CI)")
    print("=" * 80)

    signer_proc = None
    esp32_proc = None
    try:
        print(f"[1/3] Starting humbled-signer ({args.signer_port}) & simulated ESP32 BLE bridge ({args.esp32_port})...")
        signer_proc = subprocess.Popen(
            [str(SIGNER_BIN), "--listen", f"127.0.0.1:{args.signer_port}", "--dabao", "--secret-char", "1"],
            cwd=str(WORKSPACE_ROOT),
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        if not wait_for_port(args.signer_port):
            raise RuntimeError("humbled-signer failed to start")

        esp32_proc = subprocess.Popen(
            [
                sys.executable,
                str(ESP32_SCRIPT),
                "--port",
                str(args.esp32_port),
                "--signer",
                f"127.0.0.1:{args.signer_port}",
            ],
            cwd=str(WORKSPACE_ROOT),
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        if not wait_for_port(args.esp32_port):
            raise RuntimeError("sim/esp32/runner.py failed to start")

        base = f"http://127.0.0.1:{args.esp32_port}"

        print("[2/3] Verifying ESP32 BLE GATT diagnostics, chunked HMBL relay & /api/info...")
        with urllib.request.urlopen(f"{base}/api/esp32/diagnostics", timeout=3.0) as resp:
            diag = json.loads(resp.read().decode("utf-8"))
            assert resp.headers.get("X-ESP32-Simulation") == "true"
            assert resp.headers.get("X-ESP32-Device") == "ESP32-WROOM-32"
            assert diag["ok"] and diag["simulation"]["device"] == "ESP32-WROOM-32"
            assert diag["simulation"]["board"] == "XX5R69 30-Pin DevKit V1"
            assert diag["ble_gatt"]["active"] is True
            assert diag["ble_gatt"]["pairing_policy"] == "open"

        with urllib.request.urlopen(f"{base}/api/esp32/ble/status", timeout=3.0) as resp:
            ble_stat = json.loads(resp.read().decode("utf-8"))
            assert ble_stat["ok"] and ble_stat["state"] == "READY"
            assert ble_stat["pairing_policy"] == "open"

        # Verify multi-chunk BLE RX -> Signer HMBL -> TX chunk reassembly (OP_PING = 0)
        ping_pkt = struct.pack(">4sBBII", b"HMBL", 1, 0, 42, 0)
        framed_ping = struct.pack(">I", len(ping_pkt)) + ping_pkt
        split_at = 7
        last_rx = {}
        for part in (framed_ping[:split_at], framed_ping[split_at:]):
            req_rx = urllib.request.Request(
                f"{base}/api/esp32/ble/rx",
                data=json.dumps({"chunk_b64": base64.b64encode(part).decode("ascii")}).encode("utf-8"),
                headers={"Content-Type": "application/json"},
                method="POST",
            )
            with urllib.request.urlopen(req_rx, timeout=3.0) as rx_resp:
                rx_json = json.loads(rx_resp.read().decode("utf-8"))
                assert rx_json["ok"]
                last_rx = rx_json
        assert last_rx["complete"] is True and len(last_rx["tx_chunks_b64"]) >= 1
        tx_raw = b"".join(base64.b64decode(c) for c in last_rx["tx_chunks_b64"])
        tx_len = struct.unpack(">I", tx_raw[:4])[0]
        tx_pkt = tx_raw[4 : 4 + tx_len]
        assert tx_pkt[:4] == b"HMBL" and tx_pkt[4] == 1 and tx_pkt[5] == 0

        # Verify oversized (>512 B) BLE RX chunk is rejected cleanly with 400
        oversize_ok = False
        try:
            req_big = urllib.request.Request(
                f"{base}/api/esp32/ble/rx",
                data=json.dumps({"chunk_b64": base64.b64encode(b"A" * 513).decode("ascii")}).encode("utf-8"),
                headers={"Content-Type": "application/json"},
                method="POST",
            )
            urllib.request.urlopen(req_big, timeout=3.0)
        except urllib.error.HTTPError as e:
            oversize_ok = e.code == 400
        assert oversize_ok, "ESP32 BLE RX accepted oversized >512B chunk!"

        with urllib.request.urlopen(f"{base}/api/info", timeout=3.0) as resp:
            info = json.loads(resp.read().decode("utf-8"))
            assert info["ok"] and info["public_key"]["algorithm"] == "ssh-ed25519"

        print("[3/3] Stopping signer & verifying BLE bridge fails closed (HTTP 502)...")
        kill_proc(signer_proc)
        signer_proc = None
        time.sleep(0.5)

        got_502 = False
        try:
            urllib.request.urlopen(f"{base}/api/info", timeout=3.0)
        except urllib.error.HTTPError as e:
            got_502 = e.code == 502
        assert got_502, "ESP32 Bridge did not fail closed with HTTP 502 when signer went offline!"

    finally:
        kill_proc(esp32_proc)
        kill_proc(signer_proc)

    print("\n[+] ALL CI ESP32 BLE GATT BRIDGE CHECKS PASSED!")
    return 0


if __name__ == "__main__":
    sys.exit(main())
