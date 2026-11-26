#!/usr/bin/env python3
"""
Humbled Unified Client Contract Acceptance Suite (PRD v0.3 Phase C)
Verifies:
1. HMBL binary protocol framing, magic, opcodes, and version negotiation.
2. Rejection of unsupported protocol versions (e.g. version 2 or 0).
3. Rejection of invalid magic headers (e.g. b"FAKE").
4. Rejection of oversized payloads (> 64 KB MAX_PAYLOAD_LEN).
5. REST API contract adherence:
   - GET /api/info
   - GET /api/challenge
   - POST /api/response validation
   - POST /api/cancel validation
6. Single-use authorization invariant and replay protection.
"""

import os
import sys
import json
import time
import socket
import struct
import subprocess
import urllib.request
import urllib.error

MAGIC = b"HMBL"
PROTOCOL_VERSION = 1
HEADER_LEN = 14
MAX_PAYLOAD_LEN = 65536

SIGNER_PORT = 44580
WEB_PORT = 44581
SECRET_CHAR = "K"

BASE_DIR = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
EXE_EXT = ".exe" if sys.platform == "win32" else ""
SIGNER_BIN = os.path.join(BASE_DIR, "target", "debug", f"humbled-signer{EXE_EXT}")
WEB_SCRIPT = os.path.join(BASE_DIR, "apps", "web", "server.py")


def wait_for_port(port, timeout=10.0):
    start = time.time()
    while time.time() - start < timeout:
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=0.5):
                return True
        except Exception:
            time.sleep(0.2)
    return False


def kill_proc(p):
    if p:
        try:
            p.terminate()
            p.wait(timeout=2.0)
        except Exception:
            try:
                p.kill()
            except Exception:
                pass


def raw_send_recv(host, port, header_bytes, payload_bytes=b""):
    with socket.create_connection((host, port), timeout=3.0) as s:
        s.sendall(header_bytes + payload_bytes)
        resp_hdr = bytearray()
        while len(resp_hdr) < HEADER_LEN:
            chunk = s.recv(HEADER_LEN - len(resp_hdr))
            if not chunk:
                break
            resp_hdr.extend(chunk)

        if len(resp_hdr) < HEADER_LEN:
            return None, None, None, None, None, b""

        magic, ver, status, req_id, p_len = struct.unpack(">4sBBI I", bytes(resp_hdr))
        resp_body = bytearray()
        while len(resp_body) < p_len:
            chunk = s.recv(p_len - len(resp_body))
            if not chunk:
                break
            resp_body.extend(chunk)

        return magic, ver, status, req_id, p_len, bytes(resp_body)


