# Humbled Wire Framing Protocol Specification (`HMBL` v1 & `HMBL-HID` v1)

The Humbled Wire Framing Protocol (`HMBL`) defines the strongly-typed binary transport layer between the host operating system (SSH agent adapter, CLI tools, WebHID / browser clients, ESP32 bridge) and the isolated enclave signing environment (standalone Xous `humbled-enclave` on physical Baochip-1x/Dabao silicon, `dabao-emu`, or hosted `humbled-signer`).

---

## 1. Packet Binary Layout

All multi-byte integer fields are encoded in **Big-Endian (Network Byte Order)**.

```
 0                   1                   2                   3
 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                       Magic ('H', 'M', 'B', 'L')               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|  Version (1)  | Opcode / Stat |          Request ID           |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|       Request ID (cont.)      |        Payload Length         |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|     Payload Length (cont.)    |                               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+                               +
|                                                               |
|                  Payload Bytes (Variable Length)              |
|                                                               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
```

### Header Fields (14 Bytes Fixed)

| Field | Size | Type | Description |
|---|---|---|---|
| `Magic` | 4 bytes | ASCII | Fixed signature `HMBL` (`0x48 0x4D 0x42 0x4C`). Packets with invalid magic are dropped immediately. |
| `Version` | 1 byte | uint8 | Protocol version. Current version is `0x01`. |
| `Opcode` (Req) / `Status` (Resp) | 1 byte | uint8 | In requests: Opcode (`0`–`28`). In responses: Status (`0x00` = Ok, `0x01` = Error). |
| `Request ID` | 4 bytes | uint32 | Monotonically incrementing correlation identifier echoed back in the response. |
| `Payload Length` | 4 bytes | uint32 | Length in bytes of the following payload (`0` to `65536`). Payloads exceeding `65536` are rejected with `PayloadTooLarge`. |

---

## 2. Complete Opcode Reference (`0x00`–`0x1C`)

