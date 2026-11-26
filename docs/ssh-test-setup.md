# SSH Integration & Test Setup (v0.7)

## 1. Overview
Humbled integrates directly with stock, unmodified OpenSSH clients (`ssh.exe` / `ssh-add.exe` on Windows; OpenSSH `ssh` / `ssh-add` on macOS and Linux) via `humbled-agent`:
- **Windows:** Named Pipe `\\.\pipe\humbled-ssh-agent`
- **macOS / Linux:** Unix domain socket `/tmp/humbled-ssh-agent.sock` (override via `--socket`)

## 2. SSH-Agent Protocol Mapping & Hardening
The agent adapter speaks the standard OpenSSH agent wire protocol:
- **`SSH_AGENTC_REQUEST_IDENTITIES` (11):**
  - Queried by `ssh-add -l` or during the initiation of an SSH login.
  - Returns `SSH_AGENT_IDENTITIES_ANSWER` (12) with the active enclave key prioritized at index `0` as fallback when `IdentityFile` is omitted.
- **`SSH_AGENTC_SIGN_REQUEST` (13):**
  - Serializes requests through `signing_lock`, forwards challenge digests to `humbled-signer` (`127.0.0.1:44555`), auto-opens `http://127.0.0.1:9999/?session=...`, and awaits interactive authorization before returning `SSH_AGENT_SIGN_RESPONSE` (14).
- **Hardened Rejection Policy:** Unsupported key-mutation/lock opcodes (`17`–`27`), unsupported flags, packets `> 256 KB`, or refused challenges fail closed with `SSH_AGENT_FAILURE` (`5`).

## 3. Automated End-to-End Suites
```powershell
# Cross-platform full-stack live E2E (OpenSSH + TOTP + Headless Playwright + Dabao Telemetry)
python tests/e2e/test_ci_fullstack_e2e.py

# Windows Phase 5 SSH adapter regression tests
.\tools\windows\test-ssh.ps1
```

## 4. Client Config (Option A + Fallback)
```ssh-config
Host humbled-target
    HostName <host-or-ip>
    User <ssh-user>
    IdentityAgent //./pipe/humbled-ssh-agent
    IdentityFile ~/.humbled/keys/demo.pub
    IdentitiesOnly yes
```
On Windows, `humbled-agent` enforces owner-only NTFS ACLs (`icacls`) on `~/.humbled/keys/` so OpenSSH never rejects `IdentityFile` with `UNPROTECTED PRIVATE KEY FILE`.
