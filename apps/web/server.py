#!/usr/bin/env python3
"""
Humbled Local Web UI Server (PRD v0.2 & v0.3)
Serves browser-based visual challenge interfaces on loopback:
- Client 'web'  (default, v0.2): apps/web/static
- Client 'web2' (v0.3):          apps/web2/build (SvelteKit static bundle)

Relays challenge queries and responses to the Humbled hosted signer microkernel
using the native HMBL wire protocol.
"""

import sys
import os
import json
import socket
import struct
import argparse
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


def call_signer(signer_addr: str, opcode: int, payload_dict=None) -> dict:
    """Sends a framed HMBL request to the Humbled signer service."""
    if payload_dict is None:
        payload_bytes = b""
    elif isinstance(payload_dict, (bytes, bytearray)):
        payload_bytes = payload_dict
    else:
        payload_bytes = json.dumps(payload_dict).encode("utf-8")

    req_id = 1
    # 4s (magic), B (version), B (opcode), I (req_id), I (payload_len)
    header = struct.pack(">4sBBI I", MAGIC, PROTOCOL_VERSION, opcode, req_id, len(payload_bytes))

    host, port_str = signer_addr.split(":")
    port = int(port_str)

    with socket.create_connection((host, port), timeout=4.0) as s:
        s.sendall(header + payload_bytes)
        resp_hdr = bytearray()
        while len(resp_hdr) < HEADER_LEN:
            chunk = s.recv(HEADER_LEN - len(resp_hdr))
            if not chunk:
                return {"ok": False, "error": "Signer closed connection"}
            resp_hdr.extend(chunk)

        magic, ver, status, r_id, p_len = struct.unpack(">4sBBI I", bytes(resp_hdr))
        if magic != MAGIC:
            return {"ok": False, "error": f"Invalid response magic: {magic}"}

        resp_body = bytearray()
        while len(resp_body) < p_len:
            chunk = s.recv(p_len - len(resp_body))
            if not chunk:
                return {"ok": False, "error": "Signer disconnected during payload read"}
            resp_body.extend(chunk)

        body_str = resp_body.decode("utf-8", errors="replace")
        if status != 0:
            return {"ok": False, "error": body_str}

        try:
            parsed = json.loads(body_str)
            return {"ok": True, "data": parsed}
        except json.JSONDecodeError:
            return {"ok": True, "raw": body_str}


