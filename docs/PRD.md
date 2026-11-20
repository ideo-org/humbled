# Humbled Proof of Concept — Product Requirements Document (PRD v0.1)

> **Document Status:** Reference Copy & Full Transcription  
> **Source:** `docs/humbled-prd-v0.1.pdf`  
> **Version:** 0.1  
> **Tagline:** *"Your laptop can ask. The chip decides."*  

---

## 1. Executive Summary

Humbled is a hardware-enforced SSH authentication device. The host laptop never possesses, sees, or exports the SSH private key; it only transmits an authentication challenge and receives a cryptographic signature produced by an on-chip signing service running inside a microkernel.

This Proof of Concept (PoC) delivers a software-only, fully reproducible demonstration of the core architecture on Windows Server 2022. It establishes:
1. Verification of upstream Baochip BIO simulation tools.
2. Hosted execution of the Xous microkernel on Windows.
3. An on-chip signing service retaining an Ed25519 private key in memory.
4. An SSH-agent adapter integrating with Windows OpenSSH client (`ssh.exe`).
5. Real end-to-end SSH authentication against an SSH server.

---

## 2. Problem Statement

Modern developer credentials (SSH keys) are vulnerable to exfiltration from host compromise, malware, and rogue scripts. Hardware security keys exist, but typically require manual physical touch, lack verifiable open microkernel separation, and do not integrate directly into microkernel-managed hardware enclaves.

---

## 3. Product Vision & Tagline

> **"Your laptop can ask. The chip decides."**

The host laptop asks for authentication via standard SSH protocols; the microkernel enclave decides whether to sign, performs the signature using retained key material, and never exposes the secret key across the boundary.

---

## 4. Scope & Boundaries

### In Scope
- Windows Server 2022 Datacenter execution environment.
- Upstream `bio-sim` verification (APB smoke test, GPIO blink firmware simulation, waveform generation).
- Upstream `xous-core` hosted mode execution.
- Humbled wire framing protocol (`HMBL` v1).
- Ephemeral Ed25519 identity generation inside signer service.
- OpenSSH wire format public key export and authorized_keys line generation.
- Windows Named Pipe and loopback TCP SSH-agent adapter (`humbled-agent`).
- End-to-end SSH authentication using Windows `ssh.exe`.
- Negative security verification (signer down, wrong key, export private key rejected).

### Out of Scope (Non-Claims)
- No physical silicon or hardware board is required for this PoC.
- No hardware tamper resistance or physical key protection claims are made for hosted software execution.
- Development mode automatic signing banner is clearly displayed.

---

## 5. Development Phases & Acceptance Gates

### Phase 0: Environment Discovery
- Inspect OS, toolchains, container environment, Windows OpenSSH.
- Pin upstream repository URLs and commit SHAs in `tools/upstreams.lock`.

### Phase 1: Upstream Simulator Bring-up
- Run unmodified official `bio-sim` smoke test container.
- Build and run upstream firmware example (`blink`).
- Extract and preserve waveforms (`smoke-trace.fst`, `blink-trace.fst`).

### Phase 2: Xous Hosted Bring-up & Minimal Service
- Build Xous hosted binaries on Windows Server 2022.
- Implement minimal request/reply service (Ping/Pong with sequence number).
- Implement host-to-Xous bridge.

### Phase 3: Hosted Signing & Key Management
- Select algorithm (`ssh-ed25519`).
- Generate ephemeral identity inside signer.
- Export public key and authorized_keys line.
- Sign arbitrary payload challenges.
- Negative test: reject private key export (`STATUS_NOT_PERMITTED`).

### Phase 4: SSH-Agent Adapter Integration
- Windows Named Pipe adapter compatible with Windows OpenSSH (`ssh-add.exe`, `ssh.exe`).
- `--mock` mode for standalone testing.
- Backend routing to hosted signer service over loopback TCP.

### Phase 5: End-to-End SSH PoC
- Real SSH authentication against SSH test server with signatures from hosted signer.
- Negative test 1: failure when signer stopped, no password fallback.
- Negative test 2: failure when wrong key presented, no password fallback.

### Phase 6: Release & Reproducibility
- PowerShell developer entry points: `doctor.ps1`, `bootstrap.ps1`, `test-bio.ps1`, `test-xous.ps1`, `start-humbled.ps1`, `test-ssh.ps1`, `cleanup.ps1`.
- Complete documentation suite.
