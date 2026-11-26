# Humbled System Architecture (v0.7)

## 1. High-Level Topology

The Humbled architecture enforces strict key isolation: SSH private keys never enter the host laptop's SSH client address space or filesystem. Stock OpenSSH (`ssh.exe` / `ssh`, `ssh-add`, `git`) connects natively via OS IPC to `humbled-agent`, while all signing policy, visual-plus-TOTP challenges, monotonic counters, and cryptographic signatures remain inside the enclave signer.

```
+---------------------------------------------------------------------------------------------------+
|                                      HOST WORKSTATION                                             |
|                                                                                                   |
|  +------------------------+      OpenSSH Agent Protocol        +-------------------------------+  |
|  | Stock OpenSSH Client   | <--------------------------------> | humbled-agent                 |  |
|  | (ssh.exe / ssh-add)    |   Win Pipe: \\.\pipe\humbled-ssh-agent                             |  |
|  |                        |   Unix Sock: /tmp/humbled-ssh-agent.sock                           |  |
|  +------------------------+                                    | - Mutex-serialized signing    |  |
|                                                                | - Active key index-0 sorting  |  |
|  +------------------------+      HTTP REST API (Port 9999)     | - NTFS ACL lockdown (icacls)  |  |
|  | Browser Visual UI      | <--------------------------------> +---------------+---------------+  |
|  | apps/web2 (SvelteKit)  |      Coordinator (apps/web/server.py               |                  |
|  | or ESP32 SPIFFS Bridge |       or sim/esp32 / firmware/esp32-web-bridge)    |                  |
|  +------------------------+                    |                               |                  |
+------------------------------------------------|-------------------------------|------------------+
                                                 | Loopback TCP (127.0.0.1:44555)|
                                                 | HMBL v1 Binary Wire Protocol  |
+------------------------------------------------v-------------------------------v------------------+
|                             ENCLAVE SIGNER / MICROKERNEL (humbled-signer)                         |
|                                                                                                   |
|  +-----------------------------+    +----------------------------+    +------------------------+  |
|  | Visual 1P + Multi-P Engine  |    | RFC 6238 TOTP & Replay DB  |    | Dabao Silicon Enclave  |  |
|  | - 64-char UTF-8 buckets     |    | - [T-1, T] step validation |    | - DabaoTrng (SP 800-90B|  |
|  | - Proportional rounds * 60s |    | - replay_state.json        |    | - DabaoRram (DPA chaff)|  |
|  +-----------------------------+    +----------------------------+    | - DabaoOwc (Monotonic) |  |
|                                                                       | - DabaoTamper (Zeroize)|  |
|                                                                       +------------------------+  |
+---------------------------------------------------------------------------------------------------+
```

---

## 2. Visual Challenge Session State Machine

Every SSH signing request executes inside an authoritative state machine in `SignerService`:

```mermaid
stateDiagram-v2
    [*] --> Idle: Service Start
    Idle --> Pending: BeginSigningRequest (0x06)
    Pending --> Challenging: GetChallenge (0x07)
    Pending --> Expired: Timeout elapsed (rounds * 60s)
    Pending --> Cancelled: CancelRequest (0x0A)
    Challenging --> Authorized: SubmitResponse (0x08, Visual + TOTP Match)
    Challenging --> Failed: SubmitResponse (0x08, Wrong Direction / OTP)
    Challenging --> Expired: Timeout elapsed (rounds * 60s)
    Challenging --> Cancelled: CancelRequest (0x0A)
    Authorized --> Completed: Sign (0x05, Atomic Consumption)
    Authorized --> Expired: Timeout elapsed
    Completed --> [*]
    Failed --> [*]
    Expired --> [*]
    Cancelled --> [*]
```

### Key State Guarantees
1. **Dynamic Proportional Timeouts:** Session lifetime scales proportionally with challenge complexity: `(total_rounds * 60).max(base_timeout)` seconds.
2. **Stale Session Auto-Healing:** If a previous client aborted abruptly (e.g. `Ctrl+C`), `HostedBackend` clears stale busy state via `cancel_request("")` and cleanly starts the new challenge.
3. **Serialized Queueing:** `HostedBackend::signing_lock` (`Arc<Mutex<()>>`) serializes parallel SSH requests cleanly rather than failing with busy contention.

