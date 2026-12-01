#!/usr/bin/env python3
"""
Humbled v1.1.0 Playwright E2E Test:
- Verifies /sign#req=<id>&tok=<token>&port=<port> in Simulator mode
- Verifies URL fragment scrubbing (token never sent to server)
- Verifies local server POST delivery & fallback to HMBL1:<base64url> paste string when unreachable
"""

import json
import os
import subprocess
import sys
import urllib.request
from pathlib import Path
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]
WEB_BUILD = ROOT / "apps" / "web2" / "build"


def main() -> int:
    if not (WEB_BUILD / "index.html").exists():
        print("[FAIL] apps/web2/build/index.html missing; run bun run build:static first.")
        return 1

    # Serve apps/web2/build on an ephemeral port with SPA fallback to index.html
    import functools
    import http.server
    import socketserver
    import threading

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

    try:
        origin = f"http://127.0.0.1:{web_port}"
        with sync_playwright() as p:
            browser = p.chromium.launch(headless=True)
            page = browser.new_page()

            # Case 1: Local server unreachable -> must produce HMBL1: paste fallback string
            test_url = f"{origin}/sign#req=req-e2e-001&tok=secret-tok-123&port=59999"
            page.goto(test_url, wait_until="networkidle")

            # Verify URL fragment was scrubbed from location.hash
            current_hash = page.evaluate("window.location.hash")
            assert current_hash == "", f"Expected scrubbed hash, got {current_hash!r}"

            # Verify Simulator badge & req-id rendered
            badge = page.get_by_test_id("mode-badge").inner_text().strip()
            assert badge.lower() == "simulator", f"Expected Simulator badge, got {badge!r}"
            req_text = page.get_by_test_id("req-id").inner_text().strip()
            assert req_text == "req-e2e-001", f"Expected req-e2e-001, got {req_text!r}"

            # Inject deterministic test signature bytes for Simulator BLE approval
            page.evaluate(
                """() => {
                    window.__humbledSimSign = async () => btoa("mock-ssh-ed25519-sig-bytes");
                }"""
            )

            # Click "Connect device" then "Approve & Sign over BLE"
            page.get_by_test_id("connect-device-btn").click()
            page.get_by_test_id("approve-ble-btn").click()

            # Because port 59999 is unreachable, paste fallback must appear
            paste_box = page.get_by_test_id("paste-fallback-box")
            paste_box.wait_for(state="visible", timeout=5000)
            paste_str = page.get_by_test_id("paste-string").inner_text().strip()
            assert paste_str.startswith("HMBL1:"), f"Expected HMBL1: prefix, got {paste_str!r}"
            print(f"[PASS] /sign fallback generated valid paste string ({len(paste_str)} chars)")

            # Case 2: Local server reachable -> primary POST path succeeds
            page.route(
                "**/api/v1.1/sign-result",
                lambda route: route.fulfill(
                    status=200,
                    content_type="application/json",
                    body=json.dumps({"ok": True, "req_id": "req-e2e-002"}),
                ),
            )
            page.goto(f"{origin}/sign#req=req-e2e-002&tok=tok-456&port={web_port}", wait_until="networkidle")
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
            print("[PASS] /sign primary local-server POST delivery succeeded")

            browser.close()
        return 0
    finally:
        httpd.shutdown()
        httpd.server_close()


if __name__ == "__main__":
    raise SystemExit(main())
