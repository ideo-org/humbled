# Humbled Threat Model & Security Policy

## 1. Security Goals & Guarantees
- **Private Key Non-Exportability:** The private key material is generated within the isolated signing service and retained strictly in its internal memory. No API, protocol opcode, or debug command exists to export or dump the private key.
- **Minimal Attack Surface:** The signing service exposes only 6 opcodes (`Ping`, `GetVersion`, `GetCapabilities`, `GenerateEphemeralIdentity`, `GetPublicKey`, `Sign`).
- **Constant-Time Execution:** Ed25519 signing operations are implemented using `ed25519-dalek` with constant-time field arithmetic and deterministic nonces (RFC 8032), mitigating timing attacks.
- **Fail-Closed Design:** In any failure condition (service down, invalid payload, mismatching key, corrupted wire message), the adapter returns `SSH_AGENT_FAILURE` and the SSH client denies access. Password fallback is explicitly disabled.

## 2. Non-Claims & Hosted Limitations (Explicit Scope Boundaries)
> **IMPORTANT:** This repository implements a Proof of Concept executing in software on a Windows Server 2022 virtual machine.
>
> 1. **No Hardware Tamper Resistance in Hosted Mode:** In hosted execution, the microkernel and signing service run as user-mode processes on the host OS. A host with root/administrator access or kernel-level malware could inspect process memory. **Physical hardware isolation and tamper resistance are properties of physical silicon (Baochip Dabao/Betrusted), NOT this hosted software simulation.**
> 2. **Automatic Signing Banner:** The PoC operates in development mode with automatic challenge signing (no physical touch or biometric gate is present in software simulation). All outputs are prefixed with:
>    `DEVELOPMENT MODE — AUTOMATIC SIGNING — EPHEMERAL TEST IDENTITY`

## 3. Logging & Audit Policy
- **Strictly Prohibited:**
  - Logging of raw private key bytes or seed material.
  - Logging of CSPRNG internal state.
  - Process memory dumps or heap traces.
  - Raw challenge payload bytes in production mode.
- **Permitted Logs:**
  - Request IDs and operation sequence numbers.
  - Status codes and error descriptions.
  - Public-key SHA256 fingerprints.
  - Connection lifecycle events (connect, disconnect, durations).
