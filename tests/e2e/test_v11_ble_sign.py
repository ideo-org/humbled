#!/usr/bin/env python3
"""
Humbled v1.1.0 Playwright E2E Test:
- Verifies /sign#req=<id>&tok=<token>&port=<port> in Simulator mode
- Verifies URL fragment scrubbing (token never sent to server)
- Verifies #port= injection rejection (malicious port ignored -> safe default/fallback)
- Verifies primary POST delivery AND real chunked HMBL virtual BLE GATT signing via sim/esp32/runner.py
"""

import json
import os
import socket
import subprocess
import sys
import threading
import time
import functools
import http.server
import socketserver
from pathlib import Path
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]
WEB_BUILD = ROOT / "apps" / "web2" / "build"
EXE_EXT = ".exe" if sys.platform == "win32" else ""
SIGNER_BIN = ROOT / "target" / "debug" / f"humbled-signer{EXE_EXT}"
ESP32_SCRIPT = ROOT / "sim" / "esp32" / "runner.py"


def find_free_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def wait_for_port(port: int, timeout: float = 10.0) -> bool:
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=0.4):
                return True
        except Exception:
            time.sleep(0.15)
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


def main() -> int:
    if not (WEB_BUILD / "index.html").exists():
        print("[FAIL] apps/web2/build/index.html missing; run bun run build:static first.")
        return 1

    class SpaHandler(http.server.SimpleHTTPRequestHandler):
        def translate_path(self, path: str) -> str:
            translated = super().translate_path(path)
            if not Path(translated).exists() and not any(
                path.split("?", 1)[0].endswith(ext)
                for ext in (".js", ".css", ".json", ".svg", ".png", ".ico", ".woff", ".woff2")
            ):
                return str(WEB_BUILD / "index.html")
            return translated

        def log_message(self, format: str, *args: object) -> None:
            pass

    handler = functools.partial(SpaHandler, directory=str(WEB_BUILD))
    httpd = socketserver.ThreadingTCPServer(("127.0.0.1", 0), handler)
    web_port = httpd.server_address[1]
    srv_thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    srv_thread.start()

    signer_proc = None
    esp32_proc = None

    try:
        origin = f"http://127.0.0.1:{web_port}"
        with sync_playwright() as p:
            browser = p.chromium.launch(headless=True)
            page = browser.new_page()

            # Case 1: Local server unreachable + crafted #port= injection sanitized safely -> HMBL1: paste fallback
            test_url = f"{origin}/sign#req=req-e2e-001&tok=secret-tok-123&port=80@evil.example"
            page.goto(test_url, wait_until="networkidle")

            current_hash = page.evaluate("window.location.hash")
            assert current_hash == "", f"Expected scrubbed hash, got {current_hash!r}"

            badge = page.get_by_test_id("mode-badge").inner_text().strip()
            assert badge.lower() == "physical", f"Expected physical default badge, got {badge!r}"
            page.get_by_test_id("mode-simulator-btn").click()
            sim_badge = page.get_by_test_id("mode-badge").inner_text().strip()
            assert sim_badge.lower() == "simulator", f"Expected Simulator badge after switch, got {sim_badge!r}"
            req_text = page.get_by_test_id("req-id").inner_text().strip()
            assert req_text == "req-e2e-001", f"Expected req-e2e-001, got {req_text!r}"

            page.evaluate(
                """() => {
                    window.__humbledSimSign = async () => btoa("mock-ssh-ed25519-sig-bytes");
                }"""
            )

            page.get_by_test_id("connect-device-btn").click()
            page.get_by_test_id("approve-ble-btn").click()

            paste_box = page.get_by_test_id("paste-fallback-box")
            paste_box.wait_for(state="visible", timeout=5000)
            paste_str = page.get_by_test_id("paste-string").inner_text().strip()
            assert paste_str.startswith("HMBL1:"), f"Expected HMBL1: prefix, got {paste_str!r}"
            print(f"[PASS] /sign fallback & #port sanitization succeeded ({len(paste_str)} chars)")

            # Case 2: Local server reachable -> primary GET /api/v1.1/pending (no tok=) + POST /api/v1.1/sign-result (signature_b64)
            pending_urls: list[str] = []
            posted_bodies: list[dict] = []

            def handle_pending(route):
                pending_urls.append(route.request.url)
                route.fulfill(
                    status=200,
                    content_type="application/json",
                    body=json.dumps({
                        "ok": True,
                        "req_id": "req-e2e-002",
                        "key_fingerprint": "SHA256:mock-ble-e2e",
                        "remaining_secs": 45,
                        "payload_digest": "0123456789abcdef",
                        "skip_1p_protocol": True,
                    }),
                )

            def handle_sign_result(route):
                posted_bodies.append(route.request.post_data_json or {})
                route.fulfill(
                    status=200,
                    content_type="application/json",
                    body=json.dumps({"ok": True, "req_id": "req-e2e-002"}),
                )

            page.route("**/api/v1.1/pending*", handle_pending)
            page.route("**/api/v1.1/sign-result", handle_sign_result)
            page.goto(f"{origin}/sign#req=req-e2e-002&tok=tok-456&port={web_port}", wait_until="networkidle")
            page.wait_for_function(
                "() => document.querySelector('[data-testid=\"req-id\"]')?.textContent?.trim() === 'req-e2e-002'"
            )
            page.evaluate(
                """() => {
                    window.__humbledSimSign = async () => btoa("mock-ssh-ed25519-sig-bytes");
                }"""
            )
            page.get_by_test_id("connect-device-btn").click()
            page.get_by_test_id("approve-ble-btn").click()
            page.wait_for_function(
                "() => document.querySelector('[data-testid=\"status-msg\"]')?.textContent?.includes('Authorized & delivered')"
            )
            assert pending_urls and "tok=" not in pending_urls[-1], f"Unexpected /api/v1.1/pending URL: {pending_urls}"
            assert posted_bodies, "Expected POST /api/v1.1/sign-result body"
            assert posted_bodies[-1].get("req_id") == "req-e2e-002"
            assert posted_bodies[-1].get("token") == "tok-456"
            assert posted_bodies[-1].get("signature_b64"), f"Expected signature_b64 in payload: {posted_bodies[-1]}"
            print("[PASS] /sign primary local-server GET /pending + POST /sign-result delivery succeeded")

            # Case 3: Real virtual ESP32 BLE GATT emulator -> chunked HMBL over /api/esp32/ble/rx -> real Ed25519 signature
            if SIGNER_BIN.exists():
                signer_port = find_free_port()
                esp32_port = find_free_port()
                signer_proc = subprocess.Popen(
                    [str(SIGNER_BIN), "--listen", f"127.0.0.1:{signer_port}", "--dabao", "--unprotected-v01-bypass"],
                    cwd=str(ROOT),
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                )
                assert wait_for_port(signer_port), "humbled-signer failed to start"
                esp32_proc = subprocess.Popen(
                    [
                        sys.executable,
                        str(ESP32_SCRIPT),
                        "--port",
                        str(esp32_port),
                        "--signer",
                        f"127.0.0.1:{signer_port}",
                    ],
                    cwd=str(ROOT),
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                )
                assert wait_for_port(esp32_port), "sim/esp32/runner.py failed to start"

                page.unroute("**/api/v1.1/pending*")
                page.unroute("**/api/v1.1/sign-result")
                page.evaluate("() => { delete window.__humbledSimSign; }")
                sim_url = f"http://127.0.0.1:{esp32_port}"
                page.goto(
                    f"{origin}/sign#req=req-e2e-ble-real&tok=tok-real-789&port=59998&sim={sim_url}",
                    wait_until="networkidle",
                )
                page.wait_for_function(
                    "() => document.querySelector('[data-testid=\"req-id\"]')?.textContent?.trim() === 'req-e2e-ble-real'"
                )
                page.get_by_test_id("connect-device-btn").click()
                page.wait_for_function(
                    "() => document.querySelector('[data-testid=\"status-msg\"]')?.textContent?.includes('Virtual GATT Emulator')"
                )
                page.get_by_test_id("approve-ble-btn").click()
                real_paste_box = page.get_by_test_id("paste-fallback-box")
                try:
                    real_paste_box.wait_for(state="visible", timeout=8000)
                except Exception:
                    status_txt = page.get_by_test_id("status-msg").inner_text()
                    raise AssertionError(f"paste-fallback-box timed out; status-msg={status_txt!r}")
                real_paste = page.get_by_test_id("paste-string").inner_text().strip()
                assert real_paste.startswith("HMBL1:") and len(real_paste) > 150
                print(f"[PASS] /sign real ESP32 XX5R69 virtual BLE GATT -> Ed25519 sign succeeded ({len(real_paste)} chars)")

            browser.close()
        return 0
    finally:
        kill_proc(esp32_proc)
        kill_proc(signer_proc)
        httpd.shutdown()
        httpd.server_close()


if __name__ == "__main__":
    raise SystemExit(main())
