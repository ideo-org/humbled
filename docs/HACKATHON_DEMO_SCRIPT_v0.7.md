# Humbled v0.7 — Hackathon Demonstration Script
**Theme: "Ordinary SSH. Visible Hardware Security."**

---

## Executive Overview for Judges
Humbled brings sovereign, silicon-level hardware security to developer workflows without requiring customized client binaries, wrapped commands, or friction. To the developer and their terminal, Humbled looks and behaves like ordinary OpenSSH (`ssh`, `git`, `ssh-add`). Under the hood, private keys never leave the Dabao hardware secure enclave, every signature requires interactive zero-knowledge owner verification (visual 1P challenge augmented with TOTP), and the live hardware console makes silicon defense transparent and verifiable.

---

## Demonstration Setup (Pre-Show Check)

### 1. Environment Verification
Run the master acceptance verification suite to confirm all 5 milestones pass 100% green:
```powershell
.\tools\windows\test-v07.ps1
```
*Expected Output:* `ALL HUMBLED v0.7 ACCEPTANCE SUITES PASSED (100% GREEN)!`

### 2. Service Launch
In PowerShell Terminal 1, start the complete Humbled v0.7 stack (it opens the browser automatically):
```powershell
.\tools\windows\start-humbled.ps1 -Primary -SecretChar 1
```
This initializes:
- **Dabao Enclave / Signer Microkernel:** `127.0.0.1:44555`
- **Web UI & Diagnostics Relay:** `http://127.0.0.1:9999`
- **Native OpenSSH Agent Pipe:** `\\.\pipe\humbled-ssh-agent`

Open `http://127.0.0.1:9999` in your browser to view the **Live Hardware Console**.

---

## Act 1: Familiar Entry Point (Zero Wrapper Binary)

**Goal:** Prove that stock OpenSSH works with zero wrapper binaries or shell alias tricks.

### Step 1: OpenSSH Configuration
Show the OpenSSH configuration in `~/.ssh/config` (Option A pinned key, or omit `IdentityFile` to use automatic active-key index-0 fallback):
```ssh-config
Host humbled-demo
    HostName 127.0.0.1
    Port 22235
    User testuser
    IdentityAgent //./pipe/humbled-ssh-agent
    IdentityFile ~/.humbled/keys/demo.pub
    IdentitiesOnly yes
    StrictHostKeyChecking no
```
> **Speaker Note:** *"Notice there are no wrapper binaries. No special CLI tool, no alias, no intercepted system calls. It is standard OpenSSH configured with a standard `IdentityAgent` named pipe."*

### Step 2: Enumerate Identities
In PowerShell Terminal 2, run the stock Windows OpenSSH agent query:
```powershell
C:\Windows\System32\OpenSSH\ssh-add.exe -l
```
*Expected Terminal Output:*
```
256 SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U dabao@humbled-chip (ED25519)
```
> **Speaker Note:** *"Stock `ssh-add.exe` queries our agent over the named pipe and enumerates the Dabao on-chip key. The key comment clearly identifies its provenance: `dabao@humbled-chip`."*

---

## Act 2: Visible Security Workflow (Interactive 1P + TOTP Challenge)

**Goal:** Demonstrate user-present authorization and live hardware telemetry correlation.

### Step 1: Initiate Stock SSH Login
In PowerShell Terminal 2, initiate SSH connection:
```powershell
ssh -o "IdentityAgent=\\.\pipe\humbled-ssh-agent" -p 22235 testuser@127.0.0.1
```
The terminal pauses, waiting for hardware authorization.

### Step 2: Live Hardware Console Observation
Switch to the browser tab auto-launched at `http://127.0.0.1:9999`:
1. The **Active Challenge Modal** appears immediately, displaying the correlation ID (e.g. `req-a7b923cd`).
2. Point out the **Correlated Event Timeline**:
   - `[APPLICATION EVENT]`: OpenSSH request received over pipe, challenge generated.
   - `[SIMULATED HARDWARE EVENT]`: Dabao RRAM key slot accessed (`Slot #0: Primary Host Key`).
   - `[SIMULATED HARDWARE EVENT]`: TRNG entropy collected for nonce generation.

### Step 3: Complete Owner Challenge
- Locate secret character (`'1'`) on the dynamic 64-character color grid.
- Submit the corresponding direction (**Up=Yellow / Down=Green / Right=Blue / Left=Red**).
- Automated TOTP validation completes concurrently in the microkernel.

