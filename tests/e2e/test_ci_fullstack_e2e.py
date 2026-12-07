#!/usr/bin/env python3
"""
Humbled Cross-Platform CI Full-Stack E2E Test Suite (v0.7)
Self-contained (zero secrets, zero external VM dependency) for Linux, macOS, and Windows.

Validates the complete end-to-end flow:
1. TOTP enrollment (PRD v0.5 Dual-Factor config generation).
2. Humbled Signer microkernel (Dabao mode, Visual + TOTP gated).
3. Humbled Web2 SvelteKit static UI served via apps/web/server.py (strict port 9999).
4. Humbled Native SSH Agent (Named Pipe on Windows, Unix domain socket on Linux/macOS).
5. Stock OpenSSH `ssh-add -l` enumeration over native OS IPC transport.
6. Local asyncssh daemon (`tools/ssh/test_sshd.py`) enforcing publickey-only auth.
7. Stock OpenSSH `ssh` login + Headless Playwright Chromium solving DOM challenge (PASS).
8. Stock OpenSSH `ssh` login + Headless Playwright Chromium clicking wrong direction (FAIL-CLOSED).
9. Live Diagnostics, Telemetry, Rollback rejection, Tamper Zeroization, and Enclave Reset Recovery.
"""

import argparse
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.request
from pathlib import Path

from playwright.sync_api import sync_playwright

WORKSPACE_ROOT = Path(__file__).resolve().parent.parent.parent
EXE_EXT = ".exe" if sys.platform == "win32" else ""
SIGNER_BIN = WORKSPACE_ROOT / "target" / "debug" / f"humbled-signer{EXE_EXT}"
BRIDGE_BIN = WORKSPACE_ROOT / "target" / "debug" / f"humbled-xous-bridge{EXE_EXT}"
AGENT_BIN = WORKSPACE_ROOT / "target" / "debug" / f"humbled-agent{EXE_EXT}"
WEB_SCRIPT = WORKSPACE_ROOT / "apps" / "web" / "server.py"
SSHD_SCRIPT = WORKSPACE_ROOT / "tools" / "ssh" / "test_sshd.py"
ENROLL_SCRIPT = WORKSPACE_ROOT / "tools" / "development-enrollment" / "enroll.py"


def find_ssh_binary(name: str) -> str:
    if sys.platform == "win32":
        win_path = Path(r"C:\Windows\System32\OpenSSH") / f"{name}.exe"
        if win_path.exists():
            return str(win_path)
        found = shutil.which(f"{name}.exe")
        if found:
            return found
    found = shutil.which(name)
    if found:
        return found
    raise RuntimeError(f"OpenSSH binary '{name}' not found on system")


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
                # endpoint must not have the \\.\pipe\ prefix stripped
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
            proc.wait(timeout=3.0)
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