class HumbledWebHandler(BaseHTTPRequestHandler):
    signer_addr = "127.0.0.1:44555"
    static_dir = os.path.join(os.path.dirname(os.path.abspath(__file__)), "static")
    client_name = "web"

    def _send_json(self, status_code: int, data: dict):
        body = json.dumps(data).encode("utf-8")
        self.send_response(status_code)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Cache-Control", "no-cache, no-store, must-revalidate")
        self.send_header("X-Humbled-Client", self.client_name)
        self.end_headers()
        self.wfile.write(body)

    def _serve_file(self, filepath: str, content_type: str = None, cache_control: str = "no-cache"):
        if not os.path.exists(filepath) or not os.path.isfile(filepath):
            self.send_error(404, "File not found")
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
        self.send_header("X-Humbled-Client", self.client_name)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.end_headers()
        self.wfile.write(content)

    def do_GET(self):
        parsed = urlparse(self.path)
        path = parsed.path
        query = parse_qs(parsed.query)

        # 1. REST API endpoints
        if path == "/api/challenge":
            session_id = query.get("session", [""])[0]
            res = call_signer(self.signer_addr, OP_GET_CHALLENGE, {"session_id": session_id})
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/status":
            session_id = query.get("session", [""])[0]
            res = call_signer(self.signer_addr, OP_GET_SESSION_STATUS, {"session_id": session_id})
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/info":
            ver = call_signer(self.signer_addr, OP_GET_VERSION)
            pk = call_signer(self.signer_addr, OP_GET_PUBLIC_KEY)
            self._send_json(200, {"ok": True, "version": ver.get("data"), "public_key": pk.get("data")})
            return

        # 2. Static Assets Serving
        if path == "/" or path == "/index.html":
            self._serve_file(os.path.join(self.static_dir, "index.html"), "text/html; charset=utf-8")
            return

        # Normalized relative path
        rel_path = path.lstrip("/")
        norm_path = os.path.normpath(os.path.join(self.static_dir, rel_path))
        base_real = os.path.realpath(self.static_dir)

        # Prevent directory traversal
        if not os.path.realpath(norm_path).startswith(base_real):
            self.send_error(403, "Access denied")
            return

        if os.path.isfile(norm_path):
            cache_ctrl = "public, max-age=31536000, immutable" if "/_app/immutable/" in path else "no-cache"
            self._serve_file(norm_path, cache_control=cache_ctrl)
            return

        # Strict FR-08: Missing JS/CSS must return 404, NEVER fallback to HTML
        is_asset_request = (
            path.startswith("/_app/")
            or path.endswith((".js", ".css", ".map", ".json", ".svg", ".png", ".ico", ".woff", ".woff2"))
        )
        if is_asset_request:
            self.send_error(404, "Asset not found")
            return

        # SPA direct navigation fallback (e.g. /sandbox or /?session=...)
        index_file = os.path.join(self.static_dir, "index.html")
        if os.path.isfile(index_file):
            self._serve_file(index_file, "text/html; charset=utf-8")
            return

        self.send_error(404, "Endpoint not found")

    def do_POST(self):
        parsed = urlparse(self.path)
        path = parsed.path

        content_len = int(self.headers.get("Content-Length", 0))
        body_bytes = self.rfile.read(content_len) if content_len > 0 else b"{}"
        try:
            body = json.loads(body_bytes.decode("utf-8"))
        except json.JSONDecodeError:
            self._send_json(400, {"ok": False, "error": "Invalid JSON body"})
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
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/cancel":
            session_id = body.get("session_id", "")
            if not session_id:
                self._send_json(400, {"ok": False, "error": "session_id required"})
                return
            res = call_signer(self.signer_addr, OP_CANCEL_REQUEST, {"session_id": session_id})
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        self.send_error(404, "Endpoint not found")

    def log_message(self, format, *args):
        sys.stdout.write("[HTTP] %s - - [%s] %s\n" % (self.address_string(), self.log_date_time_string(), format % args))
        sys.stdout.flush()


def run_server(port: int = 44556, signer_addr: str = "127.0.0.1:44555", client: str = "web", static_dir: str = None):
    base_dir = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    if static_dir:
        resolved_static = os.path.abspath(static_dir)
    elif client == "web2":
        resolved_static = os.path.join(base_dir, "apps", "web2", "build")
    else:
        resolved_static = os.path.join(base_dir, "apps", "web", "static")

    if not os.path.exists(resolved_static):
        print(f"[WARN] Static directory does not exist: {resolved_static}")

    HumbledWebHandler.signer_addr = signer_addr
    HumbledWebHandler.static_dir = resolved_static
    HumbledWebHandler.client_name = client

    server_address = ("127.0.0.1", port)
    httpd = HTTPServer(server_address, HumbledWebHandler)
    print("=" * 80)
    print("Humbled Visual Authorization Web Server (PRD v0.2 & v0.3)")
    print(f"Active Client:        {client}")
    print(f"Serving Static Dir:   {resolved_static}")
    print(f"Serving UI at:        http://127.0.0.1:{port}/")
    print(f"Relaying to Signer:   tcp://{signer_addr}")
    print("Tagline: Your laptop can ask. The chip decides.")
    print("=" * 80)
    sys.stdout.flush()
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        print("\nShutting down web server...")
        httpd.server_close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Humbled Visual Authorization Web UI Server")
    parser.add_argument("--port", "-p", type=int, default=44556, help="Port to listen on (default: 44556)")
    parser.add_argument("--signer", "-s", type=str, default="127.0.0.1:44555", help="Address of Humbled signer (default: 127.0.0.1:44555)")
    parser.add_argument("--client", "-c", type=str, choices=["web", "web2"], default="web", help="Client UI to serve: web (default v0.2) or web2 (v0.3 SvelteKit)")
    parser.add_argument("--static-dir", type=str, default=None, help="Explicit static directory to serve (overrides --client)")
    args = parser.parse_args()
    run_server(port=args.port, signer_addr=args.signer, client=args.client, static_dir=args.static_dir)