| Opcode | Hex | Name | Payload (Request) | Payload (Response) | Description |
|---|---|---|---|---|---|
| 0 | `0x00` | `Ping` | Arbitrary bytes | Echoed bytes | Connection verification / loopback ping |
| 1 | `0x01` | `GetVersion` | Empty | JSON `VersionInfo` | Service name, version, tagline, and banner |
| 2 | `0x02` | `GetCapabilities` | Empty | JSON `CapabilitiesInfo` | Supported algorithms and payload limits |
| 3 | `0x03` | `GenerateEphemeralIdentity`| JSON `comment` | JSON `PublicKeyInfo` | Creates fresh in-memory Ed25519 identity |
| 4 | `0x04` | `GetPublicKey` | Empty | JSON `PublicKeyInfo` | Returns public key, authorized_keys line, and fingerprint |
| 5 | `0x05` | `Sign` | Raw challenge / JSON | JSON `SignResponse` | Signs data (requires prior challenge authorization) |
| 6 | `0x06` | `BeginSigningRequest` | JSON `BeginSigningRequestPayload` | JSON `BeginSigningResponsePayload` | Initiates visual challenge session (`timeout = rounds * 60s`) |
| 7 | `0x07` | `GetChallenge` | JSON `GetChallengePayload` | JSON `ChallengeData` | Retrieves visual 1P/Multi-P challenge data for a session |
| 8 | `0x08` | `SubmitResponse` | JSON `SubmitResponsePayload` | JSON `SubmitResponseResult` | Verifies user's direction response + optional coordinator TOTP |
| 9 | `0x09` | `GetSessionStatus` | JSON `SessionStatusPayload` | JSON `SessionStatusResponse` | Polls current status of signing session |
| 10 | `0x0A` | `CancelRequest` | JSON `CancelRequestPayload` | JSON `SessionStatusResponse` | Explicitly aborts an active signing session |
| 11 | `0x0B` | `BeginAdminSession` | JSON `BeginAdminSessionPayload` | JSON `BeginAdminSessionResponse` | Initiates bounded admin authentication session |
| 12 | `0x0C` | `ValidateAdminSession` | JSON `AdminTokenPayload` | JSON `AdminStatusResponse` | Validates active admin session token |
| 13 | `0x0D` | `AdminLogout` | JSON `AdminTokenPayload` | JSON `AdminStatusResponse` | Revokes active admin session |
| 14 | `0x0E` | `ListKeys` | Optional `AdminTokenPayload` | JSON `ListKeysResponse` | Lists enclave Ed25519 key slots & active fingerprint |
| 15 | `0x0F` | `GenerateKey` | JSON `GenerateKeyPayload` | JSON `KeyEntry` | Generates additional hardware key slot inside enclave |
| 16 | `0x10` | `SetActiveKey` | JSON `FingerprintPayload` | JSON `SetActiveKeyResponse` | Switches active default SSH identity |
| 17 | `0x11` | `DeleteKey` | JSON `FingerprintPayload` | JSON `DeleteKeyResponse` | Deletes non-hardcoded enclave key slot |
| 18 | `0x12` | `GetDabaoTelemetry` | Empty JSON | JSON `DabaoSiliconTelemetry` | Live TRNG health, DPA chaff passes, OWC counter & mesh state |
| 19 | `0x13` | `TriggerTamper` | JSON `TriggerTamperPayload` | JSON `TriggerTamperResponse` | Fault-injection simulation; zeroes key slots & locks enclave |
| 20 | `0x14` | `ResetEnclave` | Optional `ResetEnclavePayload` | JSON `ResetEnclaveResponse` | Clears tamper latch & reprovisions factory root identity |
| 21 | `0x15` | `GetEventLog` | JSON `GetEventLogPayload` | JSON `GetEventLogResponse` | Correlated timeline records with provenance tags |
| 22 | `0x16` | `SimulateRollback` | JSON `SimulateRollbackPayload` | JSON `SimulateRollbackResponse` | Verifies monotonic OWC rejection of lower counter targets |
| 23 | `0x17` | `ClaimDeviceCode` | JSON `ClaimDeviceCodePayload` | JSON `SessionStatusData` | Atomically consumes a single-use device authorization PIN |
| 24 | `0x18` | `GetAuthPolicy` | Empty | JSON `AuthPolicyInfo` | Returns active `1P*` adaptive difficulty, sliding-window failure counts & lockout telemetry |
| 25 | `0x19` | `UpdateAuthPolicy` | JSON `UpdateAuthPolicyPayload` | JSON `AuthPolicyInfo` | Updates `1P*` difficulty floors, decoy policy, or password (requires valid Admin `token`) |
| 26 | `0x1A` | `CompleteOnboarding` | JSON `CompleteOnboardingPayload` | JSON `CompleteOnboardingResponse` | One-time hardware provisioning: sets `1P*` password, accessible 4-color palette, `cvd_safe` & mints single Ed25519 SSH key (fails closed once sealed) |
| 27 | `0x1B` | `GetActivityStats` | Empty | JSON `ActivityStatsResponse` | Returns cumulative signing/failure/lockout activity metrics |
| 28 | `0x1C` | `UnlockVault` | JSON `UnlockVaultPayload` | JSON status | Unlocks passphrase-sealed `HB02` vaults (`HB03` auto-unseals inside silicon via Keystore KEK slot `199`) |

> See **[docs/protocols/1p-star-protocol.md](1p-star-protocol.md)** for the full `1P*` specification and **[`V2_MIGRATION.md`](../../V2_MIGRATION.md)** for `HMBL-HID` v1 and `HB03` RRAM sealing details.

---

## 2.5 `HMBL-HID` v1 USB HID Packet Framing (`crates/protocol/src/hid.rs`)

Over Baochip USB HID (`VID = 0x1D50`, `PID = 0x6197`, `UsagePage = 0xF1D0`, `HID_PACKET_SIZE = 64`), complete `HMBL` v1 frames are chunked into fixed 64-byte `RawFidoReport` packets shared identically by Rust (`services/signer/src/dabao_hid.rs`, `humbled-enclave`) and TypeScript (`apps/web2/src/lib/hid/transport.ts`):

- **Initial packet (`seq = 0`, 9-byte header, up to `55` bytes data):** `[0x48, 0x4D, 0x05, 0x00, 0x00, total_len_be(4)]` + slice, zero-padded to 64 bytes.
- **Continuation packet (`seq >= 1`, 5-byte header, up to `59` bytes data):** `[0x48, 0x4D, 0x05, seq_be(2)]` + slice, zero-padded to 64 bytes.
- **Maximum assembled frame:** `MAX_HID_FRAME_LEN = 14 + 65536 = 65550` bytes (`hidapi` OS writes prepend a `0x00` Report ID byte).
- **Silicon TX pacing:** `humbled-enclave` inserts a `5 ms` sleep between multi-packet HID IN reports (`idx > 0`) so USB Full-Speed polling drains the 8-packet EP FIFO without dropping packets.

---

## 3. Visual Challenge Schemas (PRD v0.2)

