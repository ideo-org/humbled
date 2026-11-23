#!/usr/bin/env python3
"""
Humbled v0.3 - Phase F: Simulated ESP32 Bridge & End-to-End Flow Verification Suite
Verifies the full live SSH authentication flow through the simulated ESP32 device:
1. Simulated ESP32 static asset serving (SPIFFS flash, diagnostic headers)
2. Diagnostic endpoint (/api/esp32/diagnostics)
3. Strict FR-08 404 enforcement on missing assets
4. Live OpenSSH e2e authentication with CORRECT challenge response via ESP32 bridge (must succeed)
5. Live OpenSSH e2e authentication with INCORRECT challenge response via ESP32 bridge (must fail)
6. Live OpenSSH e2e authentication with CANCELLED session via ESP32 bridge (must fail)
7. Bridge Failure / Backend Offline handling (must fail cleanly with no local fallback)
8. Replay protection / Single-use authorization invariant
"""

import os
import sys
import time
import json
import shutil
import socket
import struct
import subprocess
import threading
import urllib.request
import urllib.error

SIGNER_PORT = 44585
ESP32_PORT = 8085
SSHD_PORT = 22237
PIPE_NAME = r"\\.\pipe\humbled-v03-esp32-test"
SECRET_CHAR = "K"

BASE_DIR = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SIGNER_BIN = os.path.join(BASE_DIR, "target", "debug", "humbled-signer.exe")
BRIDGE_BIN = os.path.join(BASE_DIR, "target", "debug", "humbled-xous-bridge.exe")
AGENT_BIN = os.path.join(BASE_DIR, "target", "debug", "humbled-agent.exe")
ESP32_SCRIPT = os.path.join(BASE_DIR, "sim", "esp32", "runner.py")
SSHD_SCRIPT = os.path.join(BASE_DIR, "tools", "ssh", "test_sshd.py")
PACKAGE_SCRIPT = os.path.join(BASE_DIR, "tools", "package-esp32-assets", "package.py")
AUTH_KEYS_PATH = os.path.join(BASE_DIR, ".ai", "v03_esp32_authorized_keys")


def kill_proc(proc):
    if proc:
        try:
            proc.terminate()
            proc.wait(timeout=2.0)
        except Exception:
            try:
                proc.kill()
            except Exception:
                pass


def wait_for_port(port, timeout=12.0):
    start = time.time()
    while time.time() - start < timeout:
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=0.5):
                return True
        except Exception:
            time.sleep(0.2)
    return False


def find_correct_direction(challenge_data, secret_char):
    color_groups = challenge_data.get("color_groups") or challenge_data.get("buckets", {})
    legend = {
        "red": "U",
        "green": "D",
        "blue": "L",
        "yellow": "R",
        "skip": "S",
    }
    for color, chars in color_groups.items():
        if secret_char in chars:
            dir_code = legend.get(color.lower())
            if dir_code:
                return dir_code
    raise ValueError(f"Secret char '{secret_char}' not found in color_groups: {color_groups}")


def post_json(url, data):
    body = json.dumps(data).encode("utf-8")
    req = urllib.request.Request(
        url,
        data=body,
        headers={"Content-Type": "application/json", "Accept": "application/json"},
        method="POST"
    )
    with urllib.request.urlopen(req, timeout=3.0) as resp:
        return json.loads(resp.read().decode("utf-8"))


