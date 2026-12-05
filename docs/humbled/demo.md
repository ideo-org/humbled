# Humbled Interactive Demo & Reproduction Runbook

For interactive browser evaluation without physical hardware, connect via **Browser Enclave Emulator (WASM)** inside [`https://app.humbled.ideomind.org`](https://app.humbled.ideomind.org) (powered by `crates/wasm-enclave`), or run `humbled-agent ble-sign` with an ESP32 BLE bridge.

---

## 1. Prerequisites Check

Verify your local environment with the Doctor script:

```powershell
.\tools\windows\doctor.ps1
```
Expected summary:
```text
DOCTOR SUMMARY: ALL CHECKS PASSED (17/17)
```

---

## 2. Automated Verification Suites

Run all workspace suites cleanly via `just`, `task`, or PowerShell:

```powershell
# Full Rust workspace (120 unit, protocol, integration, and acceptance tests)
cargo test --workspace

# Master PRD v0.7 verification suite (Rust + native OpenSSH pipe + attack simulation)
.\tools\windows\test-v07.ps1

# Self-contained cross-platform Playwright + Stock OpenSSH + TOTP + Dabao E2E
python tests/e2e/test_ci_fullstack_e2e.py

# Simulated ESP32 BLE GATT bridge & HMBL relay verification
python tests/e2e/test_ci_esp32_bridge.py

# Client contract & HMBL v1 binary framing validation
python tests/client-contract/test_contract.py
```

---

## 3. Manual Interactive Demo (Step-by-Step)

### Step 1: Clean Environment
```powershell
.\tools\windows\cleanup.ps1
```

### Step 2: Start Humbled v0.7 Stack
In PowerShell Terminal 1:
```powershell
.\tools\windows\start-humbled.ps1 -Primary -SecretChar 1
```
This automatically launches:
- `humbled-signer.exe` on `tcp://127.0.0.1:44555` (challenge-gated, secret character `'1'`).
- `apps/web/server.py` on `http://127.0.0.1:9999/` serving `apps/web2/build`.
- `humbled-agent.exe` on `\\.\pipe\humbled-ssh-agent` (locking down `~/.humbled/keys` ACLs).
- Your default web browser opened directly to `http://127.0.0.1:9999/`.

### Step 3: Verify OpenSSH Agent Enumeration
In PowerShell Terminal 2:
```powershell
$env:SSH_AUTH_SOCK = "\\.\pipe\humbled-ssh-agent"
ssh-add.exe -l
```

### Step 4: Configure `~/.ssh/config` (Option A or Fallback)
```ssh-config
Host humbled
    HostName 34.11.170.5
    User humbled-test
    IdentityAgent //./pipe/humbled-ssh-agent
    IdentityFile ~/.humbled/keys/demo.pub
    IdentitiesOnly yes
```
> If `IdentityFile` and `IdentitiesOnly` are omitted, `humbled-agent` automatically places your user-selected default key at index `0` so stock OpenSSH authenticates smoothly as fallback.

### Step 5: Connect with Stock OpenSSH & Complete Visual Challenge
```powershell
ssh humbled whoami
```
1. The browser opens automatically at `http://127.0.0.1:9999/?session=sess-xxxxxxxx`.
2. Locate your secret character (`'1'`) across the 4 quadrant color buckets:
   - **Yellow** $\rightarrow$ **Up (`U`)**
   - **Green** $\rightarrow$ **Down (`D`)**
   - **Blue** $\rightarrow$ **Right (`R`)**
   - **Red** $\rightarrow$ **Left (`L`)**
3. Click the matching direction and submit **Authorize Cryptographic Signature** (hotkeys `W/A/S/D` or arrows + `Enter` also supported; base timeout is `60s * rounds`).
4. The microkernel releases the single-use Ed25519 signature and your SSH terminal prints `humbled-test`.

### Step 6: Negative Verification
Click an intentionally incorrect direction. The UI immediately displays `AUTHENTICATION REFUSED`, the microkernel denies signing, and OpenSSH exits fail-closed with `Permission denied (publickey)`.
