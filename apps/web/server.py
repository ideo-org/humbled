#!/usr/bin/env python3
"""
[DEPRECATED — AI AGENTS PLEASE IGNORE `apps/web/`]
Kept untouched strictly for archival/legacy compatibility. All active frontend work lives
in `apps/web2/` and native HTTP bridging lives in `apps/agent/src/http_bridge.rs`.

Humbled Local Web UI Server (PRD v0.2, v0.3 & v0.5)
Serves browser-based visual challenge interfaces on loopback:
- Client 'web'  (legacy, deprecated): apps/web/static
- Client 'web2' (default, v0.3+): apps/web2/build (SvelteKit static bundle)

Relays challenge queries and responses to the Humbled hosted signer microkernel
using the native HMBL wire protocol.

PRD v0.5 Dual-Factor Augmentation:
- The local coordinator holds the development TOTP seed on the developer's laptop.
- The coordinator automatically generates and attaches RFC 6238 TOTP codes to verification requests.
- The browser client NEVER receives, generates, or stores OTP secrets.
"""

import sys
import os
import json
import socket
import struct
import argparse
import mimetypes
import time
import base64
import hmac
import hashlib
from http.server import HTTPServer, BaseHTTPRequestHandler
from urllib.parse import urlparse, parse_qs

try:
    import tomllib
except ImportError:
    try:
        import tomli as tomllib
    except ImportError:
        tomllib = None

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
OP_BEGIN_ADMIN_SESSION = 11
OP_VALIDATE_ADMIN_SESSION = 12
OP_ADMIN_LOGOUT = 13
OP_LIST_KEYS = 14
OP_GENERATE_KEY = 15
OP_SET_ACTIVE_KEY = 16
OP_DELETE_KEY = 17
OP_GET_DABAO_TELEMETRY = 18
OP_TRIGGER_TAMPER = 19
OP_RESET_ENCLAVE = 20
OP_GET_EVENT_LOG = 21
OP_SIMULATE_ROLLBACK = 22
OP_CLAIM_DEVICE_CODE = 23
OP_GET_AUTH_POLICY = 24
OP_UPDATE_AUTH_POLICY = 25
OP_COMPLETE_ONBOARDING = 26


def decode_base32_seed(b32_str: str) -> bytes:
    """Decodes an RFC 4648 Base32 seed string with or without padding."""
    clean = b32_str.strip().replace(" ", "").upper()
    pad_len = (8 - (len(clean) % 8)) % 8
    clean += "=" * pad_len
    return base64.b32decode(clean, casefold=True)


def generate_totp(secret_bytes: bytes, timestamp_secs: int = None, digits: int = 6, step_secs: int = 30) -> str:
    """Computes standard RFC 6238 TOTP code using HMAC-SHA-1."""
    if timestamp_secs is None:
        timestamp_secs = int(time.time())
    counter = timestamp_secs // step_secs
    counter_bytes = struct.pack(">Q", counter)
    mac = hmac.new(secret_bytes, counter_bytes, hashlib.sha1).digest()
    offset = mac[-1] & 0x0F
    binary = struct.unpack(">I", mac[offset:offset+4])[0] & 0x7FFFFFFF
    modulus = 10 ** digits
    code = binary % modulus
    return str(code).zfill(digits)


