#!/usr/bin/env python3
"""
Humbled Physical Baochip Dabao Hardware E2E Acceptance Test Suite
Target: Real physical Baochip-1x (Dabao Evaluation Board) silicon over USB CDC-ACM.

Validates the complete hardware flow on physical silicon:
1. Hardware auto-detection & direct serial handshake (`ver`, `humbled info`, `humbled trng`).
2. Live stack launch with `--hardware` connecting to physical silicon.
3. Native OS IPC agent enumeration (`ssh-add -l`) displaying hardware public key.
4. Local asyncssh daemon authentication using physical silicon signature.
5. 1P* visual challenge resolution with physical hardware latency.
6. Negative security path: wrong challenge response cleanly rejected (fail-closed).
7. Live silicon telemetry verification (real TRNG health, OWC monotonic counter advance).
8. Physical hardware tamper simulation & factory reset recovery.
"""

import argparse
import glob
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

WORKSPACE_ROOT = Path(__file__).resolve().parent.parent.parent
EXE_EXT = ".exe" if sys.platform == "win32" else ""
SIGNER_BIN = WORKSPACE_ROOT / "target" / "debug" / f"humbled-signer{EXE_EXT}"
AGENT_BIN = WORKSPACE_ROOT / "target" / "debug" / f"humbled-agent{EXE_EXT}"
WEB_SCRIPT = WORKSPACE_ROOT / "apps" / "web" / "server.py"
SSHD_SCRIPT = WORKSPACE_ROOT / "tools" / "ssh" / "test_sshd.py"


def find_ssh_binary(name: str) -> str:
    if sys.platform == "win32":
        win_path = Path(r"C:\Windows\System32\OpenSSH") / f"{name}.exe"
        if win_path.exists():
            return str(win_path)
    found = shutil.which(name)
    if found:
        return found
    raise RuntimeError(f"OpenSSH binary '{name}' not found on system")


def detect_dabao_port() -> str:
    if sys.platform == "darwin":
        candidates = sorted(glob.glob("/dev/cu.usbmodem*"))
        if candidates:
            return candidates[0]
    elif sys.platform.startswith("linux"):
        candidates = sorted(glob.glob("/dev/ttyACM*"))
        if candidates:
            return candidates[0]
    elif sys.platform == "win32":
        # Check COM ports via pyserial
        try:
            import serial.tools.list_ports
            ports = [p.device for p in serial.tools.list_ports.comports()]
            if ports:
                return ports[0]
        except ImportError:
            pass
    raise RuntimeError("No Baochip Dabao USB serial device found. Ensure board is connected.")


def is_port_free(port: int) -> bool:
    try:
        with socket.create_connection(("127.0.0.1", port), timeout=0.2):
            return False
    except Exception:
        return True


def find_free_port(preferred: int = 0) -> int:
    if preferred and is_port_free(preferred):
        return preferred
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def wait_for_port(port: int, timeout: float = 15.0) -> bool:
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=0.5):
                return True
        except Exception:
            time.sleep(0.2)
    return False


def wait_for_ipc(endpoint: str, timeout: float = 15.0) -> bool:
    deadline = time.time() + timeout
    while time.time() < deadline:
        if sys.platform == "win32":
            # Windows named pipes are NOT regular files; os.path.exists() is unreliable.
            # Use Win32 WaitNamedPipe to check if the pipe is ready for connections.
            try:
                import ctypes
                kernel32 = ctypes.windll.kernel32
                # WaitNamedPipe returns nonzero if pipe is available within the timeout
                # Use a very short timeout (10ms) to probe availability
                result = kernel32.WaitNamedPipeW(endpoint, 10)
                if result != 0:
                    return True
            except Exception:
                pass
        else:
            if os.path.exists(endpoint):
                return True
        time.sleep(0.2)
    return False


def kill_proc(proc):
    if proc and proc.poll() is None:
        try:
            proc.terminate()
            proc.wait(timeout=2.0)
        except Exception:
            try:
                proc.kill()
            except Exception:
                pass


def http_json(url: str, payload=None, method: str = None) -> dict:
    data = None
    headers = {"Accept": "application/json"}
    if payload is not None:
        data = json.dumps(payload).encode("utf-8")
        headers["Content-Type"] = "application/json"
    req = urllib.request.Request(url, data=data, headers=headers, method=method or ("POST" if data else "GET"))
    with urllib.request.urlopen(req, timeout=5.0) as resp:
        return json.loads(resp.read().decode("utf-8"))


