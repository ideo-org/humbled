# Humbled Client Contract Specification (v0.3)

**Version:** 0.3.0  
**Status:** Authoritative  
**Audience:** Client implementers (`apps/web`, `apps/web2`), bridge builders (`firmware/esp32-web-bridge`, `sim/esp32`), and security auditors.

---

## 1. Overview & Principles

Humbled enforces a strict single-authority model:
> **"Your laptop can ask. The chip decides."**

- **Multiple Clients & Hosting Targets:** Supported clients (`apps/web`, `apps/web2`) and hosting targets (VM local host, ESP32 static web server) present the challenge, collect physical or visual response inputs, and render status.
- **One Authoritative Backend:** The Humbled signer microkernel (running in Bao/Xous simulation or Dabao secure hardware) maintains exclusive ownership of cryptographic identities, challenge generation, response verification, session lifecycle, and signature production.
- **Zero Delegation of Signing or Verification:** No browser client and no intermediate bridge ever stores private keys, receives expected challenge answers, or decides authentication outcomes.

---

## 2. Wire Protocol Framing (`HMBL`)

Communication between host adapters/bridges and the signer uses the framed binary `HMBL` protocol over TCP, named pipes, or Unix domain sockets.

### 2.1 Header Format (14 Bytes Big-Endian)

| Offset | Type | Field | Description |
|---|---|---|---|
| 0..3 | `[u8; 4]` | `magic` | Fixed ASCII `HMBL` (`0x48 0x4D 0x42 0x4C`) |
| 4 | `u8` | `version` | Protocol version (`1`) |
| 5 | `u8` | `opcode_or_status` | Request opcode (`0..22`) / Response status (`0`=OK, `1`=Error) |
| 6..9 | `u32` | `req_id` | Monotonic request correlation identifier |
| 10..13 | `u32` | `payload_len` | Byte length of payload body ($\le 65536$ bytes) |

### 2.2 Protocol Bounds & Error Behavior
- **Maximum Payload Length:** `65536` bytes (64 KB). Any message exceeding this limit is rejected with `PayloadTooLarge`.
- **Unsupported Version:** Signer verifies `version == 1`. Requests with `version != 1` are rejected with `UnsupportedVersion`.
- **Invalid Magic:** Non-`HMBL` messages immediately terminate the connection with `InvalidMagic`.

### 2.3 Opcode Table

| Opcode | Name | Direction | Payload Schema | Description |
|---|---|---|---|---|
| 0 | `Ping` | Req / Resp | Empty | Connection health probe |
| 1 | `GetVersion` | Req / Resp | Empty $\rightarrow$ `VersionInfo` | Returns daemon version & tagline |
| 2 | `GetCapabilities` | Req / Resp | Empty $\rightarrow$ `Capabilities` | Query hardware & signing capabilities |
| 3 | `GenerateIdentity` | Req / Resp | Empty $\rightarrow$ `PublicKeyInfo` | Generate or rotate ephemeral key |
| 4 | `GetPublicKey` | Req / Resp | Empty $\rightarrow$ `PublicKeyInfo` | Retrieve public key & authorized_keys entry |
| 5 | `Sign` | Req / Resp | Sign payload $\rightarrow$ Signature | Request raw Ed25519 signature |
| 6 | `BeginSigningRequest` | Req / Resp | `BeginRequest` $\rightarrow$ `ChallengeData` | Agent starts visual challenge session |
| 7 | `GetChallenge` | Req / Resp | `{ "session_id": string }` | Client polls active challenge |
| 8 | `SubmitResponse` | Req / Resp | `SubmitResponsePayload` | Client submits directional answer (`U, D, L, R, S`) |
| 9 | `GetSessionStatus` | Req / Resp | `{ "session_id": string }` | Query current lifecycle state |
| 10 | `CancelRequest` | Req / Resp | `{ "session_id": string }` | Cancel active session |

---

## 3. Client HTTP / REST Bridge API

Web clients interact through a loopback HTTP bridge (`apps/web/server.py` or `sim/esp32/runner.py`), exposing JSON endpoints.

### 3.1 `GET /api/info`
Returns microkernel software version and authorized public key.
- **Request:** Empty query and body.
- **Response Schema:**
```json
{
  "ok": true,
  "version": {
    "name": "humbled-signer",
    "version": "0.3.0",
    "tagline": "Your laptop can ask. The chip decides.",
    "banner": "DEVELOPMENT MODE — AUTOMATIC SIGNING — EPHEMERAL TEST IDENTITY"
  },
  "public_key": {
    "algorithm": "ssh-ed25519",
    "authorized_keys_line": "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIIUUz0XB/pxSgYAyKDnMqRlYkRCmOF9fqqAarUABfYyJ dabao@humbled-chip",
    "fingerprint": "SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U"
  }
}
```

