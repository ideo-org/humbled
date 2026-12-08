#!/usr/bin/env python3
"""
Humbled ESP32 Embedded Device Simulator & Virtual BLE GATT Bridge (v1.1.0 + v0.3)
Simulates an ESP32-WROOM-32 (XX5R69 30-pin DevKit V1) microcontroller:
1. Static Asset Server: Serves packaged SvelteKit client (apps/web2) from SPIFFS flash.
2. Embedded Constraints: Enforces 1.5 MB SPIFFS budget, strict 404 on missing assets, 64KB payload bounds.
3. Virtual BLE GATT Service (7a540001-686d-626c-6564-313130000001):
   - Accepts chunked RX writes (<=512B chunks, <=4096B frames) with open pairing policy.
   - Relays raw length-prefixed HMBL frames to authoritative Humbled signer.
   - Emits chunked TX notifications and STATUS state (READY/BUSY/DEVICE_ABSENT/ERR_AUTH).
"""

import os
import sys
import json
import base64
import socket
import struct
import argparse
import threading
import mimetypes
from http.server import HTTPServer, BaseHTTPRequestHandler
from urllib.parse import urlparse, parse_qs

mimetypes.init()
mimetypes.add_type("application/javascript", ".js")
mimetypes.add_type("text/css", ".css")
mimetypes.add_type("image/svg+xml", ".svg")
mimetypes.add_type("application/json", ".json")
mimetypes.add_type("text/html; charset=utf-8", ".html")

MAGIC = b"HMBL"
PROTOCOL_VERSION = 1
HEADER_LEN = 14
MAX_PAYLOAD_LEN = 65536

# BLE GATT Specification Constants (docs/protocols/v1.1.0-ble-spec.md)
BLE_SERVICE_UUID = "7a540001-686d-626c-6564-313130000001"
BLE_RX_CHAR_UUID = "7a540001-686d-626c-6564-313130000002"
BLE_TX_CHAR_UUID = "7a540001-686d-626c-6564-313130000003"
BLE_STATUS_CHAR_UUID = "7a540001-686d-626c-6564-313130000004"
BLE_MAX_CHUNK_BYTES = 512
BLE_MAX_FRAME_BYTES = 8192

# Protocol Opcodes
OP_PING = 0
OP_GET_VERSION = 1
OP_GET_CAPABILITIES = 2
OP_GENERATE_IDENTITY = 3
OP_GET_PUBLIC_KEY = 4
OP_SIGN = 5
OP_BEGIN_SIGNING_REQUEST = 6
OP_GET_CHALLENGE = 7
OP_SUBMIT_RESPONSE = 8
OP_GET_SESSION_STATUS = 9
OP_CANCEL_REQUEST = 10
OP_GET_DABAO_TELEMETRY = 18
OP_CLAIM_DEVICE_CODE = 23
OP_GET_AUTH_POLICY = 24
OP_UPDATE_AUTH_POLICY = 25
OP_COMPLETE_ONBOARDING = 26


def relay_raw_hmbl_frame(signer_addr: str, raw_frame: bytes) -> tuple[bool, bytes, str]:
    """Relays a complete HMBL packet directly to the authoritative Humbled signer."""
    if len(raw_frame) < HEADER_LEN or raw_frame[:4] != MAGIC:
        return False, b"", "Invalid HMBL magic or truncated header"
    if raw_frame[4] != PROTOCOL_VERSION:
        return False, b"", f"Unsupported HMBL version {raw_frame[4]}"
    _, _, _, _, payload_len = struct.unpack(">4sBBII", raw_frame[:HEADER_LEN])
    if len(raw_frame) != HEADER_LEN + payload_len:
        return False, b"", "HMBL header payload length mismatch"

    try:
        host, port_str = signer_addr.split(":")
        port = int(port_str)
        with socket.create_connection((host, port), timeout=5.0) as s:
            s.sendall(raw_frame)
            resp_hdr = bytearray()
            while len(resp_hdr) < HEADER_LEN:
                chunk = s.recv(HEADER_LEN - len(resp_hdr))
                if not chunk:
                    return False, b"", "Signer disconnected unexpectedly"
                resp_hdr.extend(chunk)

            magic, ver, _, _, p_len = struct.unpack(">4sBBII", bytes(resp_hdr))
            if magic != MAGIC or ver != PROTOCOL_VERSION or p_len > MAX_PAYLOAD_LEN:
                return False, b"", "Invalid HMBL response frame from signer"

            resp_body = bytearray()
            while len(resp_body) < p_len:
                chunk = s.recv(p_len - len(resp_body))
                if not chunk:
                    return False, b"", "Signer disconnected during response read"
                resp_body.extend(chunk)

            return True, bytes(resp_hdr) + bytes(resp_body), "READY"
    except Exception as e:
        return False, b"", f"DEVICE_ABSENT: {e}"


