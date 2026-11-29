import os
import sys
import time
import json
import subprocess
from pathlib import Path
from playwright.sync_api import sync_playwright

WORKSPACE_ROOT = Path("N:/hack/humbled")
SIGNER_BIN = WORKSPACE_ROOT / "target" / "debug" / "humbled-signer.exe"
AGENT_BIN = WORKSPACE_ROOT / "target" / "debug" / "humbled-agent.exe"
WEB_SCRIPT = WORKSPACE_ROOT / "apps" / "web" / "server.py"
SCREENSHOT_DIR = WORKSPACE_ROOT / ".ai" / "e2e_screenshots"
SCREENSHOT_DIR.mkdir(parents=True, exist_ok=True)

def cleanup():
    print("[CLEANUP] Stopping existing processes...")
    try:
        subprocess.run(["taskkill", "/F", "/IM", "humbled-signer.exe", "/IM", "humbled-agent.exe"], capture_output=True)
    except Exception:
        pass
    try:
        subprocess.run(["powershell", "-ExecutionPolicy", "Bypass", "-File", str(WORKSPACE_ROOT / "tools" / "windows" / "cleanup.ps1")], capture_output=True, timeout=5)
    except Exception as e:
        pass
    # Enforce strict OpenSSH NTFS permissions on ~/.humbled
    try:
        user_home = Path.home()
        humbled_dir = user_home / ".humbled"
        if humbled_dir.exists():
            username = os.environ.get("USERNAME", "hiro")
            subprocess.run(["icacls", str(humbled_dir), "/inheritance:r", "/grant:r", f"{username}:(OI)(CI)F"], capture_output=True)
            subprocess.run(["icacls", str(humbled_dir / "keys" / "*"), "/inheritance:r", "/grant:r", f"{username}:F"], capture_output=True)
    except Exception:
        pass