### 3.2 `GET /api/challenge?session=<session_id>`
Fetches the active challenge and scrambled color groups.
- **Query Parameter:** `session` (string, optional if only one active session exists).
- **Response Schema:**
```json
{
  "ok": true,
  "data": {
    "session_id": "sess-796b6f7b",
    "round": 1,
    "total_rounds": 2,
    "payload_digest": "16cbd2da906942a48fb2edd009b5d02bf2d29e38aeb2c28e3ebab3b4225ac75b",
    "color_groups": {
      "red": ["K", "M", "3", "7"],
      "green": ["A", "F", "P", "X"],
      "blue": ["B", "L", "9", "2"],
      "yellow": ["C", "R", "W", "5"]
    },
    "expires_in_secs": 60,
    "created_at": 1795300713
  }
}
```
*Note:* `total_rounds` indicates the total number of challenge rounds configured for this signing session (default `1` for legacy 1P).

### 3.3 `POST /api/response`
Submits directional input for verification.
- **Request Headers:** `Content-Type: application/json`
- **Request Body:**
```json
{
  "session_id": "sess-796b6f7b",
  "round": 1,
  "response": "U"
}
```
*Valid `response` values:* `"U"` (Up/Yellow), `"D"` (Down/Green), `"R"` (Right/Blue), `"L"` (Left/Red), `"S"` (Skip). (Full v0.5–v0.7 opcode extensions `11..22` for TOTP admin, multi-key management, and Dabao telemetry are documented in [protocol.md](../protocols/protocol.md) and [architecture.md](architecture.md).)

- **Multi-P Intermediate Success (Advancing to Next Round):**
When `round < total_rounds` and the submitted response is correct, the microkernel advances to the next round, regenerates the scrambled character distribution, and returns status `"Challenging"`:
```json
{
  "ok": true,
  "data": {
    "session_id": "sess-796b6f7b",
    "round": 2,
    "status": "Challenging",
    "message": "Round 1 passed. Advancing to round 2."
  }
}
```
The client immediately re-fetches or renders the updated challenge for round 2.

- **Final Success Response (All Rounds Completed):**
```json
{
  "ok": true,
  "data": {
    "session_id": "sess-796b6f7b",
    "status": "Authorized",
    "message": "Challenge verification succeeded. Signing authorized."
  }
}
```
- **Failure Response (Incorrect Answer on Any Round):**
```json
{
  "ok": true,
  "data": {
    "session_id": "sess-796b6f7b",
    "status": "Failed",
    "message": "Incorrect challenge response. Authorization denied."
  }
}
```

### 3.4 `POST /api/cancel`
Cancels an active authorization request.
- **Request Body:** `{"session_id": "sess-796b6f7b"}`
- **Response Schema:**
```json
{
  "ok": true,
  "data": {
    "session_id": "sess-796b6f7b",
    "state": "Cancelled",
    "message": "Session has been cancelled by caller"
  }
}
```

### 3.5 `GET /api/status?session=<session_id>`
Polls the session lifecycle state.
- **Response Schema:**
```json
{
  "ok": true,
  "data": {
    "session_id": "sess-796b6f7b",
    "status": "Authorized",
    "state": "Authorized"
  }
}
```

---

## 4. Session Lifecycle States

```
                ┌───────────────┐
                │     Idle      │
                └───────┬───────┘
                        │ BeginSigningRequest (ssh auth challenge)
                        ▼
                ┌───────────────┐
   ┌───────────►│  Challenging  ├───────────┐
   │            └───────┬───────┘           │
   │                    │                   │
   │ SubmitResponse     │ CancelRequest     │ Timeout (>60s)
   │ (Round N < Max)    ▼                   ▼
   │            ┌───────────────┐   ┌───────────────┐
   │            │   Cancelled   │   │    Expired    │
   │            └───────────────┘   └───────────────┘
   │
   │ SubmitResponse (Correct final)
   ├────────────────────────────────────────┐
   │                                        ▼
   │                                ┌───────────────┐
   │                                │  Authorized   │ (Single-use signature released)
   │                                └───────────────┘
   │
   │ SubmitResponse (Incorrect)
   ▼
┌───────────────┐
│    Failed     │ (Terminal rejection)
└───────────────┘
```