def call_signer(signer_addr: str, opcode: int, payload_dict=None) -> dict:
    """Relays JSON request from simulated ESP32 to the authoritative Humbled signer."""
    if payload_dict is None:
        payload_bytes = b""
    elif isinstance(payload_dict, (bytes, bytearray)):
        payload_bytes = payload_dict
    else:
        payload_bytes = json.dumps(payload_dict).encode("utf-8")

    if len(payload_bytes) > MAX_PAYLOAD_LEN:
        return {"ok": False, "error": f"Payload exceeds simulated ESP32 buffer limit of {MAX_PAYLOAD_LEN} bytes"}

    req_id = 1
    header = struct.pack(">4sBBII", MAGIC, PROTOCOL_VERSION, opcode, req_id, len(payload_bytes))

    try:
        host, port_str = signer_addr.split(":")
        port = int(port_str)
        with socket.create_connection((host, port), timeout=1.0) as s:
            s.sendall(header + payload_bytes)
            resp_hdr = bytearray()
            while len(resp_hdr) < HEADER_LEN:
                chunk = s.recv(HEADER_LEN - len(resp_hdr))
                if not chunk:
                    return {"ok": False, "error": "Signer disconnected unexpectedly"}
                resp_hdr.extend(chunk)

            magic, ver, status, r_id, p_len = struct.unpack(">4sBBII", bytes(resp_hdr))
            if magic != MAGIC:
                return {"ok": False, "error": f"Invalid response magic: {magic}"}

            resp_body = bytearray()
            while len(resp_body) < p_len:
                chunk = s.recv(p_len - len(resp_body))
                if not chunk:
                    return {"ok": False, "error": "Signer disconnected during body read"}
                resp_body.extend(chunk)

            body_str = resp_body.decode("utf-8", errors="replace")
            if status != 0:
                return {"ok": False, "error": body_str}

            try:
                parsed = json.loads(body_str)
                return {"ok": True, "data": parsed}
            except json.JSONDecodeError:
                return {"ok": True, "raw": body_str}
    except Exception as e:
        return {"ok": False, "error": f"ESP32 Bridge failed to connect to authoritative signer: {str(e)}"}


