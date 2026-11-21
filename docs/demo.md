# Humbled v0.2 Interactive Demo & Runbook

This guide details the step-by-step procedures for running and verifying the **Humbled v0.2** Proof of Concept with visual challenge authorization.

---

## 1. Prerequisites Check

Verify your local environment with the Doctor script:

```powershell
.\tools\windows\doctor.ps1
```
Expected output:
```
DOCTOR SUMMARY: ALL CHECKS PASSED (16/16)
```

---

## 2. Automated Master Verification Suite

Run the complete automated verification suite (18 Rust acceptance tests + 4 live OpenSSH client tests):

```powershell
.\tools\windows\test-v02.ps1
```

This master script verifies:
1. **18/18 Rust Protocol & Security Invariants:** Concurrency control, replay prevention, payload mismatch rejection, cancellation, expiration, error resilience.
2. **4/4 Live Native OpenSSH Client Tests:**
   - Test 1: Real SSH login on loopback with correct visual challenge response (**PASS**).
   - Test 2: Negative test with incorrect challenge response (**REJECTED**).
   - Test 3: Negative test with user cancellation (**REJECTED**).
   - Test 4: Real SSH login over the public internet to remote cloud server `humbled-test@34.11.170.5` (**PASS**).

---

## 3. Manual Interactive Demo (Step-by-Step)

To experience the interactive visual challenge interface in your web browser:

### Step 1: Clean Environment
```powershell
.\tools\windows\cleanup.ps1
```

### Step 2: Start Humbled Services in Challenge-Gated Mode
In PowerShell Terminal 1, run the startup script:

```powershell
.\tools\windows\start-humbled.ps1 -Mode Dabao -Port 44555 -SecretChar K
```

This starts:
- `humbled-signer.exe` on `127.0.0.1:44555` with secret character `'K'`.
- `apps/web/server.py` on `127.0.0.1:44556` serving the visual challenge Web UI.
- `humbled-agent.exe` attached to named pipe `\\.\pipe\humbled-ssh-agent`.

### Step 3: Configure OpenSSH Client
In PowerShell Terminal 2, point your OpenSSH client to the Humbled agent named pipe:

```powershell
$env:SSH_AUTH_SOCK = "\\.\pipe\humbled-ssh-agent"
ssh-add.exe -l
```
Expected output:
```
256 SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U dabao@humbled-chip (ED25519)
```

### Step 4: Initiate SSH Connection
Connect to the remote cloud server or local test SSH server:

```powershell
ssh -o StrictHostKeyChecking=no humbled-test@34.11.170.5
```

### Step 5: Visual Challenge in Browser
1. Your default web browser will automatically open:
   `http://127.0.0.1:44556/?session=sess-xxxxxxxx`
2. You will see a 64-character grid organized into 4 color buckets: **Red**, **Green**, **Blue**, and **Yellow**.
3. Locate your secret character (`'K'`) on the grid:
   - If `'K'` is in the **Red** bucket $\rightarrow$ Click **Up (U)**
   - If `'K'` is in the **Green** bucket $\rightarrow$ Click **Down (D)**
   - If `'K'` is in the **Blue** bucket $\rightarrow$ Click **Left (L)**
   - If `'K'` is in the **Yellow** bucket $\rightarrow$ Click **Right (R)**
4. As soon as you click the button:
   - The Web UI sends `POST /api/response`.
   - The signer validates the answer and authorizes the session.
   - `humbled-agent` completes the cryptographic signature.
   - The SSH terminal logs you in immediately:
     ```
     humbled-test@point-llm:~$ whoami
     humbled-test
     ```

### Step 6: Negative Verification
Try repeating the login and clicking an intentionally incorrect direction. Notice that:
1. The Web UI displays an alert: `Authorization denied: Incorrect challenge response`.
2. The SSH terminal immediately closes with:
   `sign_and_send_pubkey: signing failed for ED25519 "dabao@humbled-chip" from agent: agent refused operation`
   `Permission denied (publickey).`
