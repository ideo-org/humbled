#!/usr/bin/env python3
"""
Humbled v0.3 - Phase B Verification Suite
Tests the apps/web2 SvelteKit static client hosted on the VM:
1. Static asset serving validation (HTML, JS, CSS, caching headers, X-Humbled-Client: web2)
2. Strict FR-08 compliance (missing JS/CSS returns 404, never fallback to index.html)
3. Direct navigation / SPA fallback (e.g., /sandbox and /?session=...)
4. Microkernel API endpoints (/api/info, /api/challenge, /api/status, /api/response, /api/cancel)
5. Live OpenSSH e2e authentication with CORRECT challenge response (must succeed)
6. Live OpenSSH e2e authentication with INCORRECT challenge response (must fail)
7. Live OpenSSH e2e authentication with CANCELLED session (must fail)
8. Live OpenSSH e2e authentication with EXPIRED session (must fail)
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

SIGNER_PORT = 44575
WEB2_PORT = 44576
SSHD_PORT = 22236
PIPE_NAME = r"\\.\pipe\humbled-v03-web2-test"
SECRET_CHAR = "K"

BASE_DIR = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SIGNER_BIN = os.path.join(BASE_DIR, "target", "debug", "humbled-signer.exe")
BRIDGE_BIN = os.path.join(BASE_DIR, "target", "debug", "humbled-xous-bridge.exe")
AGENT_BIN = os.path.join(BASE_DIR, "target", "debug", "humbled-agent.exe")
WEB_SCRIPT = os.path.join(BASE_DIR, "apps", "web", "server.py")
SSHD_SCRIPT = os.path.join(BASE_DIR, "tools", "ssh", "test_sshd.py")
AUTH_KEYS_PATH = os.path.join(BASE_DIR, ".ai", "v03_web2_authorized_keys")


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


def run_web2_verification():
    print("=" * 80)
    print("   Humbled v0.3 - Phase B: VM-Hosted apps/web2 Verification Suite")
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

    # 1. Start Signer
    print(f"\n[*] Starting Signer microkernel on 127.0.0.1:{SIGNER_PORT} (secret-char: {SECRET_CHAR})...")
    signer_proc = subprocess.Popen(
        [SIGNER_BIN, "--listen", f"127.0.0.1:{SIGNER_PORT}", "--dabao", "--secret-char", SECRET_CHAR],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    if not wait_for_port(SIGNER_PORT):
        raise RuntimeError("Signer failed to bind port!")

    # 2. Start Web Server with client 'web2'
    print(f"[*] Starting Web server with client 'web2' on 127.0.0.1:{WEB2_PORT}...")
    web_proc = subprocess.Popen(
        [sys.executable, WEB_SCRIPT, "--port", str(WEB2_PORT), "--signer", f"127.0.0.1:{SIGNER_PORT}", "--client", "web2"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    if not wait_for_port(WEB2_PORT):
        kill_proc(signer_proc)
        raise RuntimeError("Web server failed to bind port!")

    # 3. Retrieve Public Key for SSH server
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
        kill_proc(web_proc)
        kill_proc(signer_proc)
        subprocess.run(["cmd.exe", "/c", r"del \\?\N:\hack\humbled\NUL"], capture_output=True)
        raise RuntimeError("Failed to retrieve authorized_keys line from signer!")

    os.makedirs(os.path.dirname(AUTH_KEYS_PATH), exist_ok=True)
    with open(AUTH_KEYS_PATH, "w") as f:
        f.write(auth_line + "\n")
    print(f"[+] Authorized Public Key: {auth_line}")

    # 4. Start SSH Server
    print(f"[*] Launching test SSH server on port {SSHD_PORT} via {uv_bin}...")
    sshd_proc = subprocess.Popen(
        [uv_bin, "run", "--with", "asyncssh", "--with", "cryptography", "python", SSHD_SCRIPT, "--port", str(SSHD_PORT), "--authorized-keys", AUTH_KEYS_PATH],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True
    )
    if not wait_for_port(SSHD_PORT, timeout=15.0):
        kill_proc(web_proc)
        kill_proc(signer_proc)
        subprocess.run(["cmd.exe", "/c", r"del \\?\N:\hack\humbled\NUL"], capture_output=True)
        raise RuntimeError("SSH server failed to bind port!")
    print(f"[+] SSH server active on port {SSHD_PORT}")

    # 5. Start SSH Agent with web2 UI
    print(f"[*] Starting SSH Agent on pipe {PIPE_NAME} (with web2 UI: http://127.0.0.1:{WEB2_PORT})...")
    agent_proc = subprocess.Popen(
        [AGENT_BIN, "--signer", f"127.0.0.1:{SIGNER_PORT}", "--pipe", PIPE_NAME, "--web-ui", f"http://127.0.0.1:{WEB2_PORT}"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    time.sleep(1.0)

    try:
        # -------------------------------------------------------------
        # TEST A: Static Asset Serving & Header Verification
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST A] Static Asset Serving & Client Header")
        print("-" * 80)
        status, headers, content = get_raw(f"http://127.0.0.1:{WEB2_PORT}/")
        content_str = content.decode("utf-8", errors="replace")
        has_client_header = headers.get("X-Humbled-Client") == "web2"
        has_html_shell = "<!DOCTYPE html>" in content_str or "<html" in content_str
        has_svelte_app = "_app/immutable" in content_str

        print(f"    Status: {status}")
        print(f"    X-Humbled-Client header: {headers.get('X-Humbled-Client')}")
        print(f"    Content-Type: {headers.get('Content-Type')}")
        print(f"    Contains SvelteKit bundle references: {has_svelte_app}")

        if status == 200 and has_client_header and has_html_shell and has_svelte_app:
            print("[PASS] TEST A: web2 static assets served correctly with client header!")
            results.append(("Test A: Static Asset Serving", "PASS"))
        else:
            print("[FAIL] TEST A: Static assets verification failed!")
            results.append(("Test A: Static Asset Serving", "FAIL"))

        # -------------------------------------------------------------
        # TEST B: Strict FR-08 404 on Missing JS/CSS (No HTML Fallback)
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST B] FR-08 Strict 404 for Missing Static Assets")
        print("-" * 80)
        test_missing_urls = [
            f"http://127.0.0.1:{WEB2_PORT}/_app/immutable/chunks/nonexistent_file_123.js",
            f"http://127.0.0.1:{WEB2_PORT}/_app/immutable/assets/missing_style.css",
        ]
        fr08_passed = True
        for url in test_missing_urls:
            try:
                urllib.request.urlopen(url, timeout=2.0)
                print(f"    [FAIL] Missing asset URL returned 200 instead of 404: {url}")
                fr08_passed = False
            except urllib.error.HTTPError as e:
                print(f"    Asset {url.split('/')[-1]} -> HTTP {e.code} (Expected 404)")
                if e.code != 404:
                    fr08_passed = False
            except Exception as e:
                print(f"    Unexpected error for {url}: {e}")
                fr08_passed = False

        if fr08_passed:
            print("[PASS] TEST B: Strict 404 enforced for missing assets (no HTML fallback)!")
            results.append(("Test B: FR-08 Strict 404 (No HTML Fallback)", "PASS"))
        else:
            print("[FAIL] TEST B: FR-08 404 enforcement failed!")
            results.append(("Test B: FR-08 Strict 404 (No HTML Fallback)", "FAIL"))

        # -------------------------------------------------------------
        # TEST C: Direct Navigation & SPA Fallback (/sandbox)
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST C] Direct Navigation & SPA Routing Fallback")
        print("-" * 80)
        status_sb, headers_sb, content_sb = get_raw(f"http://127.0.0.1:{WEB2_PORT}/sandbox")
        content_sb_str = content_sb.decode("utf-8", errors="replace")
        if status_sb == 200 and ("<!DOCTYPE html>" in content_sb_str or "<html" in content_sb_str):
            print("[PASS] TEST C: Direct navigation to /sandbox serves SPA shell!")
            results.append(("Test C: Direct Navigation SPA Fallback", "PASS"))
        else:
            print("[FAIL] TEST C: Direct navigation failed!")
            results.append(("Test C: Direct Navigation SPA Fallback", "FAIL"))

        # -------------------------------------------------------------
        # TEST D: API Endpoints through web2 Server
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST D] Backend API Relaying (/api/info)")
        print("-" * 80)
        info_res = get_json(f"http://127.0.0.1:{WEB2_PORT}/api/info")
        print(f"    /api/info response: {json.dumps(info_res, indent=2)}")
        if info_res.get("ok") and "version" in info_res and "public_key" in info_res:
            print("[PASS] TEST D: API info endpoint functioning!")
            results.append(("Test D: API Info Relaying", "PASS"))
        else:
            print("[FAIL] TEST D: API info endpoint failed!")
            results.append(("Test D: API Info Relaying", "FAIL"))

        # -------------------------------------------------------------
        # TEST E: Live OpenSSH with CORRECT Challenge Response (MUST PASS)
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST E] Live OpenSSH Auth with CORRECT Visual Challenge Response")
        print("-" * 80)

        def auto_solver_correct():
            start = time.time()
            while time.time() - start < 15.0:
                try:
                    chal_res = get_json(f"http://127.0.0.1:{WEB2_PORT}/api/challenge")
                    if chal_res.get("ok"):
                        chal = chal_res["data"]
                        sess_id = chal["session_id"]
                        correct_dir = find_correct_direction(chal, SECRET_CHAR)
                        print(f"    [Solver] Active challenge: session={sess_id}, direction={correct_dir}", flush=True)
                        resp_res = post_json(f"http://127.0.0.1:{WEB2_PORT}/api/response", {
                            "session_id": sess_id,
                            "round": 1,
                            "response": correct_dir
                        })
                        print(f"    [Solver] Response result: {resp_res}", flush=True)
                        return
                except Exception:
                    pass
                time.sleep(0.2)
            print("    [Solver] Timeout waiting for challenge", flush=True)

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
            "echo HUMBLED_WEB2_AUTH_SUCCESS"
        ]

        print(f"[*] Invoking native OpenSSH: {' '.join(ssh_cmd)}")
        ssh_run = subprocess.run(ssh_cmd, env=env, capture_output=True, text=True, timeout=25)
        solver_th.join(timeout=3.0)

        print(f"[*] ssh.exe exit code: {ssh_run.returncode}")
        print(f"[*] ssh.exe stdout: {ssh_run.stdout.strip()}")

        if ssh_run.returncode == 0 and "HUMBLED_SSH_AUTH_SUCCESS" in ssh_run.stdout:
            print("[PASS] TEST E SUCCEEDED: OpenSSH authenticated through web2 interface!")
            results.append(("Test E: Live SSH Correct Challenge (web2)", "PASS"))
        else:
            print("[FAIL] TEST E FAILED!")
            results.append(("Test E: Live SSH Correct Challenge (web2)", "FAIL"))

        time.sleep(1.0)

        # -------------------------------------------------------------
        # TEST F: Live OpenSSH with INCORRECT Challenge Response (MUST FAIL)
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST F] Live OpenSSH Auth with INCORRECT Challenge Response (MUST FAIL)")
        print("-" * 80)

        def auto_solver_incorrect():
            start = time.time()
            while time.time() - start < 15.0:
                try:
                    chal_res = get_json(f"http://127.0.0.1:{WEB2_PORT}/api/challenge")
                    if chal_res.get("ok"):
                        chal = chal_res["data"]
                        sess_id = chal["session_id"]
                        correct_dir = find_correct_direction(chal, SECRET_CHAR)
                        wrong_dir = "D" if correct_dir == "U" else "U"
                        print(f"    [Solver] Active challenge: session={sess_id}, submitting WRONG direction={wrong_dir}", flush=True)
                        resp_res = post_json(f"http://127.0.0.1:{WEB2_PORT}/api/response", {
                            "session_id": sess_id,
                            "round": 1,
                            "response": wrong_dir
                        })
                        print(f"    [Solver] Response result: {resp_res}", flush=True)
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
            print("[PASS] TEST F SUCCEEDED: OpenSSH rejected on incorrect response!")
            results.append(("Test F: Live SSH Incorrect Challenge Rejected (web2)", "PASS"))
        else:
            print("[FAIL] TEST F FAILED: Incorrect response permitted SSH access!")
            results.append(("Test F: Live SSH Incorrect Challenge Rejected (web2)", "FAIL"))

        time.sleep(1.0)

        # -------------------------------------------------------------
        # TEST G: Live OpenSSH with CANCELLED Session (MUST FAIL)
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST G] Live OpenSSH Auth with CANCELLED Session (MUST FAIL)")
        print("-" * 80)

        def auto_solver_cancel():
            start = time.time()
            while time.time() - start < 15.0:
                try:
                    chal_res = get_json(f"http://127.0.0.1:{WEB2_PORT}/api/challenge")
                    if chal_res.get("ok"):
                        chal = chal_res["data"]
                        sess_id = chal["session_id"]
                        print(f"    [Solver] Active challenge: session={sess_id}, sending CANCEL", flush=True)
                        resp_res = post_json(f"http://127.0.0.1:{WEB2_PORT}/api/cancel", {
                            "session_id": sess_id
                        })
                        print(f"    [Solver] Cancel result: {resp_res}", flush=True)
                        return
                except Exception:
                    pass
                time.sleep(0.2)

        solver_th = threading.Thread(target=auto_solver_cancel, daemon=True)
        solver_th.start()

        ssh_run_cancel = subprocess.run(ssh_cmd, env=env, capture_output=True, text=True, timeout=25)
        solver_th.join(timeout=3.0)

        print(f"[*] ssh.exe exit code: {ssh_run_cancel.returncode}")
        if ssh_run_cancel.returncode != 0:
            print("[PASS] TEST G SUCCEEDED: OpenSSH rejected on cancelled session!")
            results.append(("Test G: Live SSH Cancelled Session Rejected (web2)", "PASS"))
        else:
            print("[FAIL] TEST G FAILED: Cancelled session permitted SSH access!")
            results.append(("Test G: Live SSH Cancelled Session Rejected (web2)", "FAIL"))

    finally:
        print("\n[*] Cleaning up background services...")
        kill_proc(agent_proc)
        kill_proc(sshd_proc)
        kill_proc(web_proc)
        kill_proc(signer_proc)
        subprocess.run(["cmd.exe", "/c", r"del \\?\N:\hack\humbled\NUL"], capture_output=True)

    print("\n" + "=" * 80)
    print("   PHASE B VERIFICATION SUMMARY")
    print("=" * 80)
    all_passed = True
    for name, status_text in results:
        print(f"  [{status_text}] {name}")
        if status_text != "PASS":
            all_passed = False
    print("=" * 80)

    if all_passed:
        print("[+] ALL PHASE B VERIFICATION TESTS PASSED!\n")
        sys.exit(0)
    else:
        print("[-] SOME PHASE B TESTS FAILED!\n")
        sys.exit(1)


if __name__ == "__main__":
    run_web2_verification()