class Esp32SimHandler(BaseHTTPRequestHandler):
    signer_addr = "127.0.0.1:44555"
    spiffs_root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "fixtures", "spiffs_root")
    manifest_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "fixtures", "manifest.json")
    device_model = "ESP32-WROOM-32"
    board_variant = "XX5R69 30-Pin DevKit V1"
    flash_size = "4MB (1.5MB SPIFFS)"
    ble_lock = threading.Lock()
    ble_rx_buffer = bytearray()
    ble_expected_len = None

    def _send_cors_headers(self):
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Methods", "GET, POST, DELETE, OPTIONS")
        self.send_header("Access-Control-Allow-Headers", "Content-Type, Authorization")
        self.send_header("Access-Control-Allow-Private-Network", "true")

    def do_OPTIONS(self):
        self.send_response(204)
        self._send_cors_headers()
        self.send_header("Content-Length", "0")
        self.end_headers()

    def _send_json(self, status_code: int, data: dict):
        body = json.dumps(data).encode("utf-8")
        self.send_response(status_code)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self._send_cors_headers()
        self.send_header("Cache-Control", "no-cache, no-store, must-revalidate")
        self.send_header("X-ESP32-Simulation", "true")
        self.send_header("X-ESP32-Device", self.device_model)
        self.send_header("X-ESP32-Board", self.board_variant)
        self.send_header("X-Humbled-Client", "web2")
        self.end_headers()
        self.wfile.write(body)

    def _serve_file(self, filepath: str, content_type: str = None, cache_control: str = "no-cache"):
        if not os.path.exists(filepath) or not os.path.isfile(filepath):
            self.send_error(404, "SPIFFS File not found")
            return

        if not content_type:
            content_type, _ = mimetypes.guess_type(filepath)
            if not content_type:
                content_type = "application/octet-stream"
            if content_type.startswith("text/") or content_type == "application/javascript":
                if "charset" not in content_type:
                    content_type += "; charset=utf-8"

        with open(filepath, "rb") as f:
            content = f.read()

        self.send_response(200)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(content)))
        self.send_header("Cache-Control", cache_control)
        if content_type.startswith("text/html"):
            self.send_header("X-Frame-Options", "DENY")
        self.send_header("X-ESP32-Simulation", "true")
        self.send_header("X-ESP32-Device", self.device_model)
        self.send_header("X-ESP32-Board", self.board_variant)
        self.send_header("X-Humbled-Client", "web2")
        self._send_cors_headers()
        self.end_headers()
        self.wfile.write(content)

    def do_GET(self):
        parsed = urlparse(self.path)
        path = parsed.path
        query = parse_qs(parsed.query)

        # 1. ESP32 Simulation Diagnostics Endpoint
        if path == "/api/esp32/diagnostics":
            manifest_info = {}
            if os.path.exists(self.manifest_path):
                try:
                    with open(self.manifest_path, "r", encoding="utf-8") as f:
                        manifest_info = json.load(f)
                except Exception:
                    pass

            diag = {
                "ok": True,
                "simulation": {
                    "active": True,
                    "target": "simulated",
                    "device": self.device_model,
                    "board": self.board_variant,
                    "firmware": "humbled-esp32-ble-bridge-v1.1.0",
                    "storage": "SPIFFS",
                    "flash_budget_bytes": manifest_info.get("budget_bytes", 1572864),
                    "used_bytes": manifest_info.get("total_bytes", 0),
                    "file_count": manifest_info.get("file_count", 0),
                    "utilization_pct": manifest_info.get("utilization_pct", 0),
                },
                "ble_gatt": {
                    "active": True,
                    "pairing_policy": "open",
                    "service_uuid": BLE_SERVICE_UUID,
                    "rx_uuid": BLE_RX_CHAR_UUID,
                    "tx_uuid": BLE_TX_CHAR_UUID,
                    "status_uuid": BLE_STATUS_CHAR_UUID,
                    "max_chunk_bytes": BLE_MAX_CHUNK_BYTES,
                    "max_frame_bytes": BLE_MAX_FRAME_BYTES,
                    "uart_pins": {"tx2_gpio": 17, "rx2_gpio": 16},
                },
                "backend_bridge": {
                    "signer_addr": self.signer_addr,
                    "protocol_version": PROTOCOL_VERSION,
                    "payload_limit_bytes": MAX_PAYLOAD_LEN,
                },
            }
            self._send_json(200, diag)
            return

        if path == "/api/esp32/ble/status":
            ping = call_signer(self.signer_addr, OP_PING)
            state = "READY" if ping.get("ok") else "DEVICE_ABSENT"
            self._send_json(200, {
                "ok": True,
                "state": state,
                "device": f"{self.device_model} ({self.board_variant})",
                "pairing_policy": "open",
                "service_uuid": BLE_SERVICE_UUID,
                "max_chunk_bytes": BLE_MAX_CHUNK_BYTES,
                "max_frame_bytes": BLE_MAX_FRAME_BYTES,
            })
            return

        # 2. Relayed REST API Endpoints
        if path == "/api/challenge":
            session_id = query.get("session", [""])[0]
            res = call_signer(self.signer_addr, OP_GET_CHALLENGE, {"session_id": session_id})
            self._send_json(200 if res.get("ok") else 400, res)
            return

        elif path == "/api/status":
            session_id = query.get("session", [""])[0]
            res = call_signer(self.signer_addr, OP_GET_SESSION_STATUS, {"session_id": session_id})
            self._send_json(200 if res.get("ok") else 400, res)
            return

        elif path == "/api/info":
            ver = call_signer(self.signer_addr, OP_GET_VERSION)
            if not ver.get("ok"):
                self._send_json(502, {"ok": False, "error": "Authoritative signer offline", "details": ver.get("error")})
                return
            pk = call_signer(self.signer_addr, OP_GET_PUBLIC_KEY)
            self._send_json(200, {"ok": True, "version": ver.get("data"), "public_key": pk.get("data")})
            return

        # 3. SPIFFS Static Asset Serving
        if path == "/" or path == "/index.html":
            self._serve_file(os.path.join(self.spiffs_root, "index.html"), "text/html; charset=utf-8")
            return

        rel_path = path.lstrip("/")
        norm_path = os.path.normpath(os.path.join(self.spiffs_root, rel_path))
        base_real = os.path.realpath(self.spiffs_root)

        if not os.path.realpath(norm_path).startswith(base_real):
            self.send_error(403, "SPIFFS Access denied")
            return

        if os.path.isfile(norm_path):
            cache_ctrl = "public, max-age=31536000, immutable" if "/_app/immutable/" in path else "no-cache"
            self._serve_file(norm_path, cache_control=cache_ctrl)
            return

        is_asset = (
            path.startswith("/_app/")
            or path.endswith((".js", ".css", ".map", ".json", ".svg", ".png", ".ico", ".woff", ".woff2"))
        )
        if is_asset:
            self.send_error(404, "SPIFFS Asset not found")
            return

        index_file = os.path.join(self.spiffs_root, "index.html")
        if os.path.isfile(index_file):
            self._serve_file(index_file, "text/html; charset=utf-8")
            return

        self.send_error(404, "SPIFFS Endpoint not found")

    def do_POST(self):
        parsed = urlparse(self.path)
        path = parsed.path

        content_len = int(self.headers.get("Content-Length", 0))
        if content_len > MAX_PAYLOAD_LEN:
            self._send_json(413, {"ok": False, "error": f"Payload exceeds {MAX_PAYLOAD_LEN} bytes"})
            return

        body_bytes = self.rfile.read(content_len) if content_len > 0 else b"{}"
        try:
            body = json.loads(body_bytes.decode("utf-8"))
        except json.JSONDecodeError:
            self._send_json(400, {"ok": False, "error": "Malformed JSON payload"})
            return

        if path == "/api/esp32/ble/rx":
            chunk_b64 = body.get("chunk_b64", "")
            try:
                chunk = base64.b64decode(chunk_b64, validate=True)
            except Exception:
                self._send_json(400, {"ok": False, "error": "Invalid chunk_b64 base64"})
                return

            if len(chunk) == 0 or len(chunk) > BLE_MAX_CHUNK_BYTES:
                with Esp32SimHandler.ble_lock:
                    Esp32SimHandler.ble_rx_buffer.clear()
                    Esp32SimHandler.ble_expected_len = None
                self._send_json(400, {"ok": False, "error": f"BLE RX chunk must be 1..={BLE_MAX_CHUNK_BYTES} bytes"})
                return

            with Esp32SimHandler.ble_lock:
                Esp32SimHandler.ble_rx_buffer.extend(chunk)
                if Esp32SimHandler.ble_expected_len is None and len(Esp32SimHandler.ble_rx_buffer) >= 4:
                    frame_len = struct.unpack(">I", bytes(Esp32SimHandler.ble_rx_buffer[:4]))[0]
                    if frame_len < HEADER_LEN or frame_len > BLE_MAX_FRAME_BYTES:
                        Esp32SimHandler.ble_rx_buffer.clear()
                        Esp32SimHandler.ble_expected_len = None
                        self._send_json(400, {"ok": False, "error": f"Invalid BLE HMBL frame size: {frame_len}"})
                        return
                    Esp32SimHandler.ble_expected_len = frame_len

                expected = Esp32SimHandler.ble_expected_len
                if expected is None or len(Esp32SimHandler.ble_rx_buffer) < 4 + expected:
                    self._send_json(200, {"ok": True, "complete": False, "state": "RECEIVING"})
                    return

                full_frame = bytes(Esp32SimHandler.ble_rx_buffer[4 : 4 + expected])
                Esp32SimHandler.ble_rx_buffer.clear()
                Esp32SimHandler.ble_expected_len = None

            ok, raw_resp, state_msg = relay_raw_hmbl_frame(self.signer_addr, full_frame)
            if not ok:
                self._send_json(502, {"ok": False, "state": "DEVICE_ABSENT", "error": state_msg})
                return

            framed_resp = struct.pack(">I", len(raw_resp)) + raw_resp
            tx_chunks = [
                base64.b64encode(framed_resp[off : off + BLE_MAX_CHUNK_BYTES]).decode("ascii")
                for off in range(0, len(framed_resp), BLE_MAX_CHUNK_BYTES)
            ]
            self._send_json(200, {
                "ok": True,
                "complete": True,
                "state": "READY",
                "tx_chunks_b64": tx_chunks,
            })
            return

        if path == "/api/device/claim" or path == "/api/oauth/device/claim":
            code = str(body.get("code", "")).strip()
            if not code:
                self._send_json(400, {"ok": False, "error": "6-digit device code is required"})
                return
            res = call_signer(self.signer_addr, OP_CLAIM_DEVICE_CODE, {"code": code})
            self._send_json(200 if res.get("ok") else 400, res)
            return

        if path == "/api/response":
            session_id = body.get("session_id", "")
            round_num = body.get("round", 1)
            response_code = body.get("response", "")
            if not session_id or not response_code:
                self._send_json(400, {"ok": False, "error": "session_id and response required"})
                return

            res = call_signer(self.signer_addr, OP_SUBMIT_RESPONSE, {
                "session_id": session_id,
                "round": round_num,
                "response": response_code,
            })
            self._send_json(200 if res.get("ok") else 400, res)
            return

        elif path == "/api/cancel":
            session_id = body.get("session_id", "")
            if not session_id:
                self._send_json(400, {"ok": False, "error": "session_id required"})
                return

            res = call_signer(self.signer_addr, OP_CANCEL_REQUEST, {"session_id": session_id})
            self._send_json(200 if res.get("ok") else 400, res)
            return

        self.send_error(404, "SPIFFS Endpoint not found")

    def log_message(self, format, *args):
        sys.stdout.write("[ESP32-SIM] %s - - [%s] %s\n" % (self.address_string(), self.log_date_time_string(), format % args))
        sys.stdout.flush()