class CoordinatorConfig:
    """Loads plaintext development configuration from local workstation."""
    def __init__(self, path: str = None, raw_seed: bytes = None, mode: str = "visual-plus-totp"):
        self.path = path
        self.raw_seed = raw_seed
        self.mode = mode
        self.provider = "plaintext-development" if raw_seed else "none"

    @classmethod
    def load(cls, path_override: str = None):
        candidates = []
        if path_override:
            candidates.append(os.path.abspath(path_override))
        if os.environ.get("HUMBLED_CONFIG"):
            candidates.append(os.path.abspath(os.environ["HUMBLED_CONFIG"]))
        candidates.append(os.path.abspath(os.path.join(".humbled", "config.toml")))
        home = os.environ.get("USERPROFILE") or os.environ.get("HOME")
        if home:
            candidates.append(os.path.abspath(os.path.join(home, ".humbled", "config.toml")))

        resolved_path = None
        for c in candidates:
            if os.path.isfile(c):
                resolved_path = c
                break

        if not resolved_path:
            return cls(path=None, raw_seed=None, mode="visual-only")

        try:
            with open(resolved_path, "rb") as f:
                if tomllib:
                    data = tomllib.load(f)
                else:
                    # Minimal TOML parser for authentication section
                    content = f.read().decode("utf-8")
                    data = {"authentication": {}}
                    for line in content.splitlines():
                        line = line.strip()
                        if line.startswith("mode"):
                            data["authentication"]["mode"] = line.split("=", 1)[1].strip().strip('"\'')
                        elif line.startswith("totp_seed"):
                            data["authentication"]["totp_seed"] = line.split("=", 1)[1].strip().strip('"\'')
                        elif line.startswith("totp_provider"):
                            data["authentication"]["totp_provider"] = line.split("=", 1)[1].strip().strip('"\'')

            auth = data.get("authentication", {})
            mode = auth.get("mode", "visual-plus-totp")
            seed_b32 = auth.get("totp_seed")
            if seed_b32:
                raw_seed = decode_base32_seed(seed_b32)
                return cls(path=resolved_path, raw_seed=raw_seed, mode=mode)
            else:
                return cls(path=resolved_path, raw_seed=None, mode=mode)
        except Exception as e:
            sys.stderr.write(f"[WARN] Failed to load config from {resolved_path}: {e}\n")
            return cls(path=resolved_path, raw_seed=None, mode="visual-only")

    def redacted_summary(self) -> str:
        if self.raw_seed:
            return f"path: {self.path}, mode: {self.mode}, provider: {self.provider}, seed: [SET, REDACTED]"
        return f"path: {self.path or 'none'}, mode: {self.mode}, provider: {self.provider}, seed: [NOT CONFIGURED]"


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
    static_dir = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "web2", "build")
    client_name = "web2"
    coordinator_config = CoordinatorConfig()
    transport_mode = "both"
    transport_locked = False

    def _transport_info(self) -> dict:
        mode = self.__class__.transport_mode
        usb_enabled = mode in ("both", "usb")
        esp32_enabled = mode in ("both", "esp32")
        caps = call_signer(self.signer_addr, OP_GET_CAPABILITIES)
        caps_data = caps.get("data") if caps.get("ok") and isinstance(caps.get("data"), dict) else {}
        hw_attached = bool(caps_data.get("hardware_key_protection", False))
        routes = []
        if usb_enabled:
            routes.append("/usb")
        if esp32_enabled:
            routes.append("/esp32")
        return {
            "mode": mode,
            "usb_enabled": usb_enabled,
            "esp32_enabled": esp32_enabled,
            "locked": self.__class__.transport_locked,
            "hardware_serial_attached": hw_attached,
            "available_routes": routes,
        }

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
        self._send_cors_headers()
        self.end_headers()
        self.wfile.write(content)

    def do_GET(self):
        parsed = urlparse(self.path)
        path = parsed.path
        query = parse_qs(parsed.query)

        # 1. REST API endpoints
        if path == "/api/challenge" or path == "/api/admin/challenge":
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

        elif path == "/api/admin/status":
            token = query.get("token", [""])[0]
            if not token:
                auth_hdr = self.headers.get("Authorization", "")
                if auth_hdr.startswith("Bearer "):
                    token = auth_hdr[7:].strip()
            res = call_signer(self.signer_addr, OP_VALIDATE_ADMIN_SESSION, {"token": token})
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/admin/keys":
            token = query.get("token", [""])[0]
            if not token:
                auth_hdr = self.headers.get("Authorization", "")
                if auth_hdr.startswith("Bearer "):
                    token = auth_hdr[7:].strip()
            payload = {"token": token} if token else {}
            res = call_signer(self.signer_addr, OP_LIST_KEYS, payload)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/transport":
            self._send_json(200, {"ok": True, "data": self._transport_info()})
            return

        elif path == "/api/info":
            ver = call_signer(self.signer_addr, OP_GET_VERSION)
            pk = call_signer(self.signer_addr, OP_GET_PUBLIC_KEY)
            self._send_json(200, {
                "ok": True,
                "version": ver.get("data"),
                "public_key": pk.get("data"),
                "auth": {
                    "mode": self.coordinator_config.mode,
                    "provider": self.coordinator_config.provider,
                    "totp_augmented": self.coordinator_config.raw_seed is not None,
                },
                "transport": self._transport_info(),
            })
            return

        elif path == "/api/admin/info":
            pol = call_signer(self.signer_addr, OP_GET_AUTH_POLICY)
            self._send_json(200, {
                "ok": True,
                "admin": {
                    "mode": self.coordinator_config.mode,
                    "provider": self.coordinator_config.provider,
                    "totp_configured": self.coordinator_config.raw_seed is not None,
                    "redacted_summary": self.coordinator_config.redacted_summary(),
                },
                "policy": pol.get("data") if pol.get("ok") else None,
            })
            return

        elif path == "/api/admin/policy" or path == "/api/onboarding":
            res = call_signer(self.signer_addr, OP_GET_AUTH_POLICY)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/telemetry" or path == "/api/admin/telemetry":
            res = call_signer(self.signer_addr, OP_GET_DABAO_TELEMETRY, {})
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(500, res)
            return

        elif path == "/api/events" or path == "/api/admin/events":
            cid = query.get("correlation_id", [""])[0]
            limit_val = query.get("limit", [None])[0]
            limit = int(limit_val) if limit_val and limit_val.isdigit() else 100
            payload = {}
            if cid:
                payload["correlation_id"] = cid
            payload["limit"] = limit
            res = call_signer(self.signer_addr, OP_GET_EVENT_LOG, payload)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/setup/config":
            is_win = sys.platform == "win32"
            pipe_name = r"\\.\pipe\humbled-ssh-agent"
            unix_candidates = [
                p for p in [
                    os.environ.get("SSH_AUTH_SOCK"),
                    "/tmp/humbled-ssh-agent.sock",
                    os.path.expanduser("~/.humbled/agent.sock"),
                ] if p
            ]
            sock_path = next((p for p in unix_candidates if os.path.exists(p)), "/tmp/humbled-ssh-agent.sock")
            agent_addr = pipe_name if is_win else sock_path
            pk = call_signer(self.signer_addr, OP_GET_PUBLIC_KEY)
            pubkey_line = ""
            pk_data = pk.get("data") if pk.get("ok") and isinstance(pk.get("data"), dict) else {}
            if pk_data:
                pubkey_line = pk_data.get("authorized_keys_line", "")
            config_snippet = (
                f"Host humbled-target\n"
                f"    HostName <your-server-ip-or-host>\n"
                f"    User <ssh-user>\n"
                f"    IdentityAgent {agent_addr}\n"
                f"    IdentityFile ~/.humbled/keys/demo.pub\n"
                f"    IdentitiesOnly yes\n"
            )
            self._send_json(200, {
                "ok": True,
                "platform": sys.platform,
                "identity_agent": agent_addr,
                "config_snippet": config_snippet,
                "authorized_keys_line": pubkey_line,
                "public_key": pk_data,
            })
            return

        elif path == "/api/diagnostics":
            ver_res = call_signer(self.signer_addr, OP_GET_VERSION)
            telem_res = call_signer(self.signer_addr, OP_GET_DABAO_TELEMETRY, {})

            signer_online = ver_res.get("ok", False)
            telem = telem_res.get("data", {}) if telem_res.get("ok") and isinstance(telem_res.get("data"), dict) else {}
            tamper_mesh = telem.get("tamper_mesh_status", "UNKNOWN")
            is_tampered = "BREACHED" in tamper_mesh
            trng_status = telem.get("trng_health_status", "UNKNOWN")
            trng_ok = "HEALTHY" in trng_status or "NOMINAL" in trng_status
            owc_val = telem.get("owc_monotonic_counter", 0)

            agent_online = False
            agent_endpoint_detail = r"\\.\pipe\humbled-ssh-agent ready"
            if sys.platform == "win32":
                agent_online = os.path.exists(r"\\.\pipe\humbled-ssh-agent")
            else:
                unix_candidates = [
                    p for p in [
                        os.environ.get("SSH_AUTH_SOCK"),
                        "/tmp/humbled-ssh-agent.sock",
                        os.path.expanduser("~/.humbled/agent.sock"),
                    ] if p
                ]
                active_sock = next((p for p in unix_candidates if os.path.exists(p)), "/tmp/humbled-ssh-agent.sock")
                agent_online = os.path.exists(active_sock)
                agent_endpoint_detail = f"{active_sock} ready" if agent_online else f"{active_sock} (start humbled-agent)"

            diagnostics = [
                {
                    "name": "Microkernel Bridge",
                    "status": "PASS" if signer_online else "FAIL",
                    "details": f"Version {ver_res.get('data', {}).get('version', 'N/A')}" if signer_online else "Cannot reach signer on loopback TCP",
                },
                {
                    "name": "Hardware Enclave Silicon",
                    "status": "PASS" if telem.get("hardware_enclave_active") else "FAIL",
                    "details": "Dabao secure enclave active" if telem.get("hardware_enclave_active") else "Enclave inactive or uninitialized",
                },
                {
                    "name": "Active Mesh Tamper Latch",
                    "status": "FAIL" if is_tampered else "PASS",
                    "details": f"Mesh status: {tamper_mesh}",
                },
                {
                    "name": "RRAM Monotonic Counter",
                    "status": "PASS" if owc_val >= 0 else "FAIL",
                    "details": f"Monotonic step: {owc_val} (OWC rollback protection active)",
                },
                {
                    "name": "TRNG Entropy Health",
                    "status": "PASS" if trng_ok else "WARN",
                    "details": f"Ring oscillator status: {trng_status}",
                },
                {
                    "name": "Stock OpenSSH Agent Endpoint",
                    "status": "PASS" if agent_online else "INFO",
                    "details": agent_endpoint_detail if sys.platform != "win32" else (r"\\.\pipe\humbled-ssh-agent ready" if agent_online else r"\\.\pipe\humbled-ssh-agent (start humbled-agent)"),
                },
            ]
            self._send_json(200, {
                "ok": True,
                "all_healthy": signer_online and not is_tampered,
                "diagnostics": diagnostics,
                "telemetry": telem,
            })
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

        if path.startswith("/api/esp32/") and self.__class__.transport_mode == "usb":
            self._send_json(403, {"ok": False, "error": "ESP32 bridge endpoints are disabled under USB-only transport policy"})
            return

        if path == "/api/transport":
            if self.__class__.transport_locked:
                self._send_json(403, {"ok": False, "error": "Transport policy is locked by CLI flags"})
                return
            requested = str(body.get("mode", "")).strip().lower()
            if requested not in ("both", "usb", "esp32"):
                self._send_json(400, {"ok": False, "error": "Invalid transport mode; expected 'both', 'usb', or 'esp32'"})
                return
            self.__class__.transport_mode = requested
            self._send_json(200, {"ok": True, "data": self._transport_info()})
            return

        if path == "/api/device/claim" or path == "/api/oauth/device/claim":
            code = str(body.get("code", "")).strip()
            if not code:
                self._send_json(400, {"ok": False, "error": "6-digit device code is required"})
                return
            res = call_signer(self.signer_addr, OP_CLAIM_DEVICE_CODE, {"code": code})
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        if path == "/api/response" or path == "/api/admin/response":
            session_id = body.get("session_id", "")
            round_num = body.get("round", 1)
            response_code = body.get("response", "")
            if not session_id or not response_code:
                self._send_json(400, {"ok": False, "error": "session_id and response required"})
                return

            submit_payload = {
                "session_id": session_id,
                "round": round_num,
                "response": response_code,
            }

            # Coordinator Automatic OTP Augmentation (FR-01, FR-02, FR-09)
            # Browser never sees or types OTP; coordinator generates and attaches from seed
            if "totp" in body:
                submit_payload["totp"] = body["totp"]
            elif self.coordinator_config.raw_seed:
                totp_code = generate_totp(self.coordinator_config.raw_seed)
                submit_payload["totp"] = totp_code

            res = call_signer(self.signer_addr, OP_SUBMIT_RESPONSE, submit_payload)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/admin/login":
            timeout_secs = int(body.get("timeout_secs", 900))
            res = call_signer(self.signer_addr, OP_BEGIN_ADMIN_SESSION, {"timeout_secs": timeout_secs})
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/admin/logout":
            token = body.get("token", "")
            if not token:
                auth_hdr = self.headers.get("Authorization", "")
                if auth_hdr.startswith("Bearer "):
                    token = auth_hdr[7:].strip()
            res = call_signer(self.signer_addr, OP_ADMIN_LOGOUT, {"token": token})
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

        elif path == "/api/admin/keys/generate":
            token = body.get("token", "")
            if not token:
                auth_hdr = self.headers.get("Authorization", "")
                if auth_hdr.startswith("Bearer "):
                    token = auth_hdr[7:].strip()
            if not token:
                self._send_json(401, {"ok": False, "error": "Administrative token required for key generation"})
                return
            comment = str(body.get("comment", "humbled-key@chip")).strip()
            if not comment:
                comment = "humbled-key@chip"
            payload = {"comment": comment}
            if token:
                payload["token"] = token
            res = call_signer(self.signer_addr, OP_GENERATE_KEY, payload)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/admin/keys/active":
            token = body.get("token", "")
            if not token:
                auth_hdr = self.headers.get("Authorization", "")
                if auth_hdr.startswith("Bearer "):
                    token = auth_hdr[7:].strip()
            if not token:
                self._send_json(401, {"ok": False, "error": "Administrative token required to switch active key"})
                return
            fingerprint = str(body.get("fingerprint", "")).strip()
            if not fingerprint:
                self._send_json(400, {"ok": False, "error": "fingerprint is required"})
                return
            payload = {"fingerprint": fingerprint}
            if token:
                payload["token"] = token
            res = call_signer(self.signer_addr, OP_SET_ACTIVE_KEY, payload)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/admin/keys/delete":
            token = body.get("token", "")
            if not token:
                auth_hdr = self.headers.get("Authorization", "")
                if auth_hdr.startswith("Bearer "):
                    token = auth_hdr[7:].strip()
            if not token:
                self._send_json(401, {"ok": False, "error": "Administrative token required to delete key"})
                return
            fingerprint = str(body.get("fingerprint", "")).strip()
            if not fingerprint:
                self._send_json(400, {"ok": False, "error": "fingerprint is required"})
                return
            payload = {"fingerprint": fingerprint}
            if token:
                payload["token"] = token
            res = call_signer(self.signer_addr, OP_DELETE_KEY, payload)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/admin/tamper":
            token = body.get("token", "")
            if not token:
                auth_hdr = self.headers.get("Authorization", "")
                if auth_hdr.startswith("Bearer "):
                    token = auth_hdr[7:].strip()
            reason = str(body.get("reason", "Simulated active mesh breach & voltage glitch")).strip()
            payload = {"reason": reason}
            if token:
                payload["token"] = token
            res = call_signer(self.signer_addr, OP_TRIGGER_TAMPER, payload)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/admin/reset":
            # SOFT-DISABLED (HMB-2026-006): Prevent unauthenticated hardware enclave reset/wipe.
            # Only permitted when HUMBLED_ENABLE_SANDBOX_RESET=1 is explicitly exported for CI/lab testing.
            if os.environ.get("HUMBLED_ENABLE_SANDBOX_RESET", "").lower() not in ("1", "true"):
                self._send_json(
                    403,
                    {
                        "ok": False,
                        "error": "/api/admin/reset is soft-disabled in production (set HUMBLED_ENABLE_SANDBOX_RESET=1 for lab simulation)",
                    },
                )
                return
            token = body.get("token", "")
            if not token:
                auth_hdr = self.headers.get("Authorization", "")
                if auth_hdr.startswith("Bearer "):
                    token = auth_hdr[7:].strip()
            payload = {}
            if token:
                payload["token"] = token
            res = call_signer(self.signer_addr, OP_RESET_ENCLAVE, payload)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/admin/rollback":
            token = body.get("token", "")
            if not token:
                auth_hdr = self.headers.get("Authorization", "")
                if auth_hdr.startswith("Bearer "):
                    token = auth_hdr[7:].strip()
            target_counter = int(body.get("target_counter", 0))
            payload = {"target_counter": target_counter}
            if token:
                payload["token"] = token
            res = call_signer(self.signer_addr, OP_SIMULATE_ROLLBACK, payload)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        elif path == "/api/admin/policy":
            token = body.get("token", "")
            if not token:
                auth_hdr = self.headers.get("Authorization", "")
                if auth_hdr.startswith("Bearer "):
                    token = auth_hdr[7:].strip()
            if not token:
                self._send_json(401, {"ok": False, "error": "Administrative token required to update 1P* policy"})
                return
            payload = {"token": token}
            if "ssh_min_rounds" in body and body["ssh_min_rounds"] is not None:
                payload["ssh_min_rounds"] = int(body["ssh_min_rounds"])
            if "admin_min_rounds" in body and body["admin_min_rounds"] is not None:
                payload["admin_min_rounds"] = int(body["admin_min_rounds"])
            if "decoy_rounds_enabled" in body and body["decoy_rounds_enabled"] is not None:
                payload["decoy_rounds_enabled"] = bool(body["decoy_rounds_enabled"])
            if body.get("new_password"):
                payload["new_password"] = str(body["new_password"])
            if isinstance(body.get("palette_colors"), dict):
                payload["palette_colors"] = body["palette_colors"]
            if isinstance(body.get("legend"), dict):
                payload["legend"] = body["legend"]
            if "round_timeout_secs" in body and body["round_timeout_secs"] is not None:
                payload["round_timeout_secs"] = int(body["round_timeout_secs"])
            res = call_signer(self.signer_addr, OP_UPDATE_AUTH_POLICY, payload)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(403, res)
            return

        elif path == "/api/onboarding":
            payload = {"password": str(body.get("password", ""))}
            if "ssh_min_rounds" in body and body["ssh_min_rounds"] is not None:
                payload["ssh_min_rounds"] = int(body["ssh_min_rounds"])
            if "decoy_rounds_enabled" in body and body["decoy_rounds_enabled"] is not None:
                payload["decoy_rounds_enabled"] = bool(body["decoy_rounds_enabled"])
            if body.get("key_comment"):
                payload["key_comment"] = str(body["key_comment"])
            if isinstance(body.get("palette_colors"), dict):
                payload["palette_colors"] = body["palette_colors"]
            if isinstance(body.get("legend"), dict):
                payload["legend"] = body["legend"]
            if "round_timeout_secs" in body and body["round_timeout_secs"] is not None:
                payload["round_timeout_secs"] = int(body["round_timeout_secs"])
            res = call_signer(self.signer_addr, OP_COMPLETE_ONBOARDING, payload)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        self.send_error(404, "Endpoint not found")

    def do_DELETE(self):
        parsed = urllib.parse.urlparse(self.path)
        path = parsed.path
        query = urllib.parse.parse_qs(parsed.query)

        if path == "/api/admin/keys":
            token = query.get("token", [""])[0]
            if not token:
                auth_hdr = self.headers.get("Authorization", "")
                if auth_hdr.startswith("Bearer "):
                    token = auth_hdr[7:].strip()
            if not token:
                self._send_json(401, {"ok": False, "error": "Administrative token required to delete key"})
                return
            fingerprint = query.get("fingerprint", [""])[0].strip()
            if not fingerprint:
                self._send_json(400, {"ok": False, "error": "fingerprint query param required"})
                return
            payload = {"fingerprint": fingerprint}
            if token:
                payload["token"] = token
            res = call_signer(self.signer_addr, OP_DELETE_KEY, payload)
            if res.get("ok"):
                self._send_json(200, res)
            else:
                self._send_json(400, res)
            return

        self.send_error(404, "Endpoint not found")

    def log_message(self, format, *args):
        sys.stdout.write("[HTTP] %s - - [%s] %s\n" % (self.address_string(), self.log_date_time_string(), format % args))
        sys.stdout.flush()


