# Humbled Wire Framing Protocol Specification (v0.2)

The Humbled Wire Framing Protocol (`HMBL`) defines the strongly-typed binary transport layer between the host operating system (SSH agent adapter, CLI tools, web server) and the isolated microkernel signing environment (hosted Xous or physical Dabao enclave).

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
| `Opcode` (Req) / `Status` (Resp) | 1 byte | uint8 | In requests: Opcode (0–10). In responses: Status (`0x00` = Ok, `0x01` = Error). |
| `Request ID` | 4 bytes | uint32 | Monotonically incrementing correlation identifier echoed back in the response. |
| `Payload Length` | 4 bytes | uint32 | Length in bytes of the following payload (`0` to `65536`). Payloads exceeding `65536` are rejected with `PayloadTooLarge`. |

---

## 2. Complete Opcode Reference (v0.2)

| Opcode | Hex | Name | Payload (Request) | Payload (Response) | Description |
|---|---|---|---|---|---|
| 0 | `0x00` | `Ping` | Arbitrary bytes | Echoed bytes | Connection verification / loopback ping |
| 1 | `0x01` | `GetVersion` | Empty | JSON `VersionInfo` | Service name, version, tagline, and banner |
| 2 | `0x02` | `GetCapabilities` | Empty | JSON `CapabilitiesInfo` | Supported algorithms and payload limits |
| 3 | `0x03` | `GenerateEphemeralIdentity`| JSON `comment` | JSON `PublicKeyInfo` | Creates fresh in-memory Ed25519 identity |
| 4 | `0x04` | `GetPublicKey` | Empty | JSON `PublicKeyInfo` | Returns public key, authorized_keys line, and fingerprint |
| 5 | `0x05` | `Sign` | Raw challenge / JSON | JSON `SignResponse` | Signs data (requires prior challenge authorization in v0.2) |
| 6 | `0x06` | `BeginSigningRequest` | JSON `BeginSigningRequestPayload` | JSON `BeginSigningResponsePayload` | Initiates visual challenge session for a signing request |
| 7 | `0x07` | `GetChallenge` | JSON `GetChallengePayload` | JSON `ChallengeData` | Retrieves visual 1P challenge data for a session |
| 8 | `0x08` | `SubmitResponse` | JSON `SubmitResponsePayload` | JSON `SubmitResponseResult` | Verifies user's submitted direction response |
| 9 | `0x09` | `GetSessionStatus` | JSON `SessionStatusPayload` | JSON `SessionStatusResponse` | Polls current status of signing session |
| 10 | `0x0A` | `CancelRequest` | JSON `CancelRequestPayload` | JSON `SessionStatusResponse` | Explicitly aborts an active signing session |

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
  "directions": ["U", "D", "L", "R", "S"],
  "timeout_remaining_secs": 58,
  "payload_digest": "98a729c9b97647796bd15265b66660e1f09fd20d5837b2077e8a1ecaeb0a52ea",
  "key_fingerprint": "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"
}
```
> **Security Invariant:** The expected answer (`"R"`) and secret character (`"K"`) are strictly omitted from `ChallengeData`. The client has zero mathematical ability to determine the correct response without prior knowledge of the secret character.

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
