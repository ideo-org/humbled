# Humbled Threat Model & Security Architecture (v0.7)

## 1. Security Goals & Invariants

1. **Private Key Non-Exportability:** Private key material (`ed25519-dalek::SigningKey`) is generated and retained exclusively inside the signing service enclave (`SignerService` / Dabao silicon). Zero protocol opcodes, agent extensions, or debug commands can export raw private key bytes (`SignerError::NotPermitted`).
2. **Hardware-Enforced User Presence (1P\* Rotating Visual Challenge + TOTP Dual-Factor):** Host processes or background malware connecting to `humbled-agent` cannot autonomously obtain signatures. Every `SSH_AGENTC_SIGN_REQUEST` and `/settings` admin unlock triggers a multi-round **`1P*`** challenge (`d` effective rounds scaled by purpose difficulty and recent failures, cyclic `1–64` char secret + optional Skip decoys, randomized 64-character quadrant grid, per-round CSPRNG/TRNG rotated color-to-direction `legend`, and color-neutral keypad), augmented automatically on the coordinator by RFC 6238 TOTP (`[T - 1, T]` step window). See [docs/protocols/1p-star-protocol.md](../protocols/1p-star-protocol.md) and our public [Security Audit Registry](../audit/README.md).
3. **Payload Integrity Binding:** Visual challenge authorization binds the exact `Sha256(data)` digest of the OpenSSH authentication payload. Any post-authorization payload substitution fails with `SignerError::PayloadMismatch`.
4. **Atomic Single-Use Consumption & Replay Prevention:**
   - Authorized challenge sessions are consumed atomically inside the `SignerInner` mutex lock upon producing one signature (`SignerError::AuthorizationConsumed` on reuse).
   - Accepted TOTP time steps are persisted durably to `replay_state.json` (24-hour rolling prune window) to defeat cross-restart OTP replays.
   - Constant-time comparison (`subtle::ConstantTimeEq`) evaluates combined visual + TOTP checks without early exit or timing side-channels.
5. **Anti-Rollback Protection (`DabaoOwc`):** Monotonic one-way counters increment on enclave operations and strictly reject attempts to roll counters backwards (`ROLLBACK_REJECTED`).
6. **Active Tamper Zeroization & Fail-Closed Lockdown (`DabaoTamper`):** Fault injection, voltage glitches, or active shield mesh breaches latch the hardware tamper register, immediately zeroize active in-memory/RRAM keys (`0` slots remaining), and refuse all signing and key-generation requests (`SignerError::HardwareTamperDetected`) until explicit enclave reprovisioning (`Opcode::ResetEnclave`).
7. **Side-Channel Mitigation (`DabaoTrng` & `DabaoRram`):** Nonce/challenge generation uses a ring-oscillator TRNG model with continuous NIST SP 800-90B Repetition Count (`RCT_CUTOFF = 8`) and Adaptive Proportion (`APT_CUTOFF = 32`) health tests, plus RRAM Differential Power Analysis (DPA) masking with 16 chaff key slots and 8 nuisance slots.
8. **Hardened OpenSSH Agent Boundary (`humbled-agent`):**
   - Rejects key-mutation and lock opcodes (`SSH_AGENTC_ADD_IDENTITY`, `REMOVE_IDENTITY`, `LOCK`, `UNLOCK`, `EXTENSION`, etc.) with `SSH_AGENT_FAILURE`.
   - Enforces a 256 KB packet ceiling and rejects unsupported signature flags (`(flags & 0xFFFFFFF8) != 0`).
   - Serializes concurrent interactive sign requests with a mutex queue, cancels stale sessions on client disconnect or abandonment, and enforces proportional challenge timeouts (`rounds * 60s`).
   - Automatically applies strict owner-only NTFS ACL permissions (`icacls`) to exported `.pub` files in `~/.humbled/keys/` so Windows OpenSSH (`IdentityFile`) never aborts with `UNPROTECTED PRIVATE KEY FILE`.

---

## 2. Threat Matrix & Mitigations

