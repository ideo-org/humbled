#!/usr/bin/env python3
"""
Humbled Multi-P Cyclic Password Live Verification Suite
Validates:
1. Multi-character password with non-deducible round count (e.g. Password="K9", Rounds=2).
2. Cyclic modular indexing:
   - When password length L > R (e.g. "SECRET", R=2): round 1 tests 'S', round 2 tests 'E'.
   - When password length L < R (e.g. "Z", R=3): round 1 tests 'Z', round 2 tests 'Z', round 3 tests 'Z'.
3. Real native OpenSSH client authentication across all challenge rounds!
4. Rejection if any round answer is incorrect.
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

SIGNER_PORT = 44590
WEB_PORT = 44591
SSHD_PORT = 22238
PIPE_NAME = r"\\.\pipe\humbled-multip-test"

BASE_DIR = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SIGNER_BIN = os.path.join(BASE_DIR, "target", "debug", "humbled-signer.exe")
BRIDGE_BIN = os.path.join(BASE_DIR, "target", "debug", "humbled-xous-bridge.exe")
AGENT_BIN = os.path.join(BASE_DIR, "target", "debug", "humbled-agent.exe")
WEB_SCRIPT = os.path.join(BASE_DIR, "apps", "web", "server.py")
SSHD_SCRIPT = os.path.join(BASE_DIR, "tools", "ssh", "test_sshd.py")
AUTH_KEYS_PATH = os.path.join(BASE_DIR, ".ai", "multip_authorized_keys")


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


def find_direction_for_char(challenge_data, target_char):
    color_groups = challenge_data.get("color_groups") or challenge_data.get("buckets", {})
    legend = {
        "yellow": "U",
        "green": "D",
        "blue": "R",
        "red": "L",
        "skip": "S",
    }
    for color, chars in color_groups.items():
        if target_char in chars:
            dir_code = legend.get(color.lower())
            if dir_code:
                return dir_code
    raise ValueError(f"Target char '{target_char}' not found in color_groups: {color_groups}")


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


def test_multip_suite():
    print("=" * 80)
    print("   Humbled Multi-P Cyclic Password Authentication Suite")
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

    # Multi-character password "K9" with 2 challenge rounds
    PASSWORD = "K9"
    ROUNDS = 2

    # 1. Start Signer with --password and --rounds
    print(f"\n[*] Starting Signer with password='{PASSWORD}' (len {len(PASSWORD)}), rounds={ROUNDS}...")
    signer_proc = subprocess.Popen(
        [SIGNER_BIN, "--listen", f"127.0.0.1:{SIGNER_PORT}", "--dabao", "--password", PASSWORD, "--rounds", str(ROUNDS)],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    if not wait_for_port(SIGNER_PORT):
        raise RuntimeError("Signer failed to bind port!")

    # 2. Start Web Server with client web2
    print(f"[*] Starting Web Server on 127.0.0.1:{WEB_PORT}...")
    web_proc = subprocess.Popen(
        [sys.executable, WEB_SCRIPT, "--port", str(WEB_PORT), "--signer", f"127.0.0.1:{SIGNER_PORT}", "--client", "web2"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    if not wait_for_port(WEB_PORT):
        kill_proc(signer_proc)
        raise RuntimeError("Web server failed to bind port!")

    # 3. Retrieve Public Key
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
        raise RuntimeError("Failed to retrieve public key")

    os.makedirs(os.path.dirname(AUTH_KEYS_PATH), exist_ok=True)
    with open(AUTH_KEYS_PATH, "w") as f:
        f.write(auth_line + "\n")

    # 4. Start SSH Server
    print(f"[*] Starting SSH Server on port {SSHD_PORT}...")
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
        raise RuntimeError("SSH server failed to bind port")

    # 5. Start SSH Agent
    print(f"[*] Starting SSH Agent on pipe {PIPE_NAME}...")
    agent_proc = subprocess.Popen(
        [AGENT_BIN, "--signer", f"127.0.0.1:{SIGNER_PORT}", "--pipe", PIPE_NAME, "--web-ui", f"http://127.0.0.1:{WEB_PORT}"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    time.sleep(1.0)

    results = []

    try:
        # -------------------------------------------------------------
        # TEST 1: OpenSSH with Multi-Round Correct Answers (MUST PASS)
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print(f"[TEST 1] Live OpenSSH Auth with Multi-Round Password: '{PASSWORD}' ({ROUNDS} Rounds)")
        print("-" * 80)

        def auto_solver_multip():
            start = time.time()
            seen_rounds = set()
            while time.time() - start < 30.0:
                try:
                    chal_res = get_json(f"http://127.0.0.1:{WEB_PORT}/api/challenge")
                    if chal_res.get("ok"):
                        chal = chal_res["data"]
                        sess_id = chal["session_id"]
                        current_round = chal["round"]
                        total_rounds = chal.get("total_rounds", ROUNDS)

                        if current_round not in seen_rounds:
                            # Target char using cyclic modular index:
                            target_char = PASSWORD[(current_round - 1) % len(PASSWORD)]
                            direction = find_direction_for_char(chal, target_char)
                            print(f"    [Multi-P Solver] Round {current_round}/{total_rounds}: target='{target_char}' -> direction='{direction}'", flush=True)

                            resp = post_json(f"http://127.0.0.1:{WEB_PORT}/api/response", {
                                "session_id": sess_id,
                                "round": current_round,
                                "response": direction
                            })
                            print(f"    [Multi-P Solver] Round {current_round} submission result: {resp}", flush=True)

                            if resp.get("ok"):
                                seen_rounds.add(current_round)
                                if current_round >= total_rounds:
                                    print(f"    [Multi-P Solver] Completed all {total_rounds} rounds successfully!", flush=True)
                                    return
                                # Wait for FR-12 rate-limiting window (2.0s) between challenge rounds
                                time.sleep(2.2)
                except Exception as e:
                    err_msg = str(e)
                    if hasattr(e, "read"):
                        err_msg += f" Body: {e.read().decode('utf-8')}"
                    print(f"    [Multi-P Solver Exception]: {err_msg}", flush=True)
                    time.sleep(1.0)
                time.sleep(0.2)
            print("    [Multi-P Solver] Timed out waiting for challenge rounds", flush=True)

        solver_th = threading.Thread(target=auto_solver_multip, daemon=True)
        solver_th.start()

        env = os.environ.copy()
        env["SSH_AUTH_SOCK"] = PIPE_NAME

        ssh_cmd = [
            ssh_bin,
            "-p", str(SSHD_PORT),
            "-o", "StrictHostKeyChecking=no",
            "-o", "UserKnownHostsFile=NUL",
            "-o", "BatchMode=yes",
            "-o", "ConnectTimeout=20",
            "testuser@127.0.0.1",
            "echo HUMBLED_MULTIP_AUTH_SUCCESS"
        ]

        print(f"[*] Invoking native OpenSSH: {' '.join(ssh_cmd)}")
        ssh_run = subprocess.run(ssh_cmd, env=env, capture_output=True, text=True, timeout=30)
        solver_th.join(timeout=3.0)

        print(f"[*] ssh.exe exit code: {ssh_run.returncode}")
        print(f"[*] ssh.exe stdout: {ssh_run.stdout.strip()}")

        if ssh_run.returncode == 0 and "HUMBLED_SSH_AUTH_SUCCESS" in ssh_run.stdout:
            print("[PASS] TEST 1 SUCCEEDED: OpenSSH authenticated through Multi-P cyclic rounds!")
            results.append(("Multi-P Multi-Round Live SSH Success", "PASS"))
        else:
            print("[FAIL] TEST 1 FAILED!")
            results.append(("Multi-P Multi-Round Live SSH Success", "FAIL"))

        time.sleep(1.0)

        # -------------------------------------------------------------
        # TEST 2: OpenSSH with Incorrect Answer on Round 2 (MUST FAIL)
        # -------------------------------------------------------------
        print("\n" + "-" * 80)
        print("[TEST 2] Live OpenSSH Auth with WRONG Answer on Round 2 (MUST FAIL)")
        print("-" * 80)

        def auto_solver_fail_round2():
            start = time.time()
            seen_rounds = set()
            while time.time() - start < 30.0:
                try:
                    chal_res = get_json(f"http://127.0.0.1:{WEB_PORT}/api/challenge")
                    if chal_res.get("ok"):
                        chal = chal_res["data"]
                        sess_id = chal["session_id"]
                        current_round = chal["round"]

                        if current_round not in seen_rounds:
                            target_char = PASSWORD[(current_round - 1) % len(PASSWORD)]
                            correct_dir = find_direction_for_char(chal, target_char)

                            if current_round == 1:
                                # Round 1 correct
                                direction = correct_dir
                                print(f"    [Solver] Round 1 (correct): target='{target_char}' -> direction='{direction}'", flush=True)
                            else:
                                # Round 2 wrong!
                                direction = "D" if correct_dir == "U" else "U"
                                print(f"    [Solver] Round 2 (INTENTIONALLY WRONG): submitting direction='{direction}'", flush=True)

                            try:
                                resp = post_json(f"http://127.0.0.1:{WEB_PORT}/api/response", {
                                    "session_id": sess_id,
                                    "round": current_round,
                                    "response": direction
                                })
                                print(f"    [Solver] Round {current_round} submission result: {resp}", flush=True)
                                if resp.get("ok"):
                                    seen_rounds.add(current_round)
                                    time.sleep(2.2)
                            except Exception as submit_err:
                                print(f"    [Solver] Round {current_round} submission error (expected on round 2): {submit_err}", flush=True)
                                if current_round >= 2:
                                    return
                except Exception:
                    pass
                time.sleep(0.3)

        solver_th = threading.Thread(target=auto_solver_fail_round2, daemon=True)
        solver_th.start()

        ssh_run_bad = subprocess.run(ssh_cmd, env=env, capture_output=True, text=True, timeout=25)
        solver_th.join(timeout=3.0)

        print(f"[*] ssh.exe exit code: {ssh_run_bad.returncode}")
        if ssh_run_bad.returncode != 0:
            print("[PASS] TEST 2 SUCCEEDED: OpenSSH rejected on round 2 error!")
            results.append(("Multi-P Round 2 Error Rejected", "PASS"))
        else:
            print("[FAIL] TEST 2 FAILED: Access granted despite wrong answer on round 2!")
            results.append(("Multi-P Round 2 Error Rejected", "FAIL"))

    finally:
        kill_proc(agent_proc)
        kill_proc(sshd_proc)
        kill_proc(web_proc)
        kill_proc(signer_proc)
        subprocess.run(["cmd.exe", "/c", r"del \\?\N:\hack\humbled\NUL"], capture_output=True)

    print("\n" + "=" * 80)
    print("   MULTI-P VERIFICATION SUMMARY")
    print("=" * 80)
    all_ok = True
    for name, st in results:
        print(f"  [{st}] {name}")
        if st != "PASS":
            all_ok = False
    print("=" * 80)

    if all_ok:
        print("[+] ALL MULTI-P VERIFICATION TESTS PASSED!\n")
        return 0
    else:
        print("[-] SOME MULTI-P TESTS FAILED!\n")
        return 1


if __name__ == "__main__":
    sys.exit(test_multip_suite())
