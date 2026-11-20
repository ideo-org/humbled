# Xous Hosted Development & Signing Service (Phase 2 & 3)

## 1. Upstream Pinned Baseline
- **Repository:** `https://github.com/betrusted-io/xous-core.git`
- **Pinned Commit:** `31fbe2306db5bc2df737b12369e350f1a1eec58b`
- **Kernel Version:** 0.9.38
- **Xous System Call Crate:** 0.9.71

## 2. Hosted Kernel Architecture on Windows
In hosted mode on Windows Server 2022:
- The Xous kernel executes as a native Windows process (`xous-kernel.exe`).
- The kernel creates a loopback TCP server (`127.0.0.1:<port>`), allocates an authentication process key (16 bytes), sets `XOUS_SERVER` and `XOUS_PROCESS_KEY`, and spawns child server processes.
- All system calls (`create_server`, `connect`, `send_message`, `receive_message`) are serialized into 9-word IPC packets over TCP streams connected to the kernel.

## 3. Humbled Signer Service (`services/signer`)
The Humbled Signer service implements the core cryptographic service:
- **Key Generation:** Generates an ephemeral Ed25519 keypair on demand using `OsRng` via `ed25519-dalek`.
- **Key Retention:** The private key is retained exclusively in the service's memory space and is never written to disk, never logged, and never transmitted across IPC or network boundaries.
- **Signing Operation:** Accepts arbitrary payload challenges, computes a constant-time Ed25519 signature, and returns the 64-byte raw signature along with the OpenSSH wire format signature blob (`string "ssh-ed25519" || string signature`).
- **Policy Enforcement:** Rejects any request to export the private key with `SignerError::NotPermitted`.

## 4. Host-to-Xous Bridge (`integration/xous`)
External applications running on the host (such as the SSH agent adapter or test harnesses) cannot directly issue Xous kernel syscalls without a bridge.
- The `humbled-xous-bridge` provides both a library (`HumbledClient`) and a standalone CLI tool.
- Host applications connect over loopback TCP (`127.0.0.1:44555`) using the Humbled wire protocol (`HMBL` v1).
- The bridge delivers requests to the signer service, awaits responses, and returns the strongly-typed replies to the host client.

## 5. Verification
Run the automated verification script:
```powershell
.\tools\windows\test-xous.ps1
```
This tests:
1. Ping / Pong sequence matching.
2. Metadata and capabilities discovery.
3. Cryptographic signing and independent signature verification.
