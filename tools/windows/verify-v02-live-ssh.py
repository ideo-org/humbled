#!/usr/bin/env python3
"""
Humbled v0.2 Live End-to-End Visual Challenge Verification Suite
Executes real OpenSSH client (ssh.exe) authentication through the Humbled v0.2 stack:
1. Live Loopback Success: OpenSSH triggers challenge -> Solver submits correct answer -> SSH login succeeds
2. Live Loopback Failure: OpenSSH triggers challenge -> Solver submits wrong answer -> SSH login rejected
3. Live Loopback Cancel: OpenSSH triggers challenge -> Solver cancels session -> SSH login rejected
4. Live Remote Cloud Server (point-llm): OpenSSH authenticates to 34.11.170.5 via visual challenge gating!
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

SIGNER_PORT = 44570
WEB_PORT = 44571
SSHD_PORT = 22235
PIPE_NAME = r"\\.\pipe\humbled-v02-live-test"
SECRET_CHAR = "K"
REMOTE_HOST = "34.11.170.5"
REMOTE_USER = "humbled-test"

BASE_DIR = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SIGNER_BIN = os.path.join(BASE_DIR, "target", "debug", "humbled-signer.exe")
BRIDGE_BIN = os.path.join(BASE_DIR, "target", "debug", "humbled-xous-bridge.exe")
AGENT_BIN = os.path.join(BASE_DIR, "target", "debug", "humbled-agent.exe")
WEB_SCRIPT = os.path.join(BASE_DIR, "apps", "web", "server.py")
SSHD_SCRIPT = os.path.join(BASE_DIR, "tools", "ssh", "test_sshd.py")
AUTH_KEYS_PATH = os.path.join(BASE_DIR, ".ai", "v02_live_authorized_keys")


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
    """Finds which color bucket contains secret_char, and returns the direction for that color."""
    color_groups = challenge_data.get("color_groups", {})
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
        headers={"Content-Type": "application/json"},
        method="POST"
    )
    with urllib.request.urlopen(req, timeout=3.0) as resp:
        return json.loads(resp.read().decode("utf-8"))


def get_json(url):
    req = urllib.request.Request(url, headers={"Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=3.0) as resp:
        return json.loads(resp.read().decode("utf-8"))


def run_live_verification():
    print("=" * 80)
    print("   Humbled v0.2 - Live End-to-End Visual Challenge Verification Suite")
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

    # 1. Start Signer
    print(f"\n[*] Starting Signer microkernel on 127.0.0.1:{SIGNER_PORT} (secret-char: {SECRET_CHAR})...")
    signer_proc = subprocess.Popen(
        [SIGNER_BIN, "--listen", f"127.0.0.1:{SIGNER_PORT}", "--dabao", "--secret-char", SECRET_CHAR],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    if not wait_for_port(SIGNER_PORT):
        raise RuntimeError("Signer failed to bind port!")

    # 2. Start Web UI Server
    print(f"[*] Starting Web UI server on 127.0.0.1:{WEB_PORT}...")
    web_proc = subprocess.Popen(
        [sys.executable, WEB_SCRIPT, "--port", str(WEB_PORT), "--signer", f"127.0.0.1:{SIGNER_PORT}"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    if not wait_for_port(WEB_PORT):
        raise RuntimeError("Web UI server failed to bind port!")

    # 3. Retrieve Public Key via Bridge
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
        out, err = sshd_proc.communicate(timeout=2.0) if sshd_proc.poll() is not None else ("", "")
        raise RuntimeError(f"Test SSH server failed to bind port {SSHD_PORT}! Out: {out}, Err: {err}")
    print(f"[+] SSH server active on port {SSHD_PORT}")

    # 5. Start SSH Agent
    print(f"[*] Starting SSH Agent on pipe {PIPE_NAME} (with visual challenge gating)...")
    agent_proc = subprocess.Popen(
        [AGENT_BIN, "--signer", f"127.0.0.1:{SIGNER_PORT}", "--pipe", PIPE_NAME, "--web-ui", f"http://127.0.0.1:{WEB_PORT}"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    time.sleep(1.0)

    results = []

    try:
        # -----------------------------------------------------------------
        # TEST 1: OpenSSH Client Login with CORRECT Challenge Answer (MUST PASS)
        # -----------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST 1] Testing Live OpenSSH Login with CORRECT Visual Challenge Response")
        print("-" * 80)

        def auto_solver_correct():
            start = time.time()
            while time.time() - start < 15.0:
                try:
                    chal_res = get_json(f"http://127.0.0.1:{WEB_PORT}/api/challenge")
                    if chal_res.get("ok"):
                        chal = chal_res["data"]
                        sess_id = chal["session_id"]
                        correct_dir = find_correct_direction(chal, SECRET_CHAR)
                        print(f"    [Solver] Active challenge found: session={sess_id}", flush=True)
                        print(f"    [Solver] Identified secret '{SECRET_CHAR}' direction: '{correct_dir}'", flush=True)
                        resp_res = post_json(f"http://127.0.0.1:{WEB_PORT}/api/response", {
                            "session_id": sess_id,
                            "round": 1,
                            "response": correct_dir
                        })
                        print(f"    [Solver] Response submission result: {resp_res}", flush=True)
                        return
                except Exception as e:
                    pass
                time.sleep(0.2)
            print("    [Solver] Timed out waiting for active challenge", flush=True)

        solver_thread = threading.Thread(target=auto_solver_correct, daemon=True)
        solver_thread.start()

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
            "echo HUMBLED_V02_LIVE_AUTH_SUCCESS"
        ]

        print(f"[*] Invoking native OpenSSH: {' '.join(ssh_cmd)}")
        ssh_run = subprocess.run(ssh_cmd, env=env, capture_output=True, text=True, timeout=25)
        solver_thread.join(timeout=3.0)

        print(f"[*] ssh.exe exit code: {ssh_run.returncode}")
        print(f"[*] ssh.exe stdout: {ssh_run.stdout.strip()}")
        if ssh_run.stderr.strip():
            print(f"[*] ssh.exe stderr: {ssh_run.stderr.strip()}")

        if ssh_run.returncode == 0 and "HUMBLED_SSH_AUTH_SUCCESS" in ssh_run.stdout:
            print("[PASS] TEST 1 SUCCEEDED: OpenSSH authenticated successfully via visual challenge gating!")
            results.append(("Test 1: Loopback SSH Correct Challenge", "PASS"))
        else:
            print("[FAIL] TEST 1 FAILED!")
            results.append(("Test 1: Loopback SSH Correct Challenge", "FAIL"))

        time.sleep(1.0)

        # -----------------------------------------------------------------
        # TEST 2: OpenSSH Client Login with INCORRECT Challenge Answer (MUST FAIL)
        # -----------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST 2] Testing Live OpenSSH Login with INCORRECT Visual Challenge Response")
        print("-" * 80)

        def auto_solver_wrong():
            start = time.time()
            while time.time() - start < 15.0:
                try:
                    chal_res = get_json(f"http://127.0.0.1:{WEB_PORT}/api/challenge")
                    if chal_res.get("ok"):
                        chal = chal_res["data"]
                        sess_id = chal["session_id"]
                        correct_dir = find_correct_direction(chal, SECRET_CHAR)
                        wrong_dir = "U" if correct_dir != "U" else "D"
                        print(f"    [Solver] Active challenge found: session={sess_id}", flush=True)
                        print(f"    [Solver] Submitting WRONG direction: '{wrong_dir}' (correct was '{correct_dir}')", flush=True)
                        resp_res = post_json(f"http://127.0.0.1:{WEB_PORT}/api/response", {
                            "session_id": sess_id,
                            "round": 1,
                            "response": wrong_dir
                        })
                        print(f"    [Solver] Response submission result: {resp_res}", flush=True)
                        return
                except Exception:
                    pass
                time.sleep(0.2)

        solver_thread2 = threading.Thread(target=auto_solver_wrong, daemon=True)
        solver_thread2.start()

        print(f"[*] Invoking native OpenSSH (expecting rejection)...", flush=True)
        ssh_run2 = subprocess.run(ssh_cmd, env=env, capture_output=True, text=True, timeout=25)
        solver_thread2.join(timeout=3.0)

        print(f"[*] ssh.exe exit code: {ssh_run2.returncode}", flush=True)
        print(f"[*] ssh.exe stdout: {ssh_run2.stdout.strip()}", flush=True)
        print(f"[*] ssh.exe stderr: {ssh_run2.stderr.strip()}", flush=True)

        if ssh_run2.returncode != 0:
            print("[PASS] TEST 2 SUCCEEDED: OpenSSH was rejected as expected on wrong challenge answer!", flush=True)
            results.append(("Test 2: Loopback SSH Wrong Challenge Rejection", "PASS"))
        else:
            print("[FAIL] TEST 2 FAILED: OpenSSH unexpectedly succeeded with wrong answer!", flush=True)
            results.append(("Test 2: Loopback SSH Wrong Challenge Rejection", "FAIL"))

        time.sleep(1.0)

        # -----------------------------------------------------------------
        # TEST 3: OpenSSH Client Login with User Cancellation (MUST FAIL)
        # -----------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST 3] Testing Live OpenSSH Login with User Cancellation")
        print("-" * 80)

        def auto_solver_cancel():
            start = time.time()
            while time.time() - start < 15.0:
                try:
                    chal_res = get_json(f"http://127.0.0.1:{WEB_PORT}/api/challenge")
                    if chal_res.get("ok"):
                        chal = chal_res["data"]
                        sess_id = chal["session_id"]
                        print(f"    [Solver] Active challenge found: session={sess_id}, issuing Cancel...", flush=True)
                        cancel_res = post_json(f"http://127.0.0.1:{WEB_PORT}/api/cancel", {
                            "session_id": sess_id
                        })
                        print(f"    [Solver] Cancel result: {cancel_res}", flush=True)
                        return
                except Exception:
                    pass
                time.sleep(0.2)

        solver_thread3 = threading.Thread(target=auto_solver_cancel, daemon=True)
        solver_thread3.start()

        print(f"[*] Invoking native OpenSSH (expecting rejection upon cancellation)...", flush=True)
        ssh_run3 = subprocess.run(ssh_cmd, env=env, capture_output=True, text=True, timeout=25)
        solver_thread3.join(timeout=3.0)

        print(f"[*] ssh.exe exit code: {ssh_run3.returncode}")
        print(f"[*] ssh.exe stdout: {ssh_run3.stdout.strip()}")
        print(f"[*] ssh.exe stderr: {ssh_run3.stderr.strip()}")

        if ssh_run3.returncode != 0:
            print("[PASS] TEST 3 SUCCEEDED: OpenSSH was rejected as expected on user cancellation!")
            results.append(("Test 3: Loopback SSH Cancellation Rejection", "PASS"))
        else:
            print("[FAIL] TEST 3 FAILED: OpenSSH unexpectedly succeeded after cancellation!")
            results.append(("Test 3: Loopback SSH Cancellation Rejection", "FAIL"))

        time.sleep(1.0)

        # -----------------------------------------------------------------
        # TEST 4: Live Remote Cloud Server (point-llm @ 34.11.170.5)
        # -----------------------------------------------------------------
        print("\n" + "-" * 80)
        print(f"[TEST 4] Live Remote SSH Authentication to {REMOTE_USER}@{REMOTE_HOST} via Visual Challenge")
        print("-" * 80)

        solver_thread4 = threading.Thread(target=auto_solver_correct, daemon=True)
        solver_thread4.start()

        remote_ssh_cmd = [
            ssh_bin,
            "-o", "StrictHostKeyChecking=no",
            "-o", "UserKnownHostsFile=NUL",
            "-o", "BatchMode=yes",
            "-o", "ConnectTimeout=20",
            f"{REMOTE_USER}@{REMOTE_HOST}",
            "echo REMOTE_V02_DABAO_CHIP_AUTH_VERIFIED; whoami; id"
        ]

        print(f"[*] Invoking native OpenSSH to remote cloud server: {' '.join(remote_ssh_cmd)}")
        remote_run = subprocess.run(remote_ssh_cmd, env=env, capture_output=True, text=True, timeout=30)
        solver_thread4.join(timeout=3.0)

        print(f"[*] ssh.exe exit code: {remote_run.returncode}")
        print(f"[*] ssh.exe stdout: {remote_run.stdout.strip()}")
        if remote_run.stderr.strip():
            print(f"[*] ssh.exe stderr: {remote_run.stderr.strip()}")

        if remote_run.returncode == 0 and "REMOTE_V02_DABAO_CHIP_AUTH_VERIFIED" in remote_run.stdout:
            print(f"[PASS] TEST 4 SUCCEEDED: Real remote authentication to {REMOTE_HOST} succeeded via visual challenge gating!")
            results.append(("Test 4: Remote point-llm SSH via Visual Challenge", "PASS"))
        else:
            print(f"[FAIL] TEST 4 FAILED on remote host {REMOTE_HOST}!")
            results.append(("Test 4: Remote point-llm SSH via Visual Challenge", "FAIL"))

    finally:
        print("\n[*] Tearing down test processes...")
        kill_proc(agent_proc)
        kill_proc(sshd_proc)
        kill_proc(web_proc)
        kill_proc(signer_proc)
        subprocess.run(["cmd.exe", "/c", r"del \\?\N:\hack\humbled\NUL"], capture_output=True)

    print("\n" + "=" * 80)
    print("                     LIVE VERIFICATION SUMMARY")
    print("=" * 80)
    all_passed = True
    for test_name, status in results:
        color_tag = "[PASS]" if status == "PASS" else "[FAIL]"
        print(f"{color_tag} {test_name}: {status}")
        if status != "PASS":
            all_passed = False

    print("=" * 80)
    if all_passed and len(results) == 4:
        print("[SUCCESS] ALL 4 LIVE V0.2 SSH END-TO-END VERIFICATION TESTS PASSED!")
        return 0
    else:
        print("[FAILURE] Some live verification tests failed.")
        return 1


if __name__ == "__main__":
    sys.exit(run_live_verification())
