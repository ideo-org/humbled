# SSH Integration & Test Setup (Phase 4 & 5)

## 1. Overview
Humbled integrates directly with the native Windows OpenSSH client (`C:\Windows\System32\OpenSSH\ssh.exe` and `ssh-add.exe`).
The integration is mediated by `humbled-agent.exe`, an SSH-agent adapter listening on a Windows Named Pipe.

## 2. SSH-Agent Protocol Mapping
The agent adapter speaks the standard OpenSSH agent wire protocol:
- **`SSH_AGENTC_REQUEST_IDENTITIES` (11):**
  - Queried by `ssh-add.exe -l` or during the initiation of an SSH login.
  - Returns `SSH_AGENT_IDENTITIES_ANSWER` (12) containing the wire-encoded public key blob and identity comment.
- **`SSH_AGENTC_SIGN_REQUEST` (13):**
  - Sent by `ssh.exe` when authenticating against an SSH server.
  - Contains the public key, the challenge payload sent by the SSH server, and signing flags.
  - The adapter forwards the challenge to the Humbled signer service over the bridge.
  - Returns `SSH_AGENT_SIGN_RESPONSE` (14) with the OpenSSH signature blob.
- **Error Handling:** Any unsupported opcode or signer error returns `SSH_AGENT_FAILURE` (5).

## 3. End-to-End Test Suite Execution
To verify the complete End-to-End authentication flow against a live SSH server:

```powershell
.\tools\windows\test-ssh.ps1
```

The script executes 3 mandatory acceptance tests:
1. **Success Test:**
   - Starts hosted signer, generates ephemeral Ed25519 identity.
   - Starts agent adapter on `\\.\pipe\humbled-ssh-e2e-suite`.
   - Starts test SSH server configured with the hosted signer's public key in `authorized_keys`.
   - Runs `ssh.exe` with `SSH_AUTH_SOCK` set to the pipe.
   - Asserts successful authentication and output of `HUMBLED_SSH_AUTH_SUCCESS`.
2. **Failure Test 1 (Signer Down):**
   - Kills the hosted signer process while the agent and SSH server remain active.
   - Runs `ssh.exe` again.
   - Asserts authentication fails with `Permission denied (publickey)` and NO password prompt appears.
3. **Failure Test 2 (Wrong Key):**
   - Restarts signer with a fresh identity, but leaves a different key in `authorized_keys`.
   - Runs `ssh.exe` again.
   - Asserts authentication fails with `Permission denied (publickey)` and NO password prompt appears.

## 4. Manual Interactive Session
To use Humbled with your shell:
1. Run `.\tools\windows\start-humbled.ps1`.
2. In PowerShell, set:
   ```powershell
   $env:SSH_AUTH_SOCK = "\\.\pipe\humbled-ssh-agent"
   ```
3. List available keys:
   ```powershell
   ssh-add.exe -l
   ```
4. Authenticate to any SSH server containing the printed `authorized_keys` line:
   ```powershell
   ssh.exe user@hostname
   ```