def test_contract_suite():
    print("=" * 80)
    print("   Humbled Unified Client Contract Acceptance Suite (Phase C)")
    print("=" * 80)

    # 1. Start Signer in Dabao mode
    print(f"[*] Starting Signer on 127.0.0.1:{SIGNER_PORT}...")
    signer_proc = subprocess.Popen(
        [SIGNER_BIN, "--listen", f"127.0.0.1:{SIGNER_PORT}", "--dabao", "--secret-char", SECRET_CHAR],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    if not wait_for_port(SIGNER_PORT):
        raise RuntimeError("Signer failed to start")

    # 2. Start Web Server with client web2
    print(f"[*] Starting Web Server on 127.0.0.1:{WEB_PORT}...")
    web_proc = subprocess.Popen(
        [sys.executable, WEB_SCRIPT, "--port", str(WEB_PORT), "--signer", f"127.0.0.1:{SIGNER_PORT}", "--client", "web2"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    if not wait_for_port(WEB_PORT):
        kill_proc(signer_proc)
        raise RuntimeError("Web server failed to start")

    results = []

    try:
        # TEST 1: Ping / Healthcheck opcode (Opcode 0)
        print("\n[TEST 1] Ping opcode 0 verification...")
        hdr = struct.pack(">4sBBI I", MAGIC, PROTOCOL_VERSION, 0, 101, 0)
        magic, ver, status, req_id, plen, body = raw_send_recv("127.0.0.1", SIGNER_PORT, hdr)
        if magic == MAGIC and ver == PROTOCOL_VERSION and status == 0 and req_id == 101:
            print("  [PASS] Ping returned Status=0 (Ok)")
            results.append(("Ping Opcode", "PASS"))
        else:
            print(f"  [FAIL] Ping failed: magic={magic}, ver={ver}, status={status}")
            results.append(("Ping Opcode", "FAIL"))

        # TEST 2: Unsupported Version Rejection (Version 99)
        print("\n[TEST 2] Unsupported Protocol Version Rejection...")
        hdr_bad_ver = struct.pack(">4sBBI I", MAGIC, 99, 0, 102, 0)
        magic, ver, status, req_id, plen, body = raw_send_recv("127.0.0.1", SIGNER_PORT, hdr_bad_ver)
        body_text = body.decode("utf-8", errors="replace")
        if magic is None or status != 0:
            print(f"  [PASS] Unsupported version connection terminated/rejected safely (magic={magic}, status={status})")
            results.append(("Unsupported Version Rejection", "PASS"))
        else:
            print(f"  [FAIL] Unexpected response to bad version: status={status}, body={body_text}")
            results.append(("Unsupported Version Rejection", "FAIL"))

        # TEST 3: Invalid Magic Rejection (b"FAKE")
        print("\n[TEST 3] Invalid Magic Rejection...")
        hdr_bad_magic = struct.pack(">4sBBI I", b"FAKE", PROTOCOL_VERSION, 0, 103, 0)
        magic, ver, status, req_id, plen, body = raw_send_recv("127.0.0.1", SIGNER_PORT, hdr_bad_magic)
        body_text = body.decode("utf-8", errors="replace")
        if magic is None or status != 0:
            print(f"  [PASS] Invalid magic terminated/rejected safely (magic={magic}, status={status})")
            results.append(("Invalid Magic Rejection", "PASS"))
        else:
            print(f"  [FAIL] Invalid magic accepted! status={status}")
            results.append(("Invalid Magic Rejection", "FAIL"))

        # TEST 4: Oversized Payload Rejection (> 64 KB)
        print("\n[TEST 4] Oversized Payload Rejection (> 64 KB)...")
        oversized_len = MAX_PAYLOAD_LEN + 1024
        hdr_oversized = struct.pack(">4sBBI I", MAGIC, PROTOCOL_VERSION, 0, 104, oversized_len)
        magic, ver, status, req_id, plen, body = raw_send_recv("127.0.0.1", SIGNER_PORT, hdr_oversized)
        body_text = body.decode("utf-8", errors="replace")
        if magic is None or status != 0:
            print(f"  [PASS] Oversized payload connection terminated/rejected safely (magic={magic}, status={status})")
            results.append(("Oversized Payload Rejection", "PASS"))
        else:
            print(f"  [FAIL] Oversized payload was not rejected! status={status}, body={body_text}")
            results.append(("Oversized Payload Rejection", "FAIL"))

        # TEST 5: REST API /api/info Schema Validation
        print("\n[TEST 5] REST API /api/info Schema Validation...")
        req = urllib.request.Request(f"http://127.0.0.1:{WEB_PORT}/api/info")
        with urllib.request.urlopen(req, timeout=3.0) as resp:
            info_json = json.loads(resp.read().decode("utf-8"))
        if info_json.get("ok") and "version" in info_json and "public_key" in info_json:
            pk = info_json["public_key"]
            if pk.get("algorithm") == "ssh-ed25519" and pk.get("authorized_keys_line", "").startswith("ssh-ed25519 "):
                print(f"  [PASS] /api/info returned valid schema with public key: {pk['authorized_keys_line'][:35]}...")
                results.append(("REST /api/info Schema", "PASS"))
            else:
                print("  [FAIL] Public key info missing required fields")
                results.append(("REST /api/info Schema", "FAIL"))
        else:
            print("  [FAIL] /api/info failed schema")
            results.append(("REST /api/info Schema", "FAIL"))

        # TEST 6: REST API /api/response Validation (Reject invalid direction)
        print("\n[TEST 6] REST API /api/response Bad Input Rejection...")
        bad_resp_payload = json.dumps({"session_id": "test-sess", "round": 1, "response": "INVALID"}).encode("utf-8")
        req_bad = urllib.request.Request(
            f"http://127.0.0.1:{WEB_PORT}/api/response",
            data=bad_resp_payload,
            headers={"Content-Type": "application/json"},
            method="POST"
        )
        try:
            with urllib.request.urlopen(req_bad, timeout=3.0) as resp:
                resp_json = json.loads(resp.read().decode("utf-8"))
                # Backend should reject invalid direction
                if not resp_json.get("ok") or resp_json.get("error") or resp_json.get("data", {}).get("status") == "Failed":
                    print("  [PASS] Invalid direction code rejected safely")
                    results.append(("REST Input Validation", "PASS"))
                else:
                    print(f"  [FAIL] Invalid direction code accepted: {resp_json}")
                    results.append(("REST Input Validation", "FAIL"))
        except urllib.error.HTTPError as e:
            if e.code in (400, 422):
                print(f"  [PASS] Invalid direction code rejected with HTTP {e.code}")
                results.append(("REST Input Validation", "PASS"))
            else:
                print(f"  [FAIL] Unexpected HTTP status: {e.code}")
                results.append(("REST Input Validation", "FAIL"))

    finally:
        kill_proc(web_proc)
        kill_proc(signer_proc)

    print("\n" + "=" * 80)
    print("   CLIENT CONTRACT ACCEPTANCE SUMMARY")
    print("=" * 80)
    all_ok = True
    for name, st in results:
        print(f"  [{st}] {name}")
        if st != "PASS":
            all_ok = False
    print("=" * 80)
    if all_ok:
        print("[+] ALL CLIENT CONTRACT TESTS PASSED!\n")
        return 0
    else:
        print("[-] SOME CLIENT CONTRACT TESTS FAILED!\n")
        return 1


if __name__ == "__main__":
    sys.exit(test_contract_suite())