def start_sshd_subprocess(sshd_port: int, auth_keys_path: Path):
    # Check whether asyncssh is importable in current Python interpreter
    check_asyncssh = subprocess.run(
        [sys.executable, "-c", "import asyncssh, cryptography"],
        capture_output=True,
        text=True,
    )
    if check_asyncssh.returncode == 0:
        cmd = [
            sys.executable,
            str(SSHD_SCRIPT),
            "--port",
            str(sshd_port),
            "--authorized-keys",
            str(auth_keys_path),
        ]
    else:
        uv_bin = shutil.which("uv")
        if not uv_bin and sys.platform == "win32":
            for candidate in [r"N:\Apps\scoop\shims\uv.exe", r"C:\Users\hiro\scoop\shims\uv.exe"]:
                if os.path.exists(candidate):
                    uv_bin = candidate
                    break
        if not uv_bin:
            raise RuntimeError("asyncssh not available and 'uv' binary not found")
        cmd = [
            uv_bin,
            "run",
            "--with",
            "asyncssh",
            "--with",
            "cryptography",
            "python",
            str(SSHD_SCRIPT),
            "--port",
            str(sshd_port),
            "--authorized-keys",
            str(auth_keys_path),
        ]

    proc = subprocess.Popen(
        cmd,
        cwd=str(WORKSPACE_ROOT),
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    if not wait_for_port(sshd_port, timeout=20.0):
        kill_proc(proc)
        raise RuntimeError(f"Test SSH daemon failed to listen on port {sshd_port}")
    return proc


def run_ssh_challenge_with_playwright(
    ssh_bin: str,
    sshd_port: int,
    ipc_endpoint: str,
    tmp_path: Path,
    session_file: Path,
    screenshots_dir: Path,
    wrong_direction: bool = False,
):
    if session_file.exists():
        session_file.unlink()

    empty_cfg = tmp_path / "empty_ssh_config"
    empty_cfg.write_text("", encoding="utf-8")
    temp_known_hosts = tmp_path / "known_hosts"
    temp_known_hosts.write_text("", encoding="utf-8")

    ssh_out_path = tmp_path / ("ssh_fail_out.txt" if wrong_direction else "ssh_pass_out.txt")
    ssh_err_path = tmp_path / ("ssh_fail_err.txt" if wrong_direction else "ssh_pass_err.txt")

    env = os.environ.copy()
    env["SSH_AUTH_SOCK"] = ipc_endpoint

    ssh_cmd = [
        ssh_bin,
        "-v",
        "-F",
        str(empty_cfg),
        "-p",
        str(sshd_port),
        "-o",
        "StrictHostKeyChecking=no",
        "-o",
        f"UserKnownHostsFile={temp_known_hosts}",
        "-o",
        "PasswordAuthentication=no",
        "-o",
        "PubkeyAuthentication=yes",
        "-o",
        "IdentitiesOnly=no",
        "-o",
        "BatchMode=yes",
        "-o",
        "ConnectTimeout=15",
        "testuser@127.0.0.1",
        "whoami",
    ]

    with open(ssh_out_path, "w", encoding="utf-8") as out_f, open(ssh_err_path, "w", encoding="utf-8") as err_f:
        ssh_proc = subprocess.Popen(
            ssh_cmd,
            env=env,
            stdout=out_f,
            stderr=err_f,
            cwd=str(WORKSPACE_ROOT),
            text=True,
        )

        # Wait for active session file created by humbled-agent
        auth_url = None
        for _ in range(100):
            time.sleep(0.2)
            if session_file.exists():
                try:
                    data = json.loads(session_file.read_text(encoding="utf-8"))
                    auth_url = data.get("auth_url")
                    if auth_url:
                        print(f"      [SESSION] {data.get('session_id')} -> {auth_url}")
                        break
                except Exception:
                    pass
            if ssh_proc.poll() is not None:
                break

        if not auth_url:
            kill_proc(ssh_proc)
            raise RuntimeError(
                f"Agent never opened interactive session.\nSSH stderr:\n{ssh_err_path.read_text(encoding='utf-8', errors='replace')}"
            )

        # Solve (or intentionally mis-answer) visual challenge in headless Playwright Chromium
        with sync_playwright() as p:
            browser = p.chromium.launch(headless=True)
            context = browser.new_context(viewport={"width": 1280, "height": 900})
            page = context.new_page()

            page.goto(auth_url, wait_until="networkidle")
            if not wrong_direction:
                page.screenshot(path=str(screenshots_dir / "0_device_pin_confirmation.png"))

            connect_btn = page.locator('button:has-text("Connect & Authorize")')
            if connect_btn.count() > 0:
                connect_btn.first.click()

            pinpoint_input = page.locator('input[placeholder="Pinpoint character..."]')
            pinpoint_input.wait_for(state="visible", timeout=10000)
            if not wrong_direction:
                page.screenshot(path=str(screenshots_dir / "1_initial_challenge_view.png"))

            # Solve all 1P* rounds (with per-round rotated legend and optional decoy Skip rounds)
            max_rounds = 15
            for round_idx in range(1, max_rounds + 1):
                # Wait for pinpoint input to be ready at start of each round
                pinpoint_input.wait_for(state="visible", timeout=10000)
                pinpoint_input.fill("1")
                time.sleep(0.3)

                # Wait for either Tile Color: (present) or Absent decoy tile (Skip)
                tile_color_loc = page.locator('text="Tile Color:"')
                absent_loc = page.locator('text="Absent decoy tile"')
                for _ in range(50):
                    if tile_color_loc.count() > 0 or absent_loc.count() > 0:
                        break
                    time.sleep(0.1)

                if absent_loc.count() > 0:
                    located_banner = "Absent decoy tile"
                    correct_dir = "Skip"
                else:
                    located_banner = tile_color_loc.locator("xpath=..").inner_text()
                    label_upper = located_banner.upper()
                    if "AMBER" in label_upper:
                        correct_dir = "Up"
                    elif "EMERALD" in label_upper:
                        correct_dir = "Down"
                    elif "COBALT" in label_upper:
                        correct_dir = "Right"
                    elif "CRIMSON" in label_upper:
                        correct_dir = "Left"
                    else:
                        correct_dir = "Skip"

                chosen_dir = ("Down" if correct_dir == "Up" else "Up") if wrong_direction else correct_dir
                print(f"      [PLAYWRIGHT R{round_idx}] {located_banner.strip()} | Correct={correct_dir} | Clicking={chosen_dir}")

                if not wrong_direction and round_idx == 1:
                    page.screenshot(path=str(screenshots_dir / "2_pinpoint_highlight.png"))

                page.locator(f'button[aria-label*="Direction {chosen_dir}"]').click()
                time.sleep(0.2)

                submit_btn = page.locator('button:has-text("Authorize Cryptographic Signature")')
                submit_btn.click()

                # Check whether terminal state is reached or next 1P* round loaded
                expected_banner = "AUTHENTICATION REFUSED" if wrong_direction else "AUTHENTICATION AUTHORIZED"
                auth_ok = page.get_by_text("AUTHENTICATION AUTHORIZED")
                auth_refused = page.get_by_text("AUTHENTICATION REFUSED")
                reached_terminal = False
                for _ in range(60):  # Increased from 40 to 60 iterations (9s total)
                    if (auth_ok.count() > 0 and auth_ok.first.is_visible()) or (
                        auth_refused.count() > 0 and auth_refused.first.is_visible()
                    ):
                        reached_terminal = True
                        break
                    # Wait briefly for next round or terminal banner
                    time.sleep(0.15)
                if reached_terminal:
                    break
                # Wait for next round's UI to fully render (longer timeout for CI)
                time.sleep(0.5)
                pinpoint_input.wait_for(state="visible", timeout=10000)
                pinpoint_input.fill("")

            expected_banner = "AUTHENTICATION REFUSED" if wrong_direction else "AUTHENTICATION AUTHORIZED"
            page.get_by_text(expected_banner).wait_for(state="visible", timeout=10000)

            ss_name = "4_rejected_wrong_direction.png" if wrong_direction else "3_authorized_signature.png"
            page.screenshot(path=str(screenshots_dir / ss_name))
            browser.close()

        try:
            ssh_proc.wait(timeout=20)
        except subprocess.TimeoutExpired:
            kill_proc(ssh_proc)
            raise RuntimeError("SSH process timed out waiting for completion after browser verdict")

    stdout_text = ssh_out_path.read_text(encoding="utf-8", errors="replace")
    stderr_text = ssh_err_path.read_text(encoding="utf-8", errors="replace")
    return ssh_proc.returncode, stdout_text, stderr_text


def main():
    parser = argparse.ArgumentParser(description="Humbled CI Cross-Platform Full-Stack E2E Test")
    parser.add_argument("--signer-port", type=int, default=0)
    parser.add_argument("--web-port", type=int, default=0)
    parser.add_argument("--sshd-port", type=int, default=0)
    parser.add_argument(
        "--screenshots-dir",
        default=str(WORKSPACE_ROOT / ".ai" / "ci_e2e_screenshots"),
        help="Directory for Playwright screenshot artifacts",
    )
    args = parser.parse_args()
    if args.signer_port == 0:
        args.signer_port = find_free_port()
    if args.web_port == 0:
        args.web_port = find_free_port(preferred=9999)
    if args.sshd_port == 0:
        args.sshd_port = find_free_port()

    screenshots_dir = Path(args.screenshots_dir)
    screenshots_dir.mkdir(parents=True, exist_ok=True)
    ai_dir = WORKSPACE_ROOT / ".ai"
    ai_dir.mkdir(parents=True, exist_ok=True)
    session_file = ai_dir / "humbled_active_session.json"

    for bin_path in (SIGNER_BIN, BRIDGE_BIN, AGENT_BIN):
        if not bin_path.exists():
            raise FileNotFoundError(f"Required binary missing: {bin_path}. Run `cargo build --workspace` first.")

    web2_index = WORKSPACE_ROOT / "apps" / "web2" / "build" / "index.html"
    if not web2_index.exists():
        raise FileNotFoundError(f"Web2 build missing: {web2_index}. Run `bun run build` in apps/web2 first.")

    ssh_bin = find_ssh_binary("ssh")
    ssh_add_bin = find_ssh_binary("ssh-add")

    print("=" * 80)
    print("HUMBLED v0.7 — CROSS-PLATFORM FULL-STACK E2E VERIFICATION (CI)")
    print(f"Platform: {sys.platform} | Web UI: http://127.0.0.1:{args.web_port}/ | Signer: {args.signer_port}")
    print("=" * 80)

    with tempfile.TemporaryDirectory(prefix="humbled-ci-e2e-") as tmp_str:
        tmp_path = Path(tmp_str)
        config_toml = tmp_path / "config.toml"
        replay_json = tmp_path / "replay_state.json"
        auth_keys_path = tmp_path / "authorized_keys"
        ipc_endpoint = (
            rf"\\.\pipe\humbled-ci-e2e-{os.getpid()}"
            if sys.platform == "win32"
            else str(tmp_path / "humbled-ci-agent.sock")
        )

        signer_proc = None
        web_proc = None
        agent_proc = None
        sshd_proc = None

        try:
            # 1. Provision PRD v0.5 TOTP development seed in temp config
            print("[1/7] Provisioning PRD v0.5 TOTP development config...")
            enroll_res = subprocess.run(
                [sys.executable, str(ENROLL_SCRIPT), "--path", str(config_toml), "--force"],
                capture_output=True,
                text=True,
            )
            if enroll_res.returncode != 0:
                raise RuntimeError(f"TOTP enrollment failed: {enroll_res.stderr}")

            # 2. Start Humbled Signer with Dabao key + Visual '1' + Auto-TOTP
            print(f"[2/7] Starting humbled-signer on 127.0.0.1:{args.signer_port}...")
            signer_proc = subprocess.Popen(
                [
                    str(SIGNER_BIN),
                    "--listen",
                    f"127.0.0.1:{args.signer_port}",
                    "--dabao",
                    "--secret-char",
                    "1",
                    "--config",
                    str(config_toml),
                    "--replay-state",
                    str(replay_json),
                ],
                cwd=str(WORKSPACE_ROOT),
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            if not wait_for_port(args.signer_port):
                raise RuntimeError("humbled-signer failed to listen")

            # 3. Start Web Server serving apps/web2 build with TOTP augmentation
            print(f"[3/7] Starting apps/web/server.py on http://127.0.0.1:{args.web_port}/...")
            web_env = os.environ.copy()
            web_env["HUMBLED_ENABLE_SANDBOX_RESET"] = "1"
            web_proc = subprocess.Popen(
                [
                    sys.executable,
                    str(WEB_SCRIPT),
                    "--port",
                    str(args.web_port),
                    "--signer",
                    f"127.0.0.1:{args.signer_port}",
                    "--client",
                    "web2",
                    "--config",
                    str(config_toml),
                ],
                env=web_env,
                cwd=str(WORKSPACE_ROOT),
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            if not wait_for_port(args.web_port):
                raise RuntimeError("Web server failed to listen")

            # 4. Fetch public key via bridge & write isolated authorized_keys
            bridge_out = subprocess.check_output(
                [str(BRIDGE_BIN), "--info", "--target", f"127.0.0.1:{args.signer_port}"],
                cwd=str(WORKSPACE_ROOT),
                text=True,
            )
            pub_line = next((ln.strip() for ln in bridge_out.splitlines() if ln.strip().startswith("ssh-ed25519 AAA")), None)
            if not pub_line:
                raise RuntimeError(f"Failed to retrieve Ed25519 public key from bridge:\n{bridge_out}")
            auth_keys_path.write_text(pub_line + "\n", encoding="utf-8")
            print(f"      [KEY] {pub_line}")

            # 5. Start SSH Server (asyncssh publickey-only)
            print(f"[4/7] Starting asyncssh test SSH daemon on 127.0.0.1:{args.sshd_port}...")
            sshd_proc = start_sshd_subprocess(args.sshd_port, auth_keys_path)

            # 6. Start Humbled Agent (Pipe on Windows, Unix Socket on Linux/macOS)
            print(f"[5/7] Starting humbled-agent on IPC endpoint: {ipc_endpoint}...")
            ipc_flag = "--pipe" if sys.platform == "win32" else "--socket"
            agent_proc = subprocess.Popen(
                [
                    str(AGENT_BIN),
                    "--signer",
                    f"127.0.0.1:{args.signer_port}",
                    ipc_flag,
                    ipc_endpoint,
                    "--web-ui",
                    f"http://127.0.0.1:{args.web_port}",
                ],
                cwd=str(WORKSPACE_ROOT),
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            if not wait_for_ipc(ipc_endpoint):
                raise RuntimeError(f"humbled-agent IPC endpoint did not become ready: {ipc_endpoint}")

            # Verify stock OpenSSH `ssh-add -l`
            env = os.environ.copy()
            env["SSH_AUTH_SOCK"] = ipc_endpoint
            add_res = subprocess.run([ssh_add_bin, "-l"], env=env, capture_output=True, text=True, timeout=10)
            if add_res.returncode != 0 or "dabao@humbled-chip" not in add_res.stdout:
                raise RuntimeError(f"ssh-add -l failed:\nSTDOUT: {add_res.stdout}\nSTDERR: {add_res.stderr}")
            print(f"      [SSH-ADD] {add_res.stdout.strip()}")

            # 7A. Happy Path: Stock OpenSSH + Playwright Visual Challenge + Auto-TOTP
            print("[6/7] Running Happy Path: Stock OpenSSH + Headless Playwright DOM Challenge...")
            rc_pass, out_pass, err_pass = run_ssh_challenge_with_playwright(
                ssh_bin=ssh_bin,
                sshd_port=args.sshd_port,
                ipc_endpoint=ipc_endpoint,
                tmp_path=tmp_path,
                session_file=session_file,
                screenshots_dir=screenshots_dir,
                wrong_direction=False,
            )
            if rc_pass != 0 or "HUMBLED_SSH_AUTH_SUCCESS" not in out_pass:
                raise RuntimeError(
                    f"Happy path SSH login failed (rc={rc_pass})!\nSTDOUT:\n{out_pass}\nSTDERR:\n{err_pass}"
                )
            print(f"      [PASS] Stock OpenSSH logged in: {out_pass.strip()}")

            # Brief wait to respect signer 2s rate-limiting throttle (FR-12)
            time.sleep(2.2)

            # 7B. Negative Path: Wrong Direction Clicked -> Fail-Closed OpenSSH Rejection
            print("[7/7] Running Negative Path: Wrong Direction in Playwright -> Fail-Closed Rejection...")
            rc_fail, out_fail, err_fail = run_ssh_challenge_with_playwright(
                ssh_bin=ssh_bin,
                sshd_port=args.sshd_port,
                ipc_endpoint=ipc_endpoint,
                tmp_path=tmp_path,
                session_file=session_file,
                screenshots_dir=screenshots_dir,
                wrong_direction=True,
            )
            if rc_fail == 0 or "HUMBLED_SSH_AUTH_SUCCESS" in out_fail:
                raise RuntimeError("SECURITY VIOLATION: SSH login succeeded after wrong challenge response!")
            print(f"      [PASS] Incorrect challenge cleanly rejected (ssh exit={rc_fail})")

            # 7C. Adversarial Silicon Telemetry, Rollback Rejection & Tamper/Reset Recovery
            print("[ADV] Verifying Silicon Telemetry, Rollback Rejection, Tamper Zeroization & Reset...")
            base_url = f"http://127.0.0.1:{args.web_port}"
            diag = http_json(f"{base_url}/api/diagnostics")
            assert diag.get("ok") and diag.get("all_healthy"), f"Diagnostics unhealthy: {diag}"
            trng_diag = next(d for d in diag["diagnostics"] if d["name"] == "TRNG Entropy Health")
            assert trng_diag["status"] == "PASS", f"Expected TRNG PASS in diagnostics, got {trng_diag}"

            telem = http_json(f"{base_url}/api/telemetry")["data"]
            assert telem["owc_monotonic_counter"] >= 1, f"Expected OWC >= 1 after signing, got {telem}"
            assert "SECURE" in telem["tamper_mesh_status"], f"Expected SECURE mesh status, got {telem}"
            assert "HEALTHY" in telem["trng_health_status"], f"Expected HEALTHY TRNG status, got {telem}"

            rollback = http_json(f"{base_url}/api/admin/rollback", {"target_counter": 0})["data"]
            assert rollback["rejected"] is True, f"Rollback attack was not rejected: {rollback}"

            tamper = http_json(f"{base_url}/api/admin/tamper", {"reason": "CI active shield fault test"})["data"]
            assert tamper["tampered"] is True
            telem_tampered = http_json(f"{base_url}/api/telemetry")["data"]
            assert "BREACHED" in telem_tampered["tamper_mesh_status"], f"Expected BREACHED mesh, got {telem_tampered}"
            assert telem_tampered["tamper_event_count"] >= 1

            reset = http_json(f"{base_url}/api/admin/reset", {})["data"]
            assert reset["success"] is True and reset["tampered"] is False
            print("      [PASS] Telemetry, OWC rollback rejection, tamper lockdown & enclave reset verified!")

        finally:
            kill_proc(agent_proc)
            kill_proc(sshd_proc)
            kill_proc(web_proc)
            kill_proc(signer_proc)
            if session_file.exists():
                try:
                    session_file.unlink()
                except Exception:
                    pass

    print("\n" + "=" * 80)
    print(">>> SUCCESS: CI FULL-STACK E2E VERIFICATION PASSED (ALL CHECKS GREEN)! <<<")
    print("=" * 80)
    return 0


if __name__ == "__main__":
    sys.exit(main())