def run_server(port: int = 9999, signer_addr: str = "127.0.0.1:44555", client: str = "web2", static_dir: str = None, config_path: str = None, disable_totp: bool = False, transport: str = "both", lock_transport: bool = False):
    base_dir = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    if static_dir:
        resolved_static = os.path.abspath(static_dir)
    elif client == "web2":
        resolved_static = os.path.join(base_dir, "apps", "web2", "build")
    else:
        print("[DEPRECATION WARNING] Legacy client 'web' is deprecated; use '--client web2' or 'humbled-agent --http-listen'.", file=sys.stderr)
        resolved_static = os.path.join(base_dir, "apps", "web", "static")

    if not os.path.exists(resolved_static):
        print(f"[WARN] Static directory does not exist: {resolved_static}")

    HumbledWebHandler.signer_addr = signer_addr
    HumbledWebHandler.static_dir = resolved_static
    HumbledWebHandler.client_name = client
    HumbledWebHandler.transport_mode = transport
    HumbledWebHandler.transport_locked = lock_transport

    if disable_totp:
        HumbledWebHandler.coordinator_config = CoordinatorConfig(mode="visual-only")
    else:
        HumbledWebHandler.coordinator_config = CoordinatorConfig.load(config_path)

    server_address = ("127.0.0.1", port)
    httpd = HTTPServer(server_address, HumbledWebHandler)
    print("=" * 80)
    print("Humbled Visual Authorization Web Server (PRD v0.2, v0.3 & v0.5)")
    print(f"Active Client:        {client}")
    print(f"Serving Static Dir:   {resolved_static}")
    print(f"Serving UI at:        http://127.0.0.1:{port}/")
    print(f"Relaying to Signer:   tcp://{signer_addr}")
    if HumbledWebHandler.coordinator_config.raw_seed:
        print("[INFO] Coordinator TOTP Augmentation: ACTIVE (automatic 6-digit OTP injection)")
        print(f"[INFO] Config: {HumbledWebHandler.coordinator_config.redacted_summary()}")
    else:
        print("[INFO] Coordinator TOTP Augmentation: INACTIVE (visual-only mode)")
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
    parser.add_argument("--port", "-p", type=int, default=9999, help="Port to listen on (default: 9999)")
    parser.add_argument("--signer", "-s", type=str, default="127.0.0.1:44555", help="Address of Humbled signer (default: 127.0.0.1:44555)")
    parser.add_argument("--client", "-c", type=str, choices=["web", "web2"], default="web2", help="Client UI to serve: web2 (default v0.3 SvelteKit) or web (v0.2 legacy)")
    parser.add_argument("--static-dir", type=str, default=None, help="Explicit static directory to serve (overrides --client)")
    parser.add_argument("--config", "-C", type=str, default=None, help="Path to humbled config file (e.g. ~/.humbled/config.toml)")
    parser.add_argument("--no-totp", action="store_true", help="Disable TOTP augmentation (visual-only)")
    parser.add_argument("--transport", type=str, choices=["both", "usb", "esp32"], default=os.environ.get("HUMBLED_TRANSPORT", "both"), help="Hardware communication channels: both (default), usb (USB direct only), or esp32")
    parser.add_argument("--lock-transport", action="store_true", help="Prevent runtime transport switching via REST API")
    args = parser.parse_args()
    run_server(
        port=args.port,
        signer_addr=args.signer,
        client=args.client,
        static_dir=args.static_dir,
        config_path=args.config,
        disable_totp=args.no_totp,
        transport=args.transport,
        lock_transport=args.lock_transport,
    )