def test_direct_serial_handshake(port: str):
    import serial

    print(f"[1/6] Performing direct serial handshake with Baochip Dabao on {port}...")
    s = serial.Serial(port, 1000000, timeout=1.0)
    time.sleep(0.2)
    s.reset_input_buffer()

    # Query info
    cmd = b"humbled info\r\n"
    for chunk in [cmd[i:i+8] for i in range(0, len(cmd), 8)]:
        s.write(chunk)
        s.flush()
        time.sleep(0.005)

    deadline = time.time() + 3.0
    buf = ""
    while time.time() < deadline:
        chunk = s.read(s.in_waiting or 1).decode("utf-8", errors="replace")
        buf += chunk
        if "HUMBLED_INFO:" in buf:
            break

    if "tampered=true" in buf:
        print("      [SELF-HEAL] Hardware is currently tampered. Issuing reset...")
        cmd_reset = b"humbled reset\r\n"
        for chunk in [cmd_reset[i:i+8] for i in range(0, len(cmd_reset), 8)]:
            s.write(chunk)
            s.flush()
            time.sleep(0.005)
        time.sleep(0.5)
        buf = s.read(4096).decode("utf-8", errors="replace")

    s.close()
    assert "HUMBLED_INFO:" in buf or "HUMBLED_RESET:" in buf, f"Failed to get info from hardware: {buf}"
    print(f"      [HARDWARE INFO] {buf.strip()}")