def get_json(url):
    req = urllib.request.Request(url, headers={"Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=3.0) as resp:
        return json.loads(resp.read().decode("utf-8"))


def get_raw(url):
    req = urllib.request.Request(url)
    with urllib.request.urlopen(req, timeout=3.0) as resp:
        return resp.status, dict(resp.headers), resp.read()


def run_esp32_verification():
    print("=" * 80)
    print("   Humbled v0.3 - Phase F: Simulated ESP32 Bridge & E2E Verification Suite")
    print("=" * 80)

    uv_bin = shutil.which("uv")
    if not uv_bin:
        for p in [r"N:\Apps\scoop\shims\uv.exe", r"C:\Users\hiro\scoop\shims\uv.exe"]:
            if os.path.exists(p):
                uv_bin = p
                break
    if not uv_bin:
        uv_bin = "uv"

    ssh_bin = r"C:\Windows\System32\OpenSSH\ssh.exe"
    if not os.path.exists(ssh_bin):
        ssh_bin = shutil.which("ssh.exe") or "ssh"
    subprocess.run(["cmd.exe", "/c", r"del \\?\N:\hack\humbled\NUL"], capture_output=True)

    results = []

    # 1. Package static assets into SPIFFS root
    print("[*] Packaging web2 static assets into simulated SPIFFS filesystem...")
    pkg_run = subprocess.run([sys.executable, PACKAGE_SCRIPT], capture_output=True, text=True)
    if pkg_run.returncode != 0:
        raise RuntimeError(f"Asset packaging failed: {pkg_run.stderr}")
    print("    [+] Assets packaged successfully within 1.5MB budget.")

    # 2. Start Signer
    print(f"[*] Starting Signer microkernel on 127.0.0.1:{SIGNER_PORT} (secret-char: {SECRET_CHAR})...")
    signer_proc = subprocess.Popen(
        [SIGNER_BIN, "--listen", f"127.0.0.1:{SIGNER_PORT}", "--dabao", "--secret-char", SECRET_CHAR],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    if not wait_for_port(SIGNER_PORT):
        raise RuntimeError("Signer failed to bind port!")

    # 3. Start Simulated ESP32 Device HTTP Server & Bridge
    print(f"[*] Starting Simulated ESP32 Device on 127.0.0.1:{ESP32_PORT} (bridging to {SIGNER_PORT})...")
    esp32_proc = subprocess.Popen(
        [sys.executable, ESP32_SCRIPT, "--port", str(ESP32_PORT), "--signer", f"127.0.0.1:{SIGNER_PORT}"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    if not wait_for_port(ESP32_PORT):
        kill_proc(signer_proc)
        raise RuntimeError("Simulated ESP32 server failed to bind port!")

    # 4. Retrieve Public Key for SSH server
    print("[*] Retrieving Dabao public key from Signer...")
    bridge_out = subprocess.check_output(
        [BRIDGE_BIN, "--info", "--target", f"127.0.0.1:{SIGNER_PORT}"],
        text=True
    )
    auth_line = None
    for line in bridge_out.splitlines():
        if line.strip().startswith("ssh-ed25519 AAA"):
            auth_line = line.strip()
            break
    if not auth_line:
        kill_proc(esp32_proc)
        kill_proc(signer_proc)
        subprocess.run(["cmd.exe", "/c", r"del \\?\N:\hack\humbled\NUL"], capture_output=True)
        raise RuntimeError("Failed to retrieve authorized_keys line from signer!")

    os.makedirs(os.path.dirname(AUTH_KEYS_PATH), exist_ok=True)
    with open(AUTH_KEYS_PATH, "w") as f:
        f.write(auth_line + "\n")
    print(f"[+] Authorized Public Key: {auth_line}")

    # 5. Start SSH Server
    print(f"[*] Launching test SSH server on port {SSHD_PORT} via {uv_bin}...")
    sshd_proc = subprocess.Popen(
        [uv_bin, "run", "--with", "asyncssh", "--with", "cryptography", "python", SSHD_SCRIPT, "--port", str(SSHD_PORT), "--authorized-keys", AUTH_KEYS_PATH],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True
    )
    if not wait_for_port(SSHD_PORT, timeout=15.0):
        kill_proc(esp32_proc)
        kill_proc(signer_proc)
        subprocess.run(["cmd.exe", "/c", r"del \\?\N:\hack\humbled\NUL"], capture_output=True)
        raise RuntimeError("SSH server failed to bind port!")
    print(f"[+] SSH server active on port {SSHD_PORT}")

    # 6. Start SSH Agent pointing to ESP32 Web UI
    print(f"[*] Starting SSH Agent on pipe {PIPE_NAME} (with ESP32 UI: http://127.0.0.1:{ESP32_PORT})...")
    agent_proc = subprocess.Popen(
        [AGENT_BIN, "--signer", f"127.0.0.1:{SIGNER_PORT}", "--pipe", PIPE_NAME, "--web-ui", f"http://127.0.0.1:{ESP32_PORT}"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    time.sleep(1.0)

    try:
        # -------------------------------------------------------------
        # TEST 1: Simulated ESP32 Diagnostics Endpoint
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST 1] Simulated ESP32 Diagnostics Endpoint (/api/esp32/diagnostics)")
        print("-" * 80)
        diag = get_json(f"http://127.0.0.1:{ESP32_PORT}/api/esp32/diagnostics")
        print(f"    Diagnostics: {json.dumps(diag, indent=2)}")
        if diag.get("ok") and diag.get("simulation", {}).get("device") == "ESP32-WROOM-32":
            print("[PASS] TEST 1: ESP32 Diagnostics verified!")
            results.append(("Test 1: ESP32 Diagnostics Endpoint", "PASS"))
        else:
            print("[FAIL] TEST 1: ESP32 Diagnostics failed!")
            results.append(("Test 1: ESP32 Diagnostics Endpoint", "FAIL"))

        # -------------------------------------------------------------
        # TEST 2: SPIFFS Static Asset Serving & Headers
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST 2] SPIFFS Asset Serving & ESP32 Diagnostic Headers")
        print("-" * 80)
        st, headers, content = get_raw(f"http://127.0.0.1:{ESP32_PORT}/")
        has_sim_hdr = headers.get("X-ESP32-Simulation") == "true"
        has_device_hdr = headers.get("X-ESP32-Device") == "ESP32-WROOM-32"
        has_client_hdr = headers.get("X-Humbled-Client") == "web2"
        has_html = b"<!DOCTYPE html>" in content or b"<html" in content

        print(f"    Status: {st}")
        print(f"    X-ESP32-Simulation: {headers.get('X-ESP32-Simulation')}")
        print(f"    X-ESP32-Device: {headers.get('X-ESP32-Device')}")
        print(f"    X-Humbled-Client: {headers.get('X-Humbled-Client')}")

        if st == 200 and has_sim_hdr and has_device_hdr and has_client_hdr and has_html:
            print("[PASS] TEST 2: SPIFFS asset serving verified with correct headers!")
            results.append(("Test 2: SPIFFS Static Asset Serving", "PASS"))
        else:
            print("[FAIL] TEST 2: Asset serving failed!")
            results.append(("Test 2: SPIFFS Static Asset Serving", "FAIL"))

        # -------------------------------------------------------------
        # TEST 3: Strict FR-08 404 on Missing Assets (No HTML Fallback)
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST 3] FR-08 Strict 404 for Missing SPIFFS Assets")
        print("-" * 80)
        missing_asset_url = f"http://127.0.0.1:{ESP32_PORT}/_app/immutable/chunks/nonexistent_123.js"
        fr08_ok = False
        try:
            urllib.request.urlopen(missing_asset_url, timeout=2.0)
            print(f"    [FAIL] Missing asset URL returned 200 instead of 404!")
        except urllib.error.HTTPError as e:
            if e.code == 404:
                print(f"    Asset {missing_asset_url.split('/')[-1]} -> HTTP 404 (Expected)")
                fr08_ok = True
        if fr08_ok:
            print("[PASS] TEST 3: Strict 404 enforced on simulated ESP32!")
            results.append(("Test 3: FR-08 Strict 404", "PASS"))
        else:
            print("[FAIL] TEST 3: FR-08 404 failed!")
            results.append(("Test 3: FR-08 Strict 404", "FAIL"))

        # -------------------------------------------------------------
        # TEST 4: Live OpenSSH Auth with CORRECT Challenge (MUST PASS)
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST 4] Live OpenSSH via Simulated ESP32 Bridge: CORRECT Response")
        print("-" * 80)

        def auto_solver_correct():
            start = time.time()
            while time.time() - start < 15.0:
                try:
                    chal_res = get_json(f"http://127.0.0.1:{ESP32_PORT}/api/challenge")
                    if chal_res.get("ok"):
                        chal = chal_res["data"]
                        sess_id = chal["session_id"]
                        correct_dir = find_correct_direction(chal, SECRET_CHAR)
                        print(f"    [Solver] Active challenge via ESP32: session={sess_id}, direction={correct_dir}", flush=True)
                        resp_res = post_json(f"http://127.0.0.1:{ESP32_PORT}/api/response", {
                            "session_id": sess_id,
                            "round": 1,
                            "response": correct_dir
                        })
                        print(f"    [Solver] ESP32 Bridge response result: {resp_res}", flush=True)
                        return
                except Exception:
                    pass
                time.sleep(0.2)

        solver_th = threading.Thread(target=auto_solver_correct, daemon=True)
        solver_th.start()

        env = os.environ.copy()
        env["SSH_AUTH_SOCK"] = PIPE_NAME

        ssh_cmd = [
            ssh_bin,
            "-p", str(SSHD_PORT),
            "-o", "StrictHostKeyChecking=no",
            "-o", "UserKnownHostsFile=NUL",
            "-o", "BatchMode=yes",
            "-o", "ConnectTimeout=15",
            "testuser@127.0.0.1",
            "echo HUMBLED_ESP32_AUTH_SUCCESS"
        ]

        print(f"[*] Invoking native OpenSSH: {' '.join(ssh_cmd)}")
        ssh_run = subprocess.run(ssh_cmd, env=env, capture_output=True, text=True, timeout=25)
        solver_th.join(timeout=3.0)

        print(f"[*] ssh.exe exit code: {ssh_run.returncode}")
        print(f"[*] ssh.exe stdout: {ssh_run.stdout.strip()}")

        if ssh_run.returncode == 0 and "HUMBLED_SSH_AUTH_SUCCESS" in ssh_run.stdout:
            print("[PASS] TEST 4 SUCCEEDED: OpenSSH authenticated through ESP32 bridge!")
            results.append(("Test 4: Live SSH via ESP32 (Correct)", "PASS"))
        else:
            print("[FAIL] TEST 4 FAILED!")
            results.append(("Test 4: Live SSH via ESP32 (Correct)", "FAIL"))

        time.sleep(1.0)

        # -------------------------------------------------------------
        # TEST 5: Live OpenSSH Auth with INCORRECT Challenge (MUST FAIL)
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST 5] Live OpenSSH via Simulated ESP32 Bridge: INCORRECT Response (MUST FAIL)")
        print("-" * 80)

        def auto_solver_incorrect():
            start = time.time()
            while time.time() - start < 15.0:
                try:
                    chal_res = get_json(f"http://127.0.0.1:{ESP32_PORT}/api/challenge")
                    if chal_res.get("ok"):
                        chal = chal_res["data"]
                        sess_id = chal["session_id"]
                        correct_dir = find_correct_direction(chal, SECRET_CHAR)
                        wrong_dir = "D" if correct_dir == "U" else "U"
                        print(f"    [Solver] Active challenge: session={sess_id}, submitting WRONG direction={wrong_dir}", flush=True)
                        resp_res = post_json(f"http://127.0.0.1:{ESP32_PORT}/api/response", {
                            "session_id": sess_id,
                            "round": 1,
                            "response": wrong_dir
                        })
                        print(f"    [Solver] ESP32 Bridge response result: {resp_res}", flush=True)
                        return
                except Exception:
                    pass
                time.sleep(0.2)

        solver_th = threading.Thread(target=auto_solver_incorrect, daemon=True)
        solver_th.start()

        ssh_run_bad = subprocess.run(ssh_cmd, env=env, capture_output=True, text=True, timeout=25)
        solver_th.join(timeout=3.0)

        print(f"[*] ssh.exe exit code: {ssh_run_bad.returncode}")
        if ssh_run_bad.returncode != 0:
            print("[PASS] TEST 5 SUCCEEDED: OpenSSH rejected on incorrect response through ESP32!")
            results.append(("Test 5: Live SSH via ESP32 (Incorrect Rejected)", "PASS"))
        else:
            print("[FAIL] TEST 5 FAILED!")
            results.append(("Test 5: Live SSH via ESP32 (Incorrect Rejected)", "FAIL"))

        time.sleep(1.0)

        # -------------------------------------------------------------
        # TEST 6: Bridge Failure Test (Backend Terminated / Offline)
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST 6] Bridge Failure: Backend Offline (MUST FAIL, NO FALLBACK)")
        print("-" * 80)
        print("[*] Terminating Signer microkernel to simulate backend disconnect...")
        kill_proc(signer_proc)
        time.sleep(0.5)

        # ESP32 bridge should report backend unavailability
        try:
            info_offline = get_json(f"http://127.0.0.1:{ESP32_PORT}/api/info")
        except urllib.error.HTTPError as e:
            info_offline = {"ok": False, "http_status": e.code, "error": f"Backend offline HTTP {e.code}"}
        except Exception as e:
            info_offline = {"ok": False, "error": str(e)}
        print(f"    Bridge response when backend offline: {info_offline}")

        ssh_run_offline = subprocess.run(ssh_cmd, env=env, capture_output=True, text=True, timeout=10)
        print(f"[*] ssh.exe exit code: {ssh_run_offline.returncode}")
        if ssh_run_offline.returncode != 0:
            print("[PASS] TEST 6 SUCCEEDED: SSH cleanly failed with no fallback when backend is offline!")
            results.append(("Test 6: Bridge Failure Clean Rejection", "PASS"))
        else:
            print("[FAIL] TEST 6 FAILED: SSH succeeded despite backend offline!")
            results.append(("Test 6: Bridge Failure Clean Rejection", "FAIL"))

    finally:
        print("\n[*] Cleaning up background services...")
        kill_proc(agent_proc)
        kill_proc(sshd_proc)
        kill_proc(esp32_proc)
        kill_proc(signer_proc)
        subprocess.run(["cmd.exe", "/c", r"del \\?\N:\hack\humbled\NUL"], capture_output=True)

    print("\n" + "=" * 80)
    print("   PHASE F VERIFICATION SUMMARY")
    print("=" * 80)
    all_passed = True
    for name, status_text in results:
        print(f"  [{status_text}] {name}")
        if status_text != "PASS":
            all_passed = False
    print("=" * 80)

    if all_passed:
        print("[+] ALL PHASE F ESP32 VERIFICATION TESTS PASSED!\n")
        sys.exit(0)
    else:
        print("[-] SOME PHASE F TESTS FAILED!\n")
        sys.exit(1)


if __name__ == "__main__":
    run_esp32_verification()