### 3.1 BeginSigningRequest (`Opcode 6`)
```json
{
  "payload_digest": "98a729c9b97647796bd15265b66660e1f09fd20d5837b2077e8a1ecaeb0a52ea",
  "payload_len": 128,
  "key_type": "ssh-ed25519",
  "timeout_secs": 60
}
```
**Response:**
```json
{
  "session_id": "sess-ea3f482b",
  "challenge_id": "chal-8e249a70",
  "expires_at": 1795265731,
  "timeout_secs": 60
}
```

### 3.2 GetChallenge (`Opcode 7`)
```json
{
  "session_id": "sess-ea3f482b"
}
```
**Response:**
```json
{
  "session_id": "sess-ea3f482b",
  "challenge_id": "chal-8e249a70",
  "round": 1,
  "total_rounds": 3,
  "grid": "P0XCjkx$WRo#rpJOuBGgZFIzaftcNesH8QYhn2LKD4ybiTmA9U6E7l5VMSvw1qd3",
  "color_groups": {
    "red": ["P", "j", "W", "r", "u", "Z", "a", "N", "8", "n", "D", "i", "9", "7", "M", "1"],
    "green": ["0", "k", "R", "p", "B", "F", "f", "e", "Q", "2", "4", "T", "U", "l", "S", "q"],
    "blue": ["X", "x", "o", "J", "G", "I", "t", "s", "Y", "L", "y", "m", "6", "5", "v", "d"],
    "yellow": ["C", "$", "#", "O", "g", "z", "c", "H", "h", "K", "b", "A", "E", "V", "w", "3"]
  },
  "colors": {
    "red": "#EF4444",
    "green": "#10B981",
    "blue": "#3B82F6",
    "yellow": "#F59E0B"
  },
  "legend": {
    "U": "blue",
    "D": "red",
    "L": "yellow",
    "R": "green"
  },
  "directions": ["U", "D", "L", "R", "S"],
  "timeout_remaining_secs": 58,
  "payload_digest": "98a729c9b97647796bd15265b66660e1f09fd20d5837b2077e8a1ecaeb0a52ea",
  "key_fingerprint": "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"
}
```
> **Security Invariant (`1P*`):** The expected answer (`"R"`), password length, whether the round is a Decoy Skip round, and the secret character (`"K"`) are strictly omitted from `ChallengeData`. Furthermore, `legend` is freshly permuted by CSPRNG/TRNG on every round (`4! = 24` mappings) and `DirectionPad` renders color-neutral directional buttons to defeat CCTV shoulder-surfing correlation.

### 3.3 SubmitResponse (`Opcode 8`)
```json
{
  "session_id": "sess-ea3f482b",
  "round": 1,
  "response": "R"
}
```
**Response (Success):**
```json
{
  "session_id": "sess-ea3f482b",
  "status": "Authorized",
  "message": "Challenge verification succeeded. Signing authorized."
}
```
**Response (Failure):**
```json
{
  "session_id": "sess-ea3f482b",
  "status": "Failed",
  "message": "Incorrect challenge response. Authorization denied."
}
```

### 3.4 GetSessionStatus (`Opcode 9`)
```json
{
  "session_id": "sess-ea3f482b"
}
```
**Response:**
```json
{
  "session_id": "sess-ea3f482b",
  "state": "Authorized",
  "payload_digest": "98a729c9b97647796bd15265b66660e1f09fd20d5837b2077e8a1ecaeb0a52ea",
  "created_at": 1795265671,
  "expires_at": 1795265731,
  "message": "Signing authorized"
}
```

### 3.5 CancelRequest (`Opcode 10`)
```json
{
  "session_id": "sess-ea3f482b"
}
```
**Response:**
```json
{
  "session_id": "sess-ea3f482b",
  "state": "Cancelled",
  "payload_digest": "98a729c9b97647796bd15265b66660e1f09fd20d5837b2077e8a1ecaeb0a52ea",
  "created_at": 1795265671,
  "expires_at": 1795265731,
  "message": "Session has been cancelled by caller"
}
```

---

## 4. Single-Use Authorization Consumption

When `Opcode 5` (`Sign`) is received:
1. The signer validates that an active session exists in state `Authorized`.
2. The signer compares `Sha256(data)` with `session.payload_digest`. Any tampering or mismatch results in `SignerError::PayloadMismatch`.
3. The signer executes `ed25519-dalek` signature generation with the isolated private key.
4. **Atomic Invalidation:** Inside the critical section lock, `session.state` immediately transitions to `Completed`.
5. Any subsequent `Sign` request attempting to reuse the session fails with `SignerError::AuthorizationConsumed`.
