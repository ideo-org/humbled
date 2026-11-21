# Humbled Step-by-Step Demonstration Runbook

This guide describes how to reproduce and verify the Humbled Proof of Concept end-to-end on Windows Server 2022.

---

## Prerequisites
Ensure PowerShell is open in the workspace root (`N:\hack\humbled`).

---

## Step 1: Environment Health Check
Verify that all compilers, runtimes, containers, and tools are in working order:

```powershell
.\tools\windows\doctor.ps1
```
**Expected Outcome:** `DOCTOR SUMMARY: ALL CHECKS PASSED (16/16)`

---

## Step 2: Bootstrap Dependencies & Build
Set up upstreams, verify containers, and compile all binaries:

```powershell
.\tools\windows\bootstrap.ps1
```
**Expected Outcome:** Upstreams checked out at pinned commits, cargo workspace compiled, all unit tests passed.

---

## Step 3: Phase 1 — BIO Simulation Verification
Run the Baochip BIO simulator smoke test and blink firmware simulation:

```powershell
.\tools\windows\test-bio.ps1
```
**Expected Outcome:**
- `sfr_cfginfo @0x04 = 0x10000408 -> PASS`
- `gpio_out[21]: 0 -> 1 -> 0`
- Waveform artifacts verified: [tools/simulator/smoke-trace.fst](file:///N:/hack/humbled/tools/simulator/smoke-trace.fst) and [tools/simulator/blink-trace.fst](file:///N:/hack/humbled/tools/simulator/blink-trace.fst).

---

## Step 4: Phase 2 & 3 — Xous Hosted Signer & Bridge
Verify the hosted signer service, Ping request-reply, and Ed25519 cryptographic signing:

```powershell
.\tools\windows\test-xous.ps1
```
**Expected Outcome:**
- `[PASS] Pong received with matching sequence payload: HUMBLED-PING-SEQUENCE-42`
- `[PASS] Independent signature verification SUCCEEDED!`

---

## Step 5: Phase 4 & 5 — End-to-End SSH Authentication
Execute the complete End-to-End SSH test suite using the Windows OpenSSH client:

```powershell
.\tools\windows\test-ssh.ps1
```
**Expected Outcome:**
- `[PASS] TEST 1 SUCCEEDED: Real SSH authentication succeeded via hosted Xous signer!`
- `[PASS] TEST 2 SUCCEEDED: Authentication correctly rejected when signer is stopped (No password fallback)!`
- `[PASS] TEST 3 SUCCEEDED: Authentication correctly rejected for wrong key (No password fallback)!`
- `ALL PHASE 5 TESTS PASSED SUCCESSFULLY!`

---

## Step 6: Interactive Agent Session (Ephemeral, Dabao Static, or Existing Key)
Start the Humbled stack for interactive shell use:

### Option A: Standard Ephemeral Key (Generates fresh key on start)
```powershell
.\tools\windows\start-humbled.ps1
```

### Option B: Hardcoded Dabao Static Key (Deterministic for testing & server whitelisting)
```powershell
.\tools\windows\start-humbled.ps1 -Dabao
```
*Public key:* `ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJVI2NsM3IAoEPnAmnl741iHmVxw8D1Dssn5Q8w57aTm humbled-hosted@xous`
*Fingerprint:* `SHA256:gfG5ozXA3gHT0teJdf+p/+KHvh6DO3Xr1o0p18tZvkk`

### Option C: Existing User Key (Loads from `~/.ssh/id_ed25519`)
```powershell
.\tools\windows\start-humbled.ps1 -Existing
```

In any open shell window:
```powershell
$env:SSH_AUTH_SOCK = "\\.\pipe\humbled-ssh-agent"
ssh-add.exe -l
```
You will see the identity listed directly from the hosted microkernel/service without the private key ever touching the SSH client.

---

## Step 7: Live Remote Linux VM Verification (point-llm)
Verify real SSH public key authentication over the public internet to an unprivileged non-sudo user on `point-llm` (`34.11.170.5`):

```powershell
.\tools\windows\verify-remote-point-llm.ps1
```

**Expected Outcome:**
- `256 SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U dabao@humbled-chip (ED25519)`
- `[req:2] Opcode: Sign -> Status: Ok`
- `REMOTE_DABAO_CHIP_AUTH_VERIFIED`
- `uid=1029(humbled-test) gid=1030(humbled-test)`
- `CONFIRMED: sudo rejected (non-privileged user)`
- `[PASS] REMOTE SSH AUTHENTICATION SUCCEEDED TO POINT-LLM VIA DABAO CHIP KEY!`

This demonstrates that the chip signs the remote challenge in-memory, without exposing the primary Linux user on `point-llm`.

---

## Step 8: Clean Up
When finished, stop all background processes:

```powershell
.\tools\windows\cleanup.ps1
```
