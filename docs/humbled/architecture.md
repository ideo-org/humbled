# Humbled System Architecture (v2)

## 1. High-Level Topology

The Humbled architecture enforces strict key isolation: SSH private keys never enter the host laptop's SSH client address space or filesystem. Stock OpenSSH (`ssh.exe` / `ssh`, `ssh-add`, `git`) connects natively via OS IPC to `humbled-agent`, while all signing policy, `1P*` visual-plus-TOTP challenges, monotonic counters, hardware KEK sealing (`HB03`), and Ed25519 signatures remain inside the enclave signer (`apps-dabao/humbled-enclave` on physical Baochip-1x/Dabao silicon, `dabao-emu`, or local `humbled-signer`).

```
+---------------------------------------------------------------------------------------------------+
|                                      HOST WORKSTATION / BROWSER                                   |
|                                                                                                   |
|  +------------------------+      OpenSSH Agent Protocol        +-------------------------------+  |
|  | Stock OpenSSH Client   | <--------------------------------> | humbled-agent                 |  |
|  | (ssh.exe / ssh-add)    |   Win Pipe: \\.\pipe\humbled-ssh-agent                             |  |
|  |                        |   Unix Sock: /tmp/humbled-ssh-agent.sock                           |  |
|  +------------------------+                                    | - Mutex-serialized signing    |  |
|                                                                | - GetPublicKey sign fallback  |  |
|  +------------------------+   WebHID / Web BLE / HTTP Bridge   | - NTFS ACL lockdown (icacls)  |  |
|  | Browser Visual UI      | <--------------------------------> +---------------+---------------+  |
|  | apps/web2 (SvelteKit)  |   Chrome WebHID (0x1D50:0x6197)                    |                  |
|  | & crates/wasm-enclave  |   or Web Bluetooth / HTTP (:44556/:9999)           |                  |
|  +------------------------+                    |                               |                  |
+------------------------------------------------|-------------------------------|------------------+
                                                 | USB HID 64B (HMBL-HID v1)     | Loopback TCP :44555
                                                 | or UART2 / dabao-emu (:6197)  |
+------------------------------------------------v-------------------------------v------------------+
|           STANDALONE XOUS ENCLAVE (apps-dabao/humbled-enclave) / HOSTED SIGNER                    |
|                                                                                                   |
|  +-----------------------------+    +----------------------------+    +------------------------+  |
|  | Visual 1P* + Multi-P Engine |    | RRAM Persistence (HMBLB001)|    | Baochip-1x Silicon     |  |
|  | - 64-char UTF-8 / CVD-safe  |    | - Slots 199..264           |    | - hardware TRNG        |  |
|  | - Exponential escalation    |    | - HB03 KEK auto-unseal     |    | - OWC / Active Mesh    |  |
|  | - Zero passphrase re-entry  |    | - Zeroized SRAM on Tamper  |    | - UART2 BLE listener   |  |
|  +-----------------------------+    +----------------------------+    +------------------------+  |
+---------------------------------------------------------------------------------------------------+
```

> **v2 Migration Reference:** See [`../../V2_MIGRATION.md`](../../V2_MIGRATION.md) for the full transition from `dabao-console` to standalone `humbled-enclave`, `HMBL-HID` v1 framing, and `HB03` Keystore KEK auto-unseal.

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

1. **Option A (Explicit Pinning):** In `~/.ssh/config`, configure `IdentityAgent` plus `IdentityFile ~/.ssh/humbled.pub` (or `~/.humbled/keys/demo.pub`) and `IdentitiesOnly yes`. Once onboarded, `humbled-agent` exports the sealed public key to `~/.ssh/humbled.pub` (while skipping `~/.ssh/humbled.pub` writes for un-onboarded `dabao@humbled-chip` dev keys) and enforces strict owner-only NTFS ACL permissions on Windows (`icacls`).
2. **Automatic Fallback (`GetPublicKey` & Index-0 Sorting):** When `IdentityFile` is omitted, `HostedBackend::get_identities()` sorts the active enclave key (`active_fingerprint`) to **index 0** and falls back to `Opcode::GetPublicKey` when `ListKeys` is empty on a sealed Dabao; `sign_data()` likewise includes the `GetPublicKey` fallback so `ssh` succeeds cleanly against sealed hardware.

---

## 4. Humbled Wire Framing Protocol (`HMBL` v1 & `HMBL-HID` v1)

All host-to-enclave requests use the 14-byte big-endian `HMBL` v1 binary frame (payload limit: `65,536` bytes), transported over TCP (`127.0.0.1:44555`), 64-byte USB HID packets (`HMBL-HID` v1 in `crates/protocol/src/hid.rs`), or hex-framed UART2 lines (`_humbled-enclave-uart2_`):

```
+-------------------+---------+--------+--------------------+--------------------+-----------------------+
| Magic (4 bytes)   | Ver (1) | Op (1) | Request ID (4 B)   | Payload Length (4) | Payload (Variable)    |
| 'H' 'M' 'B' 'L'   | 0x01    | 0..28  | Big-Endian uint32  | Big-Endian uint32  | Serialized JSON/Bytes |
+-------------------+---------+--------+--------------------+--------------------+-----------------------+
```

### Complete Opcode Map (`0x00`–`0x1C`)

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
| `0x17` | `ClaimDeviceCode` | v1.0 Device PIN | Atomically claims a single-use 6-digit device authorization code |
| `0x18` | `GetAuthPolicy` | `1P*` Policy | Returns active `1P*` rounds, failures, lockout, and `cvd_safe` policy |
| `0x19` | `UpdateAuthPolicy` | `1P*` Policy | Admin-token-gated update of `1P*` difficulty, decoys, `cvd_safe`, or secret |
| `0x1A` | `CompleteOnboarding` | `1P*` Seal | Write-once provisioning of `1P*` palette, secret, `cvd_safe`, and hardware key |
| `0x1B` | `GetActivityStats` | Telemetry | Returns cumulative attempt/failure/lockout activity counters |
| `0x1C` | `UnlockVault` | `HB02` Vault | Unlocks passphrase-sealed `HB02` vaults (`HB03` auto-unseals via KEK slot `199`) |