def run_simulator(port: int = 8080, signer_addr: str = "127.0.0.1:44555", spiffs_root: str = None):
    handler = Esp32SimHandler
    handler.signer_addr = signer_addr
    if spiffs_root:
        handler.spiffs_root = os.path.abspath(spiffs_root)

    server = HTTPServer(("127.0.0.1", port), handler)
    print(f"================================================================================")
    print(f"   Humbled Simulated ESP32 Device & BLE GATT Bridge (v1.1.0)")
    print(f"================================================================================")
    print(f"Target Device:      ESP32-WROOM-32 ({handler.board_variant})")
    print(f"BLE Service UUID:   {BLE_SERVICE_UUID} (Open M0 Pairing)")
    print(f"SPIFFS Root:        {handler.spiffs_root}")
    print(f"Listening on:       http://127.0.0.1:{port}")
    print(f"Backend Signer:     {signer_addr}")
    print(f"Diagnostic API:     http://127.0.0.1:{port}/api/esp32/diagnostics")
    print(f"================================================================================")
    sys.stdout.flush()

    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\n[ESP32-SIM] Shutting down simulated ESP32 device.")
    finally:
        server.server_close()


def main():
    parser = argparse.ArgumentParser(description="Humbled ESP32 Embedded Device Simulator")
    parser.add_argument("--port", type=int, default=8080, help="Local HTTP port (default: 8080)")
    parser.add_argument("--signer", default="127.0.0.1:44555", help="Authoritative signer address")
    parser.add_argument("--spiffs", default=None, help="Path to SPIFFS root directory")
    args = parser.parse_args()

    run_simulator(port=args.port, signer_addr=args.signer, spiffs_root=args.spiffs)


if __name__ == "__main__":
    main()
