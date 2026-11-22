# Humbled v0.5 Owner Authentication Technical Specification
## Dual-Factor (Visual + TOTP) Engine & Microkernel Security Architecture

This document specifies the technical design, cryptographic profiles, verification engine, and state management implemented in Humbled v0.5.

---

## 1. System Topology & Component Roles

```
┌────────────────────────────────────────────────────────────────────────┐
│                        DEVELOPER'S WORKSTATION                         │
│                                                                        │
│   ┌────────────────────┐            ┌──────────────────────────────┐   │
│   │   OpenSSH Client   │            │        Browser Client        │   │
│   │ (ssh user@server)  │            │     (Visual Challenge UI)    │   │
│   └─────────┬──────────┘            └──────────────┬───────────────┘   │
│             │ Named Pipe                           │ HTTP REST         │
│             ▼                                      ▼ (No OTP Secret)   │
│   ┌────────────────────────────────────────────────────────────────┐   │
│   │              Local Coordinator (apps/agent & web)              │   │
│   │  - Holds Development TOTP Seed in memory from config.toml      │   │
│   │  - Evaluates current time step T = floor(epoch / 30)           │   │
│   │  - Injects 6-digit TOTP into backend verification payload      │   │
│   └────────────────────────────────┬───────────────────────────────┘   │
└────────────────────────────────────┼───────────────────────────────────┘
                                     │ Loopback TCP Framing (HMBL wire)
┌────────────────────────────────────▼───────────────────────────────────┐
│              HUMBLED HOSTED SIGNER / SECURE MICROKERNEL                │
│                                                                        │
│   ┌────────────────────────────────────────────────────────────────┐   │
│   │              Combined Verification Engine (FR-07)              │   │
│   │  1. Check Backend Throttle (>= 2s interval)                    │   │
│   │  2. Validate Session Purpose (SshSigning vs AdminAccess)       │   │
│   │  3. Constant-Time Dual-Factor Verification:                    │   │
│   │     - Visual Factor: directional match against secret          │   │
│   │     - TOTP Factor: HMAC-SHA-1 code match in [T-1, T]           │   │
│   │  4. Replay Prevention: ensure time step was not yet consumed   │   │
│   │  5. Atomic Acceptance: record step in replay_state.json        │   │
│   └────────────────────────────────┬───────────────────────────────┘   │
│                                    │                                   │
│   ┌────────────────────────┐       │       ┌───────────────────────┐   │
│   │   Ed25519 Secret Key   │◄──────┘       │  Durable Replay State │   │
│   │  (Never Exportable)    │               │  (replay_state.json)  │   │
│   └────────────────────────┘               └───────────────────────┘   │
└────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Cryptographic Profiles & Algorithms

### 2.1 TOTP Profile (RFC 6238 / RFC 4226)
- **Algorithm:** HMAC-SHA-1.
- **Key Length:** 20 bytes (160 bits) cryptographically random.
- **Code Length:** 6 decimal digits ($10^6$ modulus, left-padded with zeroes).
- **Time Step:** 30 seconds ($\Delta T = 30$).
- **Epoch:** Standard Unix Epoch (1970-01-01T00:00:00Z).
- **Tolerance Window:** $[T - 1, T]$:
  - Step $T$ (current 30s window): Accepted.
  - Step $T - 1$ (previous 30s window): Accepted (compensates for clock drift and human reaction latency).
  - Forward steps ($T + 1, \dots$): Strictly **Rejected**.
  - Expired steps ($T - 2, \dots$): Strictly **Rejected**.

### 2.2 Replay Mitigation & Atomic Consumption
- Step consumption is **atomic**:
  $$\text{StepConsumed} \iff \text{VisualVerified} \land \text{TotpVerified}$$
- If the visual response is wrong, the TOTP step is **not** consumed (the developer can retry without waiting 30 seconds).
- Once accepted, the time step integer is written to the durable replay register:
  ```json
  {
    "accepted_steps": [57891234, 57891235],
    "last_updated": 1737521000
  }
  ```
- Steps older than 24 hours ($86400 / 30 = 2880$ steps) are automatically pruned to maintain constant size.

---

## 3. Side-Channel & Timing Protections

To avoid leaking whether a failure was due to the visual challenge or the TOTP factor:
1. **Constant-Time Boolean Accumulation:**
   ```rust
   let visual_matches = verify_1p_response(expected, submitted);
   let totp_matches = verify_totp(seed, code, timestamp, 6, 30);
   let combined = (visual_matches as u8 & totp_matches as u8).ct_eq(&1u8);
   ```
2. **Fixed Error Output:**
   Public responses for any failure return:
   ```json
   {
     "status": "Failed",
     "message": "Authentication failed",
     "code": "AUTHENTICATION_FAILED"
   }
   ```
3. **Execution Path Invariance:** No early exits based on the visual factor prior to checking the TOTP factor.

---

## 4. Bounded Administrative Sessions vs. SSH Signing

| Dimension | SSH Signing (`SshSigning`) | Administrative Access (`AdminAccess`) |
| :--- | :--- | :--- |
| **Opcode Initiator** | `Opcode::BeginSigningRequest (6)` | `Opcode::BeginAdminSession (11)` |
| **Duration / Scope** | Exactly **1** cryptographic signature release | Bounded time session (default **900s**) |
| **Output Token** | None (unlocks single pending `sign()` call) | 32-character random hex token (`admin_token`) |
| **SSH Signing Capability** | Authorized for the signed payload digest | **Forbidden** (`SignerError::SessionPurposeMismatch`) |
| **Revocation** | Consumed immediately upon signing | Explicit logout (`Opcode::AdminLogout`) or expiration |

---

## 5. Attempt Rate Limiting & Throttling (FR-12)

- Minimum duration between verification submissions: **2.0 seconds**.
- Faster submissions return `SignerError::RateLimited` (HTTP 429 / wire status error).
- Maximum pending verification sessions: **1**. Concurrent requests return `SignerError::Busy`.
