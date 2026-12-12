# ADR 0002: Capability Fragment URL (`#req=...&tok=...`) vs. Short Device Code for Browser-Mediated BLE Signing

- **Status:** Accepted
- **Date:** 2026-12-08
- **Authors:** Hiro, Humbled Contributors

## Context

Humbled supports two browser-assisted SSH authorization flows in [`apps/agent/src/lib.rs`](../../apps/agent/src/lib.rs):

1. **Local Signer / USB-C Mode (`ble_browser_mode = false`):** Opens `<web_ui_url>/oauth/device?code=<6-digit>` and displays a single-use 6-digit One-Time Device Code (`XXX-XXX`), which the browser exchanges via `POST /api/device/claim` ([`apps/agent/src/http_bridge.rs`](../../apps/agent/src/http_bridge.rs)).
2. **Browser-Mediated BLE Mode (`ble_browser_mode = true`, v1.1.0):** Auto-launches `<app_origin>/sign#req=<128-bit>&tok=<192-bit>` (with optional `&port=<local_port>`), while printing only the token-redacted URL `<app_origin>/sign#req=req-<32 hex>` to the terminal and session files (`HMB-2026-018`).

This raised a recurring design question: *Since `PendingSignRegistry` only holds a single active signing request at a time and the hardware is physically nearby, why does `/sign` pass a long `#req=...&tok=...` fragment instead of using a simple 4- or 6-digit code?*

## Decision

Keep the high-entropy URL fragment capability (`#req=<128-bit>&tok=<192-bit>`) as the primary mechanism for auto-launched Browser-Mediated BLE signing (`/sign`), while retaining the 6-digit device code flow (`/oauth/device`) for local USB-C / simulator sessions.

## Design Comparison: Why `#req=...&tok=...` vs. 4- or 6-Digit Codes

| Dimension | 4-Digit Code | 6-Digit Code (`/oauth/device`) | Fragment Capability (`#req=...&tok=...` on `/sign`) |
|---|---|---|---|
| **Entropy / Search Space** | $10^4$ (`10,000`) | $10^6$ (`1,000,000`) | `req`: 128-bit CSPRNG; `tok`: 192-bit CSPRNG |
| **Brute-Force Resistance over `127.0.0.1`** | Unsafe without strict attempt lockout (≤ 3 tries) | Requires single-use claim + attempt cap | Computationally infeasible within the 60s window |
| **Who holds the device transport?** | Local agent/signer | Local agent/signer (`TCP` / `USB-C`) | **Browser** (Web Bluetooth to ESP32/Dabao) |
| **Payload (`data_to_sign_b64`) delivery** | N/A (local signer already has it) | N/A (local signer already has it) | Browser must `GET /api/v1.1/pending?req=<id>` from `127.0.0.1` |
| **Cancellation / DoS protection** | Weak without claim token | Protected by backend session state | `POST /api/v1.1/sign-result` requires `Sha256(tok)` match (`submit_with_token`) |
| **Remote server exposure** | N/A | N/A | `#...` fragment is **never** sent to `app.humbled.ideomind.org` and is wiped via `history.replaceState` |
| **User friction (auto-open)** | Must type 4 digits | Zero-friction via `?code=`, or type 6 digits | Zero-friction (browser opens ready to sign) |

## Rationale

1. **In Web Bluetooth mode, the browser is the transport relay:** Unlike local USB-C mode where `humbled-agent` talks directly to `humbled-signer`, in BLE mode the browser owns the Web Bluetooth connection to the ESP32/Dabao. A 4- or 6-digit code on the local signer alone cannot hand `data_to_sign_b64` to the static web app or return the resulting Ed25519 signature back to OpenSSH.
2. **Single-slot correlation is not the reason `req` is 128-bit:** `PendingSignRegistry` (`Mutex<Option<PendingSignEntry>>`) only allows one active request at a time (`AG-03`). However, `GET /api/v1.1/pending?req=<id>` has no separate bearer auth, so `req` itself acts as an unguessable 128-bit capability (`HMB-2026-021`) preventing local scripts from enumerating or reading `data_to_sign_b64`.
3. **`tok` prevents local cancellation DoS:** Even though the agent strictly verifies the Ed25519 signature (`verify_ssh_ed25519_signature`) so an attacker cannot forge a signature, `tok` prevents another local process or tab from calling `POST /api/v1.1/sign-result` with `cancelled: true` to abort an active SSH login.
4. **Why the terminal shows only `#req=...`:** Per `HMB-2026-018` ([`005-v1.1.0-ble-wireless-audit.md`](../audit/v1/005-v1.1.0-ble-wireless-audit.md)), `&tok=...` is intentionally redacted from terminal logs and `.ai/humbled_active_session.json` / `~/.humbled/active_session.json`, and passed only directly to the OS browser launcher.

## Alternatives Considered

- **Replace `#req=...&tok=...` with a 4-digit code:** Rejected. `10,000` combinations is too small for an unauthenticated `127.0.0.1` HTTP endpoint without aggressive lockout, and adds unnecessary typing when the browser is already auto-launched.
- **Replace `#req=...&tok=...` with a 6-digit code on `/sign`:** Deferred. Supporting manual 6-digit entry on `/sign` (e.g., when opening `/sign` on a separate device or without auto-launch) is viable, but would require adding a dedicated single-use, brute-force-locked `POST /api/v1.1/claim` endpoint (mirroring `/api/device/claim`) that burns the session after 3–5 failed guesses and exchanges the code for `{ req_id, token, data_to_sign_b64 }`.
- **Pass `req` and `tok` in `?query=` parameters:** Rejected. Query strings are transmitted to the static hosting server and retained in server/proxy access logs and browser history.

## Consequences

- Auto-launched BLE signing remains zero-typing and resistant to local enumeration/cancellation DoS without requiring a backend database on `app.humbled.ideomind.org`.
- Manual code entry is only supported in local signer mode (`/oauth/device`); `/sign` currently requires both `req` and `tok` in the URL fragment (`parseSignFragment`).
- If manual code entry is needed for `/sign` in the future, it must be implemented via a rate-limited, attempt-capped `POST /api/v1.1/claim` exchange rather than shortening `req` or `tok`.
