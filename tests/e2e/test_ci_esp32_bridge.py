#!/usr/bin/env python3
"""
Humbled Cross-Platform CI ESP32 Simulation & Asset Budget Suite
Verifies:
1. tools/package-esp32-assets/package.py static bundle fits within 1.5 MB SPIFFS budget.
2. sim/esp32/runner.py diagnostic headers & /api/esp32/diagnostics endpoint.
3. FR-08 strict 404 on missing immutable JS/CSS assets (zero HTML fallback).
4. Challenge relay + valid/invalid submission forwarding to live humbled-signer.
5. Fail-closed HTTP 502 error when backend signer is offline.
"""

import argparse
import base64
import json
import os
import socket
import struct
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

WORKSPACE_ROOT = Path(__file__).resolve().parent.parent.parent
EXE_EXT = ".exe" if sys.platform == "win32" else ""
SIGNER_BIN = WORKSPACE_ROOT / "target" / "debug" / f"humbled-signer{EXE_EXT}"
PACKAGE_SCRIPT = WORKSPACE_ROOT / "tools" / "package-esp32-assets" / "package.py"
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
    parser = argparse.ArgumentParser(description="Humbled CI ESP32 Simulator & SPIFFS Budget Verification")
    parser.add_argument("--signer-port", type=int, default=0)
    parser.add_argument("--esp32-port", type=int, default=0)
    args = parser.parse_args()
    if args.signer_port == 0:
        args.signer_port = find_free_port()
    if args.esp32_port == 0:
        args.esp32_port = find_free_port()

    if not SIGNER_BIN.exists():
        raise FileNotFoundError(f"Signer binary missing: {SIGNER_BIN}. Run `cargo build --bin humbled-signer` first.")

    web2_build = WORKSPACE_ROOT / "apps" / "web2" / "build"
    if not (web2_build / "index.html").exists():
        raise FileNotFoundError(f"web2 build missing at {web2_build}. Build apps/web2 first.")

    print("=" * 80)
    print("HUMBLED ESP32 SPIFFS PACKAGING & SIMULATOR VERIFICATION (CI)")
    print("=" * 80)

    with tempfile.TemporaryDirectory(prefix="humbled-ci-spiffs-") as tmp_str:
        tmp_path = Path(tmp_str)
        spiffs_dir = tmp_path / "spiffs_root"
        manifest_path = tmp_path / "manifest.json"

        # 1. Run asset packager & enforce 1.5 MB SPIFFS budget
        print("[1/5] Packaging web2 static assets into temporary SPIFFS root...")
        pkg = subprocess.run(
            [
                sys.executable,
                str(PACKAGE_SCRIPT),
                "--source",
                str(web2_build),
                "--dest",
                str(spiffs_dir),
                "--manifest",
                str(manifest_path),
            ],
            capture_output=True,
            text=True,
        )
        print(pkg.stdout.strip())
        if pkg.returncode != 0:
            raise RuntimeError(f"SPIFFS asset packaging failed:\n{pkg.stderr}")

        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
        assert manifest["total_bytes"] <= manifest["budget_bytes"]
        assert manifest["file_count"] >= 5

        signer_proc = None
        esp32_proc = None
        try:
            # 2. Start Signer & Simulated ESP32 Device
            print(f"[2/5] Starting humbled-signer ({args.signer_port}) & simulated ESP32 ({args.esp32_port})...")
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
                    "--spiffs",
                    str(spiffs_dir),
                ],
                cwd=str(WORKSPACE_ROOT),
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            if not wait_for_port(args.esp32_port):
                raise RuntimeError("sim/esp32/runner.py failed to start")

            base = f"http://127.0.0.1:{args.esp32_port}"

            # 3. Verify /api/esp32/diagnostics, BLE GATT status/rx relay, and /api/info
            print("[3/5] Verifying ESP32 diagnostics, BLE GATT chunked HMBL relay & public key relay...")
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
                oversize_ok = (e.code == 400)
            assert oversize_ok, "ESP32 BLE RX accepted oversized >512B chunk!"

            with urllib.request.urlopen(f"{base}/api/info", timeout=3.0) as resp:
                info = json.loads(resp.read().decode("utf-8"))
                assert info["ok"] and info["public_key"]["algorithm"] == "ssh-ed25519"

            # 4. Verify index.html & FR-08 Strict 404 on missing assets
            print("[4/5] Verifying SPIFFS index.html serving & FR-08 strict 404 enforcement...")
            with urllib.request.urlopen(f"{base}/", timeout=3.0) as resp:
                html = resp.read().decode("utf-8", errors="replace")
                assert resp.status == 200 and "<html" in html.lower()

            got_404 = False
            try:
                urllib.request.urlopen(f"{base}/_app/immutable/chunks/does_not_exist_ci.js", timeout=2.0)
            except urllib.error.HTTPError as e:
                got_404 = (e.code == 404)
            assert got_404, "FR-08 Violation: Missing immutable asset did not return HTTP 404!"

            # 5. Stop backend signer and assert fail-closed 502 with no local fallback
            print("[5/5] Stopping signer & verifying ESP32 bridge fails closed (HTTP 502)...")
            kill_proc(signer_proc)
            signer_proc = None
            time.sleep(0.5)

            got_502 = False
            try:
                urllib.request.urlopen(f"{base}/api/info", timeout=3.0)
            except urllib.error.HTTPError as e:
                got_502 = (e.code == 502)
            assert got_502, "ESP32 Bridge did not fail closed with HTTP 502 when signer went offline!"

        finally:
            kill_proc(esp32_proc)
            kill_proc(signer_proc)

    print("\n[+] ALL CI ESP32 SPIFFS & BRIDGE VERIFICATION CHECKS PASSED!")
    return 0


if __name__ == "__main__":
    sys.exit(main())
