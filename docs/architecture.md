# Humbled System Architecture (v0.2)

## 1. High-Level Concept

The Humbled architecture guarantees that cryptographic credentials never enter the host laptop's operating system space. The private key resides strictly within an isolated microkernel environment (hosted Xous in this PoC; physical enclave on target silicon).

In **Humbled v0.2**, the core philosophy is:
> *"Your laptop can ask. The chip decides."*

The host OS cannot arbitrarily demand signatures. Every signing operation strictly requires out-of-band visual challenge authorization by a human user through a single-use interactive browser interface before the microkernel will release a cryptographic signature.

```
+-------------------------------------------------------------------------------------------------+
|                                          HOST SYSTEM                                            |
|                                                                                                 |
|  +--------------------+        OpenSSH Agent Protocol                                           |
|  | Windows OpenSSH    | <----------------------------------+                                    |
|  | (ssh.exe / ssh-add)|   (\\.\pipe\humbled-ssh-agent)      |                                    |
|  +--------------------+                                     |                                    |
|                                                             v                                    |
|  +--------------------+        Local Web HTTP (Loopback)  +--------------------+                |
|  | User Browser UI    | <-------------------------------> |   humbled-agent    |                |
|  | (apps/web @:44556) |    http://127.0.0.1:44556         |   (SSH Adapter)    |                |
|  +--------------------+                                   +--------------------+                |
|             |                                                       |                           |
+-------------|-------------------------------------------------------|---------------------------+
              |                                                       |
              | REST JSON Relay (Loopback TCP)                        | Loopback TCP
              | (127.0.0.1:44555)                                     | (127.0.0.1:44555)
              | HMBL v1 Wire Framing                                  | HMBL v1 Wire Framing
+-------------v-------------------------------------------------------v---------------------------+
|                                    XOUS HOSTED MICROKERNEL                                      |
|                                                                                                 |
|  +----------------------+             Xous IPC Messages              +---------------+          |
|  | humbled-xous-bridge  | <----------------------------------------> | humbled-signer|          |
|  | (Host Relay Client)  |                                            | (Key Service) |          |
|  +----------------------+                                            +---------------+          |
|                                                                             |                   |
|                                            +--------------------------------+                   |
|                                            |                                |                   |
|                                            v                                v                   |
|                                  +-------------------+            +-------------------+         |
|                                  | Visual Challenge  |            | Retained Key      |         |
|                                  | State Machine     |            | (Never Exported)  |         |
|                                  +-------------------+            +-------------------+         |
+-------------------------------------------------------------------------------------------------+
```

---

## 2. Visual Challenge Session State Machine

Every signing request is tracked in a strict, deterministic state machine within the signer service.

```mermaid
stateDiagram-v2
    [*] --> Idle: Service Start
    Idle --> Pending: BeginSigningRequest (Opcode 6)
    Pending --> Challenging: GetChallenge (Opcode 7)
    Pending --> Expired: Timeout (60s elapsed)
    Pending --> Cancelled: CancelRequest (Opcode 10)
    Challenging --> Authorized: SubmitResponse (Opcode 8, Correct Direction)
    Challenging --> Failed: SubmitResponse (Opcode 8, Wrong Direction)
    Challenging --> Expired: Timeout (60s elapsed)
    Challenging --> Cancelled: CancelRequest (Opcode 10)
    Authorized --> Completed: Sign (Opcode 5, Atomic Consumption)
    Authorized --> Expired: Timeout (60s elapsed)
    Completed --> [*]
    Failed --> [*]
    Expired --> [*]
    Cancelled --> [*]
```

### State Transitions & Guarantees
1. **Pending:** Request registered with payload SHA256 digest and 60-second expiry timer.
2. **Challenging:** Active visual challenge retrieved by the web UI or user.
3. **Authorized:** Verified single-use token granted upon correct direction submission matching the secret character.
4. **Completed:** Cryptographic signature produced and session atomically burned. Cannot be replayed.
5. **Terminal Failure States:** `Failed`, `Expired`, `Cancelled` immediately reject any signing attempt and clear active session memory.

---

## 3. 1P Visual Challenge Mechanics

The 1P visual challenge algorithm is adapted from `ideo-mind/auth.money` and `ideo-mind/moneypot.evm`:
- **Domain:** 64 unique characters (`A-Z`, `a-z`, `0-9`, `#`, `$`) shuffled via CSPRNG.
- **Buckets:** Exactly 16 characters per color bucket (`red`, `green`, `blue`, `yellow`).
- **Unambiguous Target:** Because all 64 characters are unique, the user's secret character (e.g., `'K'`) appears in exactly one color bucket.
- **Direction Mapping:**
  - Red $\rightarrow$ Up (`U`)
  - Green $\rightarrow$ Down (`D`)
  - Blue $\rightarrow$ Left (`L`)
  - Yellow $\rightarrow$ Right (`R`)
  - Skip $\rightarrow$ Skip (`S`)
- **Zero-Knowledge to Host:** The client never receives the expected answer or secret character in `ChallengeData`. Host malware observing the HTTP traffic cannot infer the correct response.

---

## 4. Humbled Wire Framing Protocol (`HMBL` v1)

All communication between host components and the Xous environment uses the strongly-typed binary wire framing protocol implemented in `crates/protocol`:

```
+-------------------+---------+--------+--------------------+--------------------+-----------------------+
| Magic (4 bytes)   | Ver (1) | Op (1) | Request ID (4 B)   | Payload Length (4) | Payload (Variable)    |
| 'H' 'M' 'B' 'L'   | 0x01    | Opcode | Big-Endian uint32  | Big-Endian uint32  | Serialized JSON/Bytes |
+-------------------+---------+--------+--------------------+--------------------+-----------------------+
```

### Complete Opcode Table
- `0x00` (`Opcode::Ping`): Loopback sequence verification.
- `0x01` (`Opcode::GetVersion`): Returns service metadata, version, and banner.
- `0x02` (`Opcode::GetCapabilities`): Returns supported algorithms (`ssh-ed25519`) and payload limits.
- `0x03` (`Opcode::GenerateEphemeralIdentity`): Requests generation of fresh in-memory Ed25519 keypair.
- `0x04` (`Opcode::GetPublicKey`): Returns raw public key, OpenSSH wire blob, authorized_keys line, and SHA256 fingerprint.
- `0x05` (`Opcode::Sign`): Takes challenge data payload and returns Ed25519 signature (strictly gated by authorization session).
- `0x06` (`Opcode::BeginSigningRequest`): Creates pending signing session and generates 1P visual challenge.
- `0x07` (`Opcode::GetChallenge`): Retrieves visual challenge payload (grid, color groups, digest, fingerprint).
- `0x08` (`Opcode::SubmitResponse`): Evaluates user direction submission and transitions session to `Authorized` or `Failed`.
- `0x09` (`Opcode::GetSessionStatus`): Returns current status of active signing session.
- `0x0A` (`Opcode::CancelRequest`): Explicitly cancels active session.

---

## 5. Security Boundaries & Invariants
- **No Private Key Export:** The private key is never exported across the wire framing protocol. Calling `export_private_key()` in Rust returns `Err(SignerError::NotPermitted)`.
- **Challenge Gating:** In v0.2, `Sign` strictly requires an authorized session matching the payload digest. Bypassing requires explicit test flag `--unprotected-v01-bypass`.
- **Concurrency Control:** At most one active signing session may exist at any time. A second concurrent request returns `SignerError::Busy`.
- **Atomic Burning:** An authorized session is consumed inside the same lock acquisition that produces the signature, preventing replay attacks.