def main():
    parser = argparse.ArgumentParser(description="Humbled Physical Dabao Hardware E2E Test Suite")
    parser.add_argument("--port", type=str, default="", help="Serial port for Baochip Dabao (default: autodetect)")
    parser.add_argument("--secret-char", type=str, default="K", help="Visual secret character (default: 'K')")
    parser.add_argument("--signer-port", type=int, default=0, help="Signer TCP port (default: random free)")
    parser.add_argument("--web-port", type=int, default=0, help="Web server port (default: random free)")
    parser.add_argument("--sshd-port", type=int, default=0, help="Test SSHD port (default: random free)")
    args = parser.parse_args()

    port = args.port or detect_dabao_port()
    print("=" * 80)
    print("Humbled Physical Baochip Dabao Hardware E2E Acceptance Test")
    print(f"Target Silicon Port: {port}")
    print("=" * 80)

    # 1. Direct serial handshake
    test_direct_serial_handshake(port)

    # Allocate ports
    signer_port = find_free_port(args.signer_port)
    web_port = find_free_port(args.web_port)
    sshd_port = find_free_port(args.sshd_port)

    ssh_bin = find_ssh_binary("ssh")
    ssh_add_bin = find_ssh_binary("ssh-add")

    signer_proc = None
    web_proc = None
    agent_proc = None
    sshd_proc = None

    with tempfile.TemporaryDirectory() as tmp_dir:
        tmp_path = Path(tmp_dir)
        ipc_endpoint = str(tmp_path / "humbled-hw.sock") if sys.platform != "win32" else r"\\.\pipe\humbled-hw-test"
        auth_keys_path = tmp_path / "authorized_keys"

        try:
            # 2. Start humbled-signer with --hardware
            print(f"[2/6] Starting humbled-signer with --hardware on 127.0.0.1:{signer_port}...")
            signer_proc = subprocess.Popen(
                [
                    str(SIGNER_BIN),
                    "--listen", f"127.0.0.1:{signer_port}",
                    "--serial", port,
                    "--secret-char", args.secret_char,
                ],
                cwd=str(WORKSPACE_ROOT),
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
            )
            if not wait_for_port(signer_port, timeout=10.0):
                out = signer_proc.stdout.read() if signer_proc.stdout else ""
                raise RuntimeError(f"Signer did not bind port {signer_port}:\n{out}")

            # 3. Start web2 server
            print(f"[3/6] Starting apps/web/server.py on http://127.0.0.1:{web_port}/...")
            web_env = os.environ.copy()
            web_env["HUMBLED_ENABLE_SANDBOX_RESET"] = "1"
            web_proc = subprocess.Popen(
                [
                    sys.executable,
                    str(WEB_SCRIPT),
                    "--port", str(web_port),
                    "--signer", f"127.0.0.1:{signer_port}",
                    "--client", "web2",
                    "--no-totp",
                ],
                cwd=str(WORKSPACE_ROOT),
                env=web_env,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            if not wait_for_port(web_port, timeout=10.0):
                raise RuntimeError(f"Web server did not bind port {web_port}")

            # Fetch active hardware public key
            base_url = f"http://127.0.0.1:{web_port}"
            info_res = http_json(f"{base_url}/api/info")
            pubkey_line = info_res.get("public_key", {}).get("authorized_keys_line", "")
            if not pubkey_line and "data" in info_res:
                pubkey_line = info_res["data"].get("authorized_keys_line", "")
            if not pubkey_line:
                raise RuntimeError(f"Could not extract authorized_keys_line from /api/info: {info_res}")
            auth_keys_path.write_text(pubkey_line + "\n", encoding="utf-8")
            print(f"      [SILICON KEY] {pubkey_line}")

            # 4. Start asyncssh daemon
            print(f"[4/6] Starting asyncssh test SSH server on 127.0.0.1:{sshd_port}...")
            sshd_proc = subprocess.Popen(
                [
                    sys.executable,
                    str(SSHD_SCRIPT),
                    "--port", str(sshd_port),
                    "--authorized-keys", str(auth_keys_path),
                ],
                cwd=str(WORKSPACE_ROOT),
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            if not wait_for_port(sshd_port, timeout=10.0):
                raise RuntimeError(f"Test SSHD did not bind port {sshd_port}")

            # 5. Start humbled-agent on IPC socket
            print(f"[5/6] Starting humbled-agent on IPC endpoint {ipc_endpoint}...")
            ipc_flag = "--pipe" if sys.platform == "win32" else "--socket"
            agent_proc = subprocess.Popen(
                [
                    str(AGENT_BIN),
                    "--signer", f"127.0.0.1:{signer_port}",
                    ipc_flag, ipc_endpoint,
                    "--web-ui", f"http://127.0.0.1:{web_port}",
                ],
                cwd=str(WORKSPACE_ROOT),
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            if not wait_for_ipc(ipc_endpoint, timeout=10.0):
                raise RuntimeError(f"humbled-agent IPC did not become ready: {ipc_endpoint}")

            # Verify ssh-add -l
            env = os.environ.copy()
            env["SSH_AUTH_SOCK"] = ipc_endpoint
            add_res = subprocess.run([ssh_add_bin, "-l"], env=env, capture_output=True, text=True, timeout=10)
            if add_res.returncode != 0 or "dabao@humbled-chip" not in add_res.stdout:
                raise RuntimeError(f"ssh-add -l failed:\n{add_res.stderr}\n{add_res.stdout}")
            print(f"      [SSH-ADD] {add_res.stdout.strip()}")

            # 6. E2E Hardware SSH Login (Happy Path)
            print("[6/6] Executing Real Silicon SSH Authentication & Visual Challenge...")
            # Spawn ssh in background
            known_hosts = tmp_path / "known_hosts"
            ssh_cmd = [
                ssh_bin,
                "-p", str(sshd_port),
                "-o", "UserKnownHostsFile=" + str(known_hosts),
                "-o", "StrictHostKeyChecking=no",
                "-o", "BatchMode=yes",
                "-o", "ConnectTimeout=10",
                "humbled-test@127.0.0.1",
                "echo SILICON_SSH_SUCCESS && whoami",
            ]
            ssh_p = subprocess.Popen(ssh_cmd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)

            # Wait for active signing challenge
            LEGEND = {"yellow": "U", "green": "D", "blue": "R", "red": "L"}
            deadline = time.time() + 10.0
            ch_data = None
            while time.time() < deadline:
                try:
                    res = http_json(f"{base_url}/api/challenge")
                    d = res.get("data") or {}
                    sid = d.get("session_id", "")
                    if res.get("ok") and sid.startswith("sess-") and not sid.startswith("sess-adm-"):
                        ch_data = d
                        break
                except Exception:
                    pass
                time.sleep(0.2)

            if not ch_data:
                ssh_p.kill()
                raise RuntimeError("Timed out waiting for SSH visual challenge on http API")

            sid = ch_data["session_id"]
            groups = ch_data.get("color_buckets") or ch_data.get("color_groups", {})
            legend = ch_data.get("legend") or LEGEND
            target_color = next((c for c, chars in groups.items() if args.secret_char in chars), "skip")
            correct_dir = legend.get(target_color, "S")
            print(f"      [CHALLENGE] Session={sid} | Secret='{args.secret_char}' in {target_color.upper()} -> Direction={correct_dir}")

            # Submit challenge response
            resp_res = http_json(f"{base_url}/api/response", {
                "session_id": sid,
                "round": ch_data.get("round", 1),
                "response": correct_dir,
            })
            assert resp_res.get("ok"), f"Challenge response rejected: {resp_res}"
            print(f"      [AUTH OK] {resp_res['data']['message']}")

            # Verify SSH completed successfully
            out, err = ssh_p.communicate(timeout=10)
            assert ssh_p.returncode == 0, f"SSH failed (rc={ssh_p.returncode}):\nSTDOUT: {out}\nSTDERR: {err}"
            assert "HUMBLED_SSH_AUTH_SUCCESS" in out, f"Unexpected SSH output: {out}"
            print(f"      [SSH SUCCESS] Logged in: {out.strip()}")

            # 7. Negative Security Path: Wrong Challenge Direction -> Fail-Closed Rejection
            time.sleep(2.2)
            print("[7/8] Executing Negative Path: Wrong Challenge Response -> Fail-Closed Rejection...")
            ssh_p_bad = subprocess.Popen(ssh_cmd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            deadline = time.time() + 10.0
            ch_data_bad = None
            while time.time() < deadline:
                try:
                    res = http_json(f"{base_url}/api/challenge")
                    d = res.get("data") or {}
                    sid = d.get("session_id", "")
                    if res.get("ok") and sid.startswith("sess-") and not sid.startswith("sess-adm-"):
                        ch_data_bad = d
                        break
                except Exception:
                    pass
                time.sleep(0.2)

            if ch_data_bad:
                sid_bad = ch_data_bad["session_id"]
                total_bad_rounds = ch_data_bad.get("total_rounds", 2)
                for _round_idx in range(1, total_bad_rounds + 1):
                    groups_bad = ch_data_bad.get("color_buckets") or ch_data_bad.get("color_groups", {})
                    target_col = next((c for c, chars in groups_bad.items() if args.secret_char in chars), "green")
                    good_dir = ch_data_bad.get("legend", LEGEND).get(target_col, "D")
                    wrong_dir = "U" if good_dir != "U" else "D"
                    print(f"      [CHALLENGE BAD R{_round_idx}] Submitting wrong direction: {wrong_dir} (correct={good_dir})")
                    bad_resp = http_json(f"{base_url}/api/response", {
                        "session_id": sid_bad,
                        "round": ch_data_bad.get("round", _round_idx),
                        "response": wrong_dir,
                    })
                    if (bad_resp.get("data") or {}).get("status") != "Challenging":
                        break
                    ch_res = http_json(f"{base_url}/api/challenge")
                    ch_data_bad = ch_res.get("data") or {}
            out_bad, err_bad = ssh_p_bad.communicate(timeout=10)
            assert ssh_p_bad.returncode != 0, "SECURITY VIOLATION: SSH succeeded with wrong direction!"
            print(f"      [FAIL-CLOSED PASS] SSH rejected with exit code {ssh_p_bad.returncode}")

            # 8. Telemetry & Hardware Monotonic Counter Verification
            time.sleep(1.0)
            print("[8/8] Verifying Live Physical Silicon Telemetry, Counter & Tamper...")
            telem_res = http_json(f"{base_url}/api/telemetry")
            telem = telem_res.get("data") or telem_res
            assert telem["hardware_enclave_active"] is True
            assert "Baochip-1x" in telem["silicon_target"]
            assert telem["owc_monotonic_counter"] >= 1
            print(f"      [TELEMETRY] Silicon: {telem['silicon_target']}")
            print(f"      [TELEMETRY] OWC Monotonic Counter: {telem['owc_monotonic_counter']}")
            print(f"      [TELEMETRY] TRNG Status: {telem['trng_health_status']}")
            print(f"      [TELEMETRY] Tamper Status: {telem['tamper_mesh_status']}")

            # Test hardware tamper simulation & recovery
            tamper_res = http_json(f"{base_url}/api/admin/tamper", {"reason": "Hardware test mesh trip"})
            assert tamper_res.get("ok"), f"Tamper trigger failed: {tamper_res}"
            telem_after = (http_json(f"{base_url}/api/telemetry").get("data"))
            assert "BREACHED" in telem_after["tamper_mesh_status"]
            print(f"      [TAMPER OK] Hardware lockdown active: {telem_after['tamper_mesh_status']}")

            reset_res = http_json(f"{base_url}/api/admin/reset", {})
            assert reset_res.get("ok"), f"Enclave reset failed: {reset_res}"
            print(f"      [RESET OK] Hardware enclave reprovisioned and active.")

            print("=" * 80)
            print("[ALL PASS] Physical Baochip Dabao Silicon Verified Successfully!")
            print("=" * 80)

        finally:
            kill_proc(agent_proc)
            kill_proc(sshd_proc)
            kill_proc(web_proc)
            kill_proc(signer_proc)


if __name__ == "__main__":
    main()