### Step 4: Login Success
- The terminal immediately completes authentication:
  ```
  HUMBLED_SSH_AUTH_SUCCESS: Authenticated via hosted Xous signer!
  ```
- In the Web2 timeline, show:
  - `[SIMULATED HARDWARE EVENT]`: Monotonic counter incremented (OWC #1 $\to$ #2).
  - `[APPLICATION EVENT]`: Ed25519 signature returned to OpenSSH client.

---

## Act 3: Controls Have Consequences (Adversarial Silicon Demonstrations)

**Goal:** Show that security invariants are enforced by the microkernel, not assumed.

Switch to the **Attack & Diagnostics Console** tab in the Web2 UI (`http://127.0.0.1:9999` $\to$ **Attack & Diagnostics**).

### Scenario 1: Replay Attack Rejection
1. Click **"Execute Replay Test"**.
2. An attacker captures a previously authorized response and attempts to submit it to authenticate a new session.
3. *Result:* The microkernel rejects the request with `REPLAY_REJECTED`.
4. Point out the red audit event in the timeline: **`[SIMULATED HARDWARE EVENT] Replay attempt blocked by microkernel session tracker.`**

### Scenario 2: Rollback Counter Protection
1. Click **"Test Monotonic Rollback"**.
2. An attacker restores a previous flash backup with an older counter value to revive expired authorizations.
3. *Result:* Dabao hardware monotonic one-way counter (OWC) refuses to decrement:
   ```json
   { "status": "Rejected", "reason": "Hardware OWC strictly monotonic. Cannot decrement from 2 to 1." }
   ```
4. Point out the timeline audit entry: **`[SIMULATED HARDWARE EVENT] Rollback rejected: Monotonic counter invariant violated.`**

---

## Act 4: Tamper Response & Enclave Recovery

**Goal:** Demonstrate active physical defense (key zeroization) and recovery.

### Scenario 1: Active Mesh / Voltage Glitch Tamper Injection
1. In the Attack Console, click **"Simulate Physical Tamper Breach"**.
2. *Hardware Reaction:*
   - Active mesh sensor triggers tamper latch.
   - Hardware zeroizes active key memory (`Key slot cleared`).
   - Tamper flag is latched in persistent hardware register.
3. Point out the **Hardware Status Card**:
   - `Enclave State:` **TAMPER DETECTED (LOCKED)**
   - `Active Key Slot:` **ZEROIZED (0x0000...)**

### Scenario 2: Post-Tamper Fail-Closed Verification
1. Try running an OpenSSH login or click **"Attempt Post-Tamper Sign"**:
   ```powershell
   ssh -o "IdentityAgent=\\.\pipe\humbled-ssh-agent" -p 22235 testuser@127.0.0.1
   ```
2. *Result:* Immediate rejection with error: `Enclave tampered. Hardware operations permanently disabled.`
3. No signature can be produced under any condition.

### Scenario 3: Enclave Reset & Reprovisioning
1. Click **"Reset & Reprovision Enclave"**.
2. Enter the authorized recovery token or confirm reset.
3. The enclave clears the tamper latch, reprovisions factory keys from secure root-of-trust, and restores the monotonic baseline.
4. *Result:* Hardware status returns to **HEALTHY (ACTIVE)**. The system is ready for normal operation.

---

## Concluding Statement: Simulation vs. Hardware Reality

| Feature | Hackathon Demonstration State | Physical Silicon Architecture |
| :--- | :--- | :--- |
| **Enclave Execution** | Hosted Xous Microkernel in Rust process | Dabao Secure Enclave (RISC-V / Xous OS) |
| **Key Storage** | Enclave-isolated RAM memory structure | Dabao On-Chip RRAM Secure Key Storage |
| **Monotonic Counter** | In-memory atomic monotonic counter | Physical Dabao One-Way Counter (OWC) |
| **Tamper Mesh** | Software-injected fault event | Physical active top-layer shield mesh |
| **SSH Client** | **100% Stock OpenSSH (`ssh.exe`, OpenBSD `ssh`)** | **100% Stock OpenSSH (`ssh.exe`, OpenBSD `ssh`)** |
| **Authorization Flow** | **100% Production Visual + TOTP Microkernel** | **100% Production Visual + TOTP Microkernel** |

> **Closing Line:** *"With Humbled v0.7, developers get standard, frictionless OpenSSH tooling today, backed by visible, uncompromised hardware security tomorrow."*