### Invariant Rules
1. **Single-Use Authorization:** An `Authorized` session can only produce exactly one cryptographic signature. Replaying or re-requesting a signature for an already consumed session returns `Error: Session already consumed`.
2. **Atomic Invalidation:** Any incorrect answer moves the session immediately to `Failed` and prevents signature generation.
3. **No Fallback:** Neither `humbled-agent` nor any bridge falls back to local signing keys if backend verification fails or times out.

---

## 5. Client Compatibility & Capability Matrix

| Feature / Behavior | `apps/web` (v0.2 Vanilla) | `apps/web2` (v0.3 SvelteKit) | Simulated ESP32 Host |
|---|---|---|---|
| **Technology Stack** | Vanilla HTML5 / ES6 / CSS3 | SvelteKit 5 + `@sveltejs/adapter-static` | C / ESP-IDF + SPIFFS |
| **Server Runtime Dependency** | None (Static files) | None (Static files) | None (Microcontroller flash) |
| **Flash Budget ($\le 1.5$ MB)** | Yes ($\sim 30$ KB) | Yes ($\sim 435$ KB / `27.65%`) | Yes (1.5 MB SPIFFS partition) |
| **Strict 404 (FR-08)** | Enforced | Enforced | Enforced |
| **Directional Visual Pad** | Yes (U, D, L, R, S) | Yes (Responsive buttons + Keyboard) | Served to client |
| **Live Challenge Polling** | 1.0s interval | 0.5s reactive polling | N/A (Relayed via bridge) |
| **Session Cancellation** | Supported | Supported | Relayed |
| **Direct URL Navigation** | Supported | Supported via SPA fallback | Supported via SPIFFS routing |
| **Diagnostic Headers** | `X-Humbled-Client: web` | `X-Humbled-Client: web2` | `X-ESP32-Simulation: true` |

---

## 6. Embedded Hosting Constraints (ESP32)

1. **Storage Budget:** The complete client bundle must fit within a `1.5 MB` flash partition (`storage.bin` SPIFFS).
2. **Buffer Limits:** The ESP32 bridge limits JSON payload parsing buffers to `64 KB` (`MAX_PAYLOAD_LEN`).
3. **No Dynamic Execution:** Microcontroller firmwares never execute client-side JavaScript; they serve raw octet-streams with accurate `Content-Type` headers and pass REST API queries to the backend.

---

## 7. Multi-P Cyclic Visual Password Engine

Humbled extends the baseline 1P (single-character) scheme into a multi-character password verification engine (**Multi-P**) with mathematical information-theoretic privacy:

### 7.1 Architecture & Modular Indexing
- A secret password $P$ consists of $L$ alphanumeric or symbol characters: $P = [c_0, c_1, \dots, c_{L-1}]$ where $L \ge 1$.
- A challenge session requires $R$ rounds ($R \ge 1$), which is configured independently on the microkernel.
- For each round $r \in \{1, \dots, R\}$, the microkernel deterministically selects target character $C_r$:
  $$C_r = P[(r - 1) \pmod L]$$

### 7.2 Information-Theoretic Password Length Privacy
1. **Uncertainty of Password Length ($L$):** An observer, shoulder-surfer, or bridge logger watching a user complete $R = 2$ rounds has no mathematical basis to deduce whether the password length $L$ is 1, 2, 8, or 32 characters.
   - If $L < R$ (e.g. password `"K"`, $L=1$, but $R=2$), round 1 tests `'K'`, and round 2 cycles back to `'K'`.
   - If $L = R$ (e.g. password `"K9"`, $L=2$, $R=2$), round 1 tests `'K'`, and round 2 tests `'9'`.
   - If $L > R$ (e.g. password `"K9#Alpha"`, $L=8$, $R=2$), round 1 tests `'K'`, and round 2 tests `'9'`, authenticating using the prefix without ever demanding the remaining characters.
2. **Independent Shuffling per Round:** In each round $r$, the visual grid scrambles all 16-64 characters across the 4 color buckets with fresh entropy from the hardware TRNG. Even if the target character is the same (e.g. cyclic repeat of `'K'`), its color bucket and directional vector change randomly between rounds.
3. **Exponential Brute-Force Resistance:**
   - Guessing success rate across $R$ rounds scales as $(1/4)^R$:
     - $R = 1 \implies 25\%$ (baseline 1P)
     - $R = 2 \implies 6.25\%$ ($1/16$)
     - $R = 3 \implies 1.56\%$ ($1/64$)
     - $R = 4 \implies 0.39\%$ ($1/256$)
   - Any single wrong directional input aborts the entire challenge and marks the session `Failed`.