| Threat / Adversary | Attack Vector | Defense in Humbled v0.7 |
|---|---|---|
| **Host Malware Requesting Unauthorized Signatures** | Rogue script connects to `\\.\pipe\humbled-ssh-agent` or `/tmp/humbled-ssh-agent.sock` | Signer blocks in `Challenging` state until the user manually resolves the visual quadrant challenge in browser (`http://127.0.0.1:9999`) AND valid coordinator TOTP is present. |
| **Loopback HTTP / DOM Sniffing** | Malware inspects HTTP `/api/challenge` JSON on `127.0.0.1:9999` or ESP32 bridge | Zero-knowledge challenge wire format omits the secret character, password length, and expected direction. |
| **TOTP Seed Theft via Compromised Browser XSS** | Malicious JS attempts to extract OTP seed or forge TOTP in browser | Browser client (`apps/web2`) never receives, handles, or stores the TOTP seed; coordinator (`apps/web/server.py`) computes and injects TOTP server-side. |
| **Payload Substitution / MITM** | Adversary obtains user authorization for payload $P_1$, then sends payload $P_2$ to `Opcode::Sign` | Microkernel checks `Sha256(data) == session.payload_digest` and rejects mismatch. |
| **Challenge / TOTP Replay Attack** | Adversary replays an authorized `session_id` or previously valid 6-digit OTP code | Sessions are single-use atomic; consumed TOTP time steps are durably recorded in `replay_state.json`. Brute-force guessing triggers `ExponentialThrottle` (`2s -> 4s -> ... -> 60s` backoff, 5-failure and 10-failure escalation lockouts) plus adaptive round escalation (`1P*`). |
| **CCTV / Shoulder-Surfing & Physical Theft Brute Force** | Attacker films the user's screen and keypad taps (`U/D/L/R/S`) over multiple sessions, or steals a Dabao/host and runs automated guesses | 12-hue interleaved mosaic with `4` active rotated legend colors (`11,880` legends per round vs `24`) + `8` unmapped distractor hues (`18.75% <= 20%` `Skip` parity) + hardware-TRNG re-iterated per-session Skip quota (`floor(rounds/2)`, **`0%` all-`Skip` win rate**); color-neutral keypad; cyclic secret indexing; adaptive difficulty + sequential single-session lock (`SignerError::Busy`). See [Audit Report 001](../audit/v1/001-1p-protocol-security-audit.md) and [Audit Report 009](../audit/v1/009-v1.3.0-multi-hue-skip-and-bruteforce-audit.md). |
| **Flash State Rollback Attack** | Adversary restores an older snapshot to reuse old counter state | `DabaoOwc` enforces strictly non-decreasing monotonic counters across operations. |
| **Physical Glitching / Microprobing** | Fault injection or mesh breach on enclave hardware | `DabaoTamper` zeroes all key slots immediately (`list_keys` returns 0) and places the service into fail-closed lockdown. |
| **Wrong SSH Key Offered from Multi-Key Agent** | OpenSSH offers unrelated SSH agent keys first and fails auth | Option A (`IdentityFile ~/.humbled/keys/demo.pub` + `IdentitiesOnly yes`) pins exact key; without it, `HostedBackend::get_identities()` sorts the active key to index 0 as automatic fallback. |

---

## 3. Scope Boundaries & Simulation Disclaimer

> **IMPORTANT:** Until physical Baochip-1x / Dabao silicon and ESP32 boards are connected and flashed:
> 1. **Hosted Microkernel Execution:** `humbled-signer` executes as a host OS process emulating Xous enclave boundaries (`DabaoEnclave` in Rust). True physical tamper resistance, ring-oscillator entropy physics, and RRAM memory non-extractability require target silicon hardware.
> 2. **Development Credentials:** In software PoC runs, secret characters (`--secret-char`), passwords (`--password`), and development TOTP seeds (`~/.humbled/config.toml`) are software-configured for reproducible verification.
> 3. **Legacy Bypass Isolation:** `--unprotected-v01-bypass` exists strictly for isolated v0.1 regression tests and is disabled in standard `start-humbled.ps1`, `Taskfile.yml`, and production flows.
> 4. **Close-Proximity & Offline Cloudflare PWA Model:** Humbled assumes USB/BLE hardware operates in close physical proximity; local `127.0.0.1` loopback bridges intentionally remain accessible without blocking offline Service Worker caching on the hosted Cloudflare console. Terminal requests use Apple AirDrop/iCloud-style visual code/Request-ID verification (`/oauth/device`, `/sign`) to prevent phishing and social engineering.
> 5. **Stolen-Device Persistent Escalation & Cooldown Math (Zero Normal-UX Penalty):** Baochip permits **only one non-terminal challenge session at a time** (`SignerError::Busy`) while allowing clean in-session rounds with zero delay (`check_admission_for_round`). Every wrong attempt logs `BRUTEFORCE_ATTEMPT` alerts, triggers `2s -> 60s` backoff + `15m` lockouts, and permanently latches `+1` round (`max(2, L) + f_recent` up to `30` rounds / $5^{30}$ — **never resets with elapsed time**, eliminating slow-drip 24h evasion!). Clearing a full valid challenge steps escalated rounds down **exponentially** (`30 -> 10 -> 5 -> 3 -> 2` via `ExponentialThrottle::step_down_escalation`), capping total lifetime win probability below `< 5.0%` (`< 0.04%` at `5+` chars). Optional **Trusted Devices** (Passkeys, local secret, optional 2FA) remain **future-only** and optional.

---

## 4. Logging & Secret Hygiene Policy

- **Strictly Prohibited from Logs & Git:** Private keys, `.env` `HUMBLED_PRIMARY_KEY_SEED` values, TOTP Base32 seeds, secret visual characters, CSPRNG state, or heap dumps.
- **Automated Enforcement:** `tests/e2e/test_ci_repo_hygiene.py` scans tracked repository files in GitHub Actions on every push to confirm zero accidental private key or `.env` leaks.
- **Permitted Audit Telemetry:** Correlated event IDs (`req-...`), provenance tags (`[APPLICATION EVENT]`, `[SIMULATED HARDWARE EVENT]`, `[DERIVED VISUALIZATION]`), SHA-256 key fingerprints, payload digests, and monotonic counter steps.