def main():
    print("=" * 80)
    print("HUMBLED v0.7 — PLAYWRIGHT END-TO-END VISUAL CHALLENGE TEST")
    print("Target: Hardware Microkernel + OpenSSH + Playwright Automated UI")
    print("=" * 80)

    cleanup()
    time.sleep(1)

    # 1. Start Hosted Signer on 127.0.0.1:44555 with secret character '1'
    print("[1/6] Launching Humbled Hosted Signer (Microkernel)...")
    signer_proc = subprocess.Popen(
        [str(SIGNER_BIN), "--listen", "127.0.0.1:44555", "--primary", "--secret-char", "1"],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        cwd=str(WORKSPACE_ROOT),
        text=True
    )
    time.sleep(1.2)

    # 2. Start Web Server on strict port 9999
    print("[2/6] Launching Humbled Web2 Server on http://127.0.0.1:9999/...")
    web_proc = subprocess.Popen(
        [sys.executable, str(WEB_SCRIPT), "--port", "9999", "--signer", "127.0.0.1:44555", "--client", "web2"],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        cwd=str(WORKSPACE_ROOT),
        text=True
    )
    time.sleep(1.2)

    # 3. Start Humbled SSH Agent Adapter on named pipe
    print("[3/6] Launching Humbled SSH Agent on //./pipe/humbled-ssh-agent...")
    agent_proc = subprocess.Popen(
        [str(AGENT_BIN), "--signer", "127.0.0.1:44555", "--pipe", r"\\.\pipe\humbled-ssh-agent", "--web-ui", "http://127.0.0.1:9999"],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        cwd=str(WORKSPACE_ROOT),
        text=True
    )
    time.sleep(1.2)

    # Remove stale session file
    session_file = WORKSPACE_ROOT / ".ai" / "humbled_active_session.json"
    if session_file.exists():
        session_file.unlink()

    # 4. Trigger SSH connection via standard OpenSSH client in the background
    print("[4/6] Spawning 'ssh.exe humbled whoami'...")
    ssh_out_path = WORKSPACE_ROOT / ".ai" / "ssh_e2e_out.txt"
    ssh_err_path = WORKSPACE_ROOT / ".ai" / "ssh_e2e_err.txt"
    ssh_out_file = open(ssh_out_path, "w", encoding="utf-8")
    ssh_err_file = open(ssh_err_path, "w", encoding="utf-8")

    ssh_proc = subprocess.Popen(
        ["ssh.exe", "-v", "-o", "ConnectTimeout=35", "humbled", "whoami"],
        stdout=ssh_out_file,
        stderr=ssh_err_file,
        cwd=str(WORKSPACE_ROOT),
        text=True
    )

    # Wait for active session file to be written by the agent
    print("      Waiting for agent to register interactive challenge session (up to 50s)...")
    auth_url = None
    for i in range(250):
        time.sleep(0.2)
        if session_file.exists():
            try:
                data = json.loads(session_file.read_text(encoding="utf-8"))
                auth_url = data.get("auth_url")
                if auth_url:
                    print(f"      [OK] Session detected: {data.get('session_id')}")
                    print(f"      [OK] Authorization URL: {auth_url}")
                    break
            except Exception:
                pass

    if not auth_url:
        print("[FAIL] Agent did not create an active session within timeout.")
        ssh_proc.kill()
        ssh_out_file.close()
        ssh_err_file.close()
        print("--- SSH STDOUT ---")
        print(ssh_out_path.read_text(encoding="utf-8"))
        print("--- SSH STDERR ---")
        print(ssh_err_path.read_text(encoding="utf-8"))
        agent_proc.kill()
        ag_out, _ = agent_proc.communicate(timeout=2)
        print("--- AGENT LOGS ---")
        print(ag_out)
        web_proc.kill()
        wb_out, _ = web_proc.communicate(timeout=2)
        print("--- WEB LOGS ---")
        print(wb_out)
        signer_proc.kill()
        sg_out, _ = signer_proc.communicate(timeout=2)
        print("--- SIGNER LOGS ---")
        print(sg_out)
        sys.exit(1)

    # 5. Launch Playwright to automate the challenge verification in real browser DOM
    print("[5/6] Launching Playwright Chromium to solve visual challenge...")
    with sync_playwright() as p:
        browser = p.chromium.launch(headless=True)
        context = browser.new_context(viewport={"width": 1280, "height": 900})
        page = context.new_page()

        print(f"      Navigating to {auth_url}...")
        page.goto(auth_url, wait_until="networkidle")

        # Capture initial load screenshot
        initial_ss = SCREENSHOT_DIR / "1_initial_challenge_view.png"
        page.screenshot(path=str(initial_ss))
        print(f"      [SCREENSHOT] Saved initial view: {initial_ss}")

        connect_btn = page.locator('button:has-text("Connect & Authorize")')
        if connect_btn.count() > 0:
            connect_btn.first.click()

        # Wait for the challenge grid and pinpoint input
        page.wait_for_selector('input[placeholder="Pinpoint character..."]', timeout=8000)

        for round_idx in range(1, 16):
            print(f"      Locating secret character '1' in matrix (Round {round_idx})...")
            pinpoint_input = page.locator('input[placeholder="Pinpoint character..."]')
            pinpoint_input.fill("1")
            time.sleep(0.4)

            page.wait_for_selector('text="Located in"', timeout=5000)
            located_banner = page.locator('text="Located in"').locator("xpath=..").inner_text()
            print(f"      [DOM MATCH] {located_banner}")

            if round_idx == 1:
                highlight_ss = SCREENSHOT_DIR / "2_pinpoint_highlight.png"
                page.screenshot(path=str(highlight_ss))
                print(f"      [SCREENSHOT] Saved pinpoint highlight: {highlight_ss}")

            banner_text = page.locator('div:has-text("Direction:")').last.inner_text()
            print(f"      [INDICATOR] {banner_text.strip()}")

            target_dir = "Skip"
            for candidate in ("Down", "Right", "Left", "Up", "Skip"):
                if candidate in banner_text:
                    target_dir = candidate
                    break

            print(f"      Clicking hardware direction: {target_dir}...")
            dir_button = page.locator(f'button[aria-label*="Direction {target_dir}"]')
            dir_button.click()
            time.sleep(0.2)

            print("      Submitting authorization to microkernel...")
            submit_btn = page.locator('button:has-text("Authorize Cryptographic Signature")')
            submit_btn.click()

            auth_banner = page.get_by_text("AUTHENTICATION AUTHORIZED")
            for _ in range(30):
                if auth_banner.count() > 0 and auth_banner.first.is_visible():
                    break
                time.sleep(0.15)
            if auth_banner.count() > 0 and auth_banner.first.is_visible():
                break
            pinpoint_input.wait_for(state="visible", timeout=5000)
            pinpoint_input.fill("")

        # Wait for verification
        time.sleep(0.5)
        authorized_ss = SCREENSHOT_DIR / "3_authorized_signature.png"
        page.screenshot(path=str(authorized_ss))
        print(f"      [SCREENSHOT] Saved authorized signature: {authorized_ss}")

        browser.close()

    # 6. Wait for SSH to complete signing and receive remote shell output
    print("[6/6] Waiting for SSH handshake and remote execution output...")
    try:
        ssh_proc.wait(timeout=45)
    except subprocess.TimeoutExpired:
        ssh_proc.kill()
    ssh_out_file.close()
    ssh_err_file.close()
    ssh_out = ssh_out_path.read_text(encoding="utf-8")
    ssh_err = ssh_err_path.read_text(encoding="utf-8")

    print("\n" + "=" * 80)
    print("LIVE REMOTE SSH STDOUT:")
    print("-" * 80)
    print(ssh_out.strip())
    print("=" * 80)

    # Filtered debug logs from SSH
    print("\nOPENSSH AGENT VERBOSE LOGS:")
    print("-" * 80)
    for line in ssh_err.splitlines():
        if any(w in line.lower() for w in ["pipe", "agent", "offering", "server accepts", "authenticated", "whoami"]):
            print("  " + line)
    print("=" * 80)

    # Clean up subprocesses
    agent_proc.terminate()
    web_proc.terminate()
    signer_proc.terminate()

    if ssh_proc.returncode == 0 and "humbled-test" in ssh_out:
        print("\n>>> SUCCESS: PLAYWRIGHT E2E TEST PASSED COMPLETELY! <<<")
        print("The chip Decided. The browser Authorized. The SSH session Logged In.\n")
        return 0
    else:
        print(f"\n>>> FAILED with exit code {ssh_proc.returncode} <<<")
        return 1

if __name__ == "__main__":
    sys.exit(main())
