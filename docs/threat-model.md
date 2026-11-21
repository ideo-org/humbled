# Humbled Threat Model & Security Policy (v0.2)

## 1. Security Goals & Guarantees

- **Private Key Non-Exportability:** The private key material is generated within the isolated signing service and retained strictly in its internal memory. No API, protocol opcode, or debug command exists to export or dump the private key.
- **Out-of-Band User Authorization (v0.2):** Signatures cannot be triggered autonomously by host software, background scripts, or rogue SSH requests. Each signing operation must be preceded by a single-use visual challenge verified by human user interaction.
- **Minimal Attack Surface:** The signing service exposes only 11 strongly-typed binary wire opcodes, each strictly validated against bounds and state invariants.
- **Replay Resistance:** Authorized sessions are burned synchronously and atomically inside the signature generation lock. Reusing a session ID fails with `SignerError::AuthorizationConsumed`.
- **Payload Integrity Binding:** The visual challenge explicitly binds the SHA256 digest of the SSH authentication payload. If the host attempts to substitute a different payload after obtaining authorization, the signer rejects the request with `SignerError::PayloadMismatch`.
- **Zero Knowledge in Transit:** The visual challenge data delivered over HTTP contains only the randomized 64-character grid, color groups, digest, and key fingerprint. Neither the user's secret character nor the expected answer is ever revealed over the wire.
- **Constant-Time Execution:** Ed25519 signing operations are implemented using `ed25519-dalek` with constant-time field arithmetic and deterministic nonces (RFC 8032), mitigating timing side-channels.
- **Fail-Closed Design:** In any failure condition (wrong challenge response, expired session, cancellation, backend down, corrupted packet), the adapter returns `SSH_AGENT_FAILURE` and the SSH client denies access. Password fallback is explicitly disabled.

---

## 2. Threat Analysis & Mitigations (v0.2)

| Threat | Attacker Capability | Mitigation in Humbled v0.2 |
|---|---|---|
| **Host Malware Requesting Signatures** | Malicious script or background process connects to `\\.\pipe\humbled-ssh-agent` | Request is blocked in `Challenging` state. Signer will not release signature until the human user visually locates their secret character in the browser and inputs the correct direction. |
| **Challenge Sniffing on Loopback** | Malware inspects HTTP traffic on `127.0.0.1:44556` | Challenge payload contains 64 unique characters partitioned into 4 color buckets. Attacker cannot determine which direction corresponds to the user's secret character without knowing the secret. |
| **Payload Substitution Attack** | Attacker initiates challenge with benign payload $P_1$, tricks user into approving, then submits malicious payload $P_2$ for signing | Signer checks `Sha256(data) == session.payload_digest`. Signing fails with `SignerError::PayloadMismatch`. |
| **Session Replay Attack** | Attacker intercepts valid `session_id` and attempts to produce a second signature | Signer atomically marks session `Completed` during first signature issuance. Second attempt fails with `SignerError::AuthorizationConsumed`. |
| **Brute-Force Direction Guessing** | Attacker randomly submits direction codes | Random guess probability is $\frac{1}{4}$ (25%) or $\frac{1}{5}$ (20% with skip). Any wrong submission immediately transitions session to `Failed`, terminating the request and preventing subsequent guesses. |
| **Session Squatting / Exhaustion** | Attacker creates pending sessions to block legitimate signing | Signer enforces strict single-session concurrency (`SignerError::Busy`) with a 60-second expiry timeout. |

---

## 3. Scope Boundaries & Hosted Mode Limitations

> **IMPORTANT:** This repository implements a Proof of Concept executing in software on a Windows Server 2022 virtual machine.
>
> 1. **No Hardware Tamper Resistance in Hosted Mode:** In hosted execution, the microkernel and signing service run as user-mode processes on the host OS. A host with root/administrator access or kernel-level malware could inspect process memory. **Physical hardware isolation, physical secure display, and physical tamper resistance are properties of physical silicon (Baochip Dabao/Betrusted), NOT this hosted software simulation.**
> 2. **Development Secret Char Configuration:** In this software PoC, the secret character is passed to the signer via `--secret-char <CHAR>` (default `'K'`) to allow reproducible automated and manual testing without physical hardware buttons.
> 3. **Unprotected Bypass Flag:** For backwards compatibility with v0.1 test suites, `--unprotected-v01-bypass` disables challenge gating. In v0.2 production configurations, this flag is disabled.

---

## 4. Logging & Audit Policy

- **Strictly Prohibited:**
  - Logging of raw private key bytes or seed material.
  - Logging of the user's secret character or expected challenge answers.
  - Logging of CSPRNG internal state.
  - Process memory dumps or heap traces.
- **Permitted Logs:**
  - Session IDs, challenge IDs, and operation sequence numbers.
  - State machine transition events (`Pending` $\rightarrow$ `Challenging` $\rightarrow$ `Authorized` $\rightarrow$ `Completed`).
  - Public-key SHA256 fingerprints and payload digests.
  - Connection lifecycle events (connect, disconnect, duration).