---

## 3. OpenSSH Identity Selection Strategy (Option A + Fallback)

1. **Option A (Explicit Pinning):** In `~/.ssh/config`, configure `IdentityAgent` plus `IdentityFile ~/.humbled/keys/demo.pub` and `IdentitiesOnly yes`. On startup, `humbled-agent` exports `demo.pub`, `default.pub`, and named `.pub` keys into `~/.humbled/keys/` and enforces strict owner-only NTFS ACL permissions on Windows (`icacls`).
2. **Automatic Fallback (Zero `IdentityFile` Config):** When `IdentityFile` is omitted, `HostedBackend::get_identities()` sorts the active enclave key (`active_fingerprint`) to **index 0**, ensuring OpenSSH always offers the user-selected default key first.

---

## 4. Humbled Wire Framing Protocol (`HMBL` v1)

All host-to-microkernel requests use the 14-byte big-endian `HMBL` v1 binary frame (payload limit: `65,536` bytes):

```
+-------------------+---------+--------+--------------------+--------------------+-----------------------+
| Magic (4 bytes)   | Ver (1) | Op (1) | Request ID (4 B)   | Payload Length (4) | Payload (Variable)    |
| 'H' 'M' 'B' 'L'   | 0x01    | 0..22  | Big-Endian uint32  | Big-Endian uint32  | Serialized JSON/Bytes |
+-------------------+---------+--------+--------------------+--------------------+-----------------------+
```

### Complete Opcode Map (`0x00`–`0x16`)

| Hex | Opcode | Layer | Purpose |
|---|---|---|---|
| `0x00` | `Ping` | Core | Sequence payload loopback health check |
| `0x01` | `GetVersion` | Core | Signer metadata, tagline, banner |
| `0x02` | `GetCapabilities` | Core | Supported algorithms (`ssh-ed25519`) & payload bounds |
| `0x03` | `GenerateEphemeralIdentity` | Core | Creates ephemeral in-memory keypair |
| `0x04` | `GetPublicKey` | Core | Active public key blob, `authorized_keys` line, SHA256 fingerprint |
| `0x05` | `Sign` | Core | Ed25519 signature over payload (requires authorized session in challenge mode) |
| `0x06` | `BeginSigningRequest` | v0.2 Challenge | Registers payload digest & starts challenge session |
| `0x07` | `GetChallenge` | v0.2 Challenge | Returns 64-char color buckets (zero secret info) |
| `0x08` | `SubmitResponse` | v0.2 Challenge | Verifies direction + optional coordinator TOTP |
| `0x09` | `GetSessionStatus` | v0.2 Challenge | Returns session state & round progress |
| `0x0A` | `CancelRequest` | v0.2 Challenge | Cancels pending/active signing session |
| `0x0B` | `BeginAdminSession` | v0.5 Admin | Bounded admin authentication session (900s default TTL) |
| `0x0C` | `ValidateAdminSession` | v0.5 Admin | Validates active admin token |
| `0x0D` | `AdminLogout` | v0.5 Admin | Revokes active admin session |
| `0x0E` | `ListKeys` | Multi-Key | Lists enclave keys & active fingerprint |
| `0x0F` | `GenerateKey` | Multi-Key | Generates additional key slot inside enclave |
| `0x10` | `SetActiveKey` | Multi-Key | Switches active default SSH identity |
| `0x11` | `DeleteKey` | Multi-Key | Deletes non-hardcoded enclave key slot |
| `0x12` | `GetDabaoTelemetry` | v0.7 Dabao | Returns TRNG health, DPA chaff passes, OWC counter, mesh status |
| `0x13` | `TriggerTamper` | v0.7 Dabao | Fault-injection simulation; zeroes key slots & locks enclave |
| `0x14` | `ResetEnclave` | v0.7 Dabao | Clears tamper latch & reprovisions root identity |
| `0x15` | `GetEventLog` | v0.7 Dabao | Returns correlated timeline with provenance labels |
| `0x16` | `SimulateRollback` | v0.7 Dabao | Verifies `DabaoOwc` rejection of lower counter targets |
