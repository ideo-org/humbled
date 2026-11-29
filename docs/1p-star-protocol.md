# 1P* Protocol Specification — Hardened Multi-Round Visual Authentication

- **Version:** 1.0 (Implemented on Humbled v0.7+ / post-`95f2142`)
- **Supersedes:** Base 1P Protocol ([`1p-whitepaper.pdf`](1p-whitepaper.pdf))
- **Status:** Implemented & Verified
- **Related Audit:** [Security Audit 001](audit/001-1p-protocol-security-audit.md) | [Remediation Verification 002](audit/002-1p-star-remediation-verification.md)

---

## 1. Motivation & Evolution from 1P to 1P*

The original **1P (1-Letter Password)** protocol introduced a zero-knowledge, Solver-Verifier visual authentication model where the secret never leaves the trusted Verifier (`humbled-signer` / Baochip Dabao enclave). However, adversarial security review of the baseline implementation (commit `95f2142`) identified five practical vulnerabilities:

1. **Rapid Physical Brute-Force:** Default difficulty $d = 1$ with a flat 2-second throttle allowed exhaustive guessing of 25 combinations in ~50 seconds if a hardware token was stolen.
2. **CCTV / Surveillance 1:1 Legend Bijection:** A static color-to-direction mapping (`yellow=U`, `green=D`, `blue=R`, `red=L`) coupled with color-coded directional keypad buttons allowed an observer watching button presses to intersect 16-character color buckets across 2–3 sessions and recover the secret character.
3. **Uniform Difficulty Across Privileges:** Administrative configuration and SSH signing shared identical 1-round difficulty, with no admin-token gate on protocol policy updates.
4. **Flat Throttling Without Lockout:** Attackers could sustain 30 attempts/minute indefinitely.
5. **Password Length Leakage:** Deterministic round counts without absent-character decoys could expose password length.

**1P\*** preserves the core zero-knowledge Solver-Verifier invariant and UTF-8 universality of 1P while hardening every layer against physical theft, full camera surveillance, and brute-force attacks.

---

## 2. Protocol Architecture

### 2.1 System Roles & Direct USB / ESP32 Topology

- **Verifier (Trusted Enclave):** `humbled-signer` (hosted Xous microkernel or Baochip-1x Dabao silicon over USB CDC-ACM). Holds the secret password $P = [c_0, c_1, \dots, c_{L-1}]$ ($1 \le L \le 64$), hardware TRNG (`DabaoTrng`), monotonic OWC (`DabaoOwc`), and Ed25519 signing keys.
- **Coordinator (`humbled-agent` / `apps/web/server.py`):** Relays opaque `HMBL` frames and attaches server-side RFC 6238 TOTP codes without ever exposing TOTP seeds or 1P\* secrets to the browser.
- **Untrusted Display / Input Client (`apps/web2` / ESP32 SPIFFS):** Renders the ephemeral 64-character colored grid and the round's rotated legend, then submits only a single direction token (`U`, `D`, `L`, `R`, `S`).

---

## 3. Core 1P* Mechanisms

### 3.1 Per-Round TRNG Legend Rotation (`generate_rotated_legend`)

In every round $r \in \{1, \dots, n\}$, the Verifier draws randomness from `DabaoTrng` to generate a fresh random bijection $\pi_r$:

$$\pi_r : \{\text{yellow}, \text{green}, \text{blue}, \text{red}\} \xrightarrow{\text{random permutation}} \{\text{U}, \text{D}, \text{L}, \text{R}\}, \quad \pi_r(\text{skip}) = \text{S}$$

- The client UI (`ChallengeGrid.svelte`) has **zero hardcoded color-to-direction mappings**; it renders strictly from `challenge.legend` for the current round.
- The directional keypad (`DirectionPad.svelte`) is **strictly monochrome/color-neutral** so no visual color cue appears on input controls under camera observation.
- Even across consecutive rounds within the *same* session, the same color (e.g., `Emerald`) maps to completely different directions.

### 3.2 Arbitrary-Length Passwords with Cyclic Indexing & Decoy Rounds

Let password $P = [c_0, c_1, \dots, c_{L-1}]$ with $1 \le L \le 64$ arbitrary UTF-8 codepoints (ASCII, Emoji, CJK, Cyrillic, Greek, Arabic, Hebrew, Devanagari, or dynamic Unicode blocks).

For any session of $n$ rounds, round $r$ ($1$-indexed) always targets:

$$c_{\text{target}}(r) = P[(r - 1) \bmod L]$$

- **Example:** For password `"ha"` ($L = 2$) and $n = 3$ rounds:
  - Round 1 targets `'h'`
  - Round 2 targets `'a'`
  - Round 3 targets `'h'` (cyclic wrap-around)
- **Decoy Skip Rounds (`RoundSpec.is_decoy`):** When `decoy_rounds_enabled = true` and $n \ge 3$, `generate_round_schedule` marks a random subset of rounds (up to $\lfloor n / 4 \rfloor$ for SSH signing, $\max(1, \lfloor n / 3 \rfloor)$ for Admin) as decoy rounds:
  - On a decoy round, $c_{\text{target}}(r)$ is **strictly omitted** from the 64-character grid (replaced with another distinct character from the domain).
  - The Verifier expects `Skip` (`"S"`).
  - Because cyclic indexing is preserved ($c_{\text{target}}(r)$ remains $P[(r - 1) \bmod L]$), the human user never loses track of their password position—if the current character is absent from the grid, they press `Skip (X)`.
  - Observers cannot infer $L$ from round count or response sequences, and the decoy metadata is **never** sent in `ChallengeData`.

### 3.3 Per-Purpose Difficulty Profiles & Failure Escalation

1P\* separates low-frequency privileged operations from routine SSH signing using `DifficultyProfile`:

| Purpose | Min Rounds ($n_{\min}$) | Multiplier ($\mu$) | Base Throttle | Lockout Threshold | Lockout Duration |
|---|---|---|---|---|---|
| `SSH_SIGNING` | `3` | `1` | `2s` | `10` consecutive fails | `900s` (15 min) |
| `ADMIN_CONFIG` | `6` | `2` | `4s` | `5` consecutive fails | `1800s` (30 min) |
| `KEY_MANAGEMENT` | `8` | `3` | `4s` | `3` consecutive fails | `3600s` (1 hour) |

Effective rounds for a session are computed dynamically using recent failures $f_{\text{recent}}$ tracked inside a **3600-second (1-hour) sliding window**, with configurable round timeout $t_{\text{round}} \in [10, 60]$ seconds (default `60s/round`):

$$n = \min\Big(n_{\max},\; \max\big(n_{\min},\; L \cdot \mu\big) + f_{\text{recent}}\Big), \quad n_{\max} = 30$$

- `SSH_SIGNING` defaults to $n_{\min} = 3$ (range `1–30`; onboarding displays security warnings for `1–2` rounds pending upcoming Trusted Device & Passkey attestation).
- Each failed verification increments $f_{\text{recent}}$ (increasing the required rounds for subsequent attempts up to $30$ rounds, where $(1/5)^{30} \approx 1.07 \times 10^{-21}$).
- Wrong, consumed, or cancelled 6-digit device PIN claims are diverted into **constant-shape shadow sessions** (`ShadowSession`) that run all $n$ rounds and reject uniformly on the final round without leaking PIN validity or visual error details.
- A full successful verification resets both consecutive failures and $f_{\text{recent}}$ back to `0`.

### 3.4 Exponential Backoff & Adaptive Lockout (`ExponentialThrottle`)

1P\* replaces fixed 2-second pacing with `ExponentialThrottle`:

- **Base delay (0 consecutive failures):** $t_{\text{base}}$ (`2s` for SSH, `4s` for Admin) on round 1 or duplicate round submissions. Clean sequential round advances ($r > 1$ when consecutive failures $= 0$) proceed smoothly without inter-round friction for legitimate humans.
- **On consecutive failures ($k \ge 1$):**

$$\text{delay}(k) = \min\big(60\text{s},\; t_{\text{base}} \cdot 2^{\min(k, 6)}\big)$$

  - SSH progression: `2s -> 4s -> 8s -> 16s -> 32s -> 60s`
  - Admin progression: `4s -> 8s -> 16s -> 32s -> 60s`
- **Lockout:**
  - Reaching `lockout_threshold` triggers `SignerError::LockedOut` for `900s` (SSH) or `1800s` (Admin).
  - Reaching `20` consecutive failures triggers a `3600s` high-abuse security lockout and emits a `[SIMULATED HARDWARE EVENT] TAMPER_LOCKOUT` audit record.

---

## 4. Wire & REST Extensions

### 4.1 `ChallengeData` (`Opcode::GetChallenge = 0x07`, `Opcode::ClaimDeviceCode = 0x17`)

Adds per-round `legend` without revealing the target character, password length, or decoy status:

```json
{
  "session_id": "sess-56965a90",
  "challenge_id": "chal-a19f0211",
  "round": 1,
  "total_rounds": 3,
  "grid": "...",
  "color_groups": {
    "red": ["..."],
    "green": ["..."],
    "blue": ["..."],
    "yellow": ["..."]
  },
  "colors": {
    "red": "#EF4444",
    "green": "#10B981",
    "blue": "#3B82F6",
    "yellow": "#F59E0B"
  },
  "legend": {
    "yellow": "L",
    "green": "U",
    "blue": "R",
    "red": "D",
    "skip": "S"
  },
  "directions": ["U", "D", "L", "R", "S"],
  "timeout_remaining_secs": 180,
  "payload_digest": "...",
  "key_fingerprint": "SHA256:..."
}
```

### 4.2 Policy Introspection & Admin-Gated Mutation

| Opcode | Hex | Name | Auth Required | Purpose |
|---|---|---|---|---|
| `24` | `0x18` | `GetAuthPolicy` | None (non-secret metadata) | Returns `AuthPolicyInfo` (`protocol`, `legend_rotation`, effective rounds, recent failures, lockout remaining, decoy status) |
| `25` | `0x19` | `UpdateAuthPolicy` | **Valid `admin_token`** (from 6+ round `AdminAccess` session) | Updates `ssh_min_rounds`, `admin_min_rounds`, `decoy_rounds_enabled`, or rotates `new_password` (`1–64` chars) |

HTTP REST counterparts on both `humbled-agent` (`apps/agent/src/http_bridge.rs`) and `apps/web/server.py`:
- `GET /api/admin/policy`
- `POST /api/admin/policy` (requires `Authorization: Bearer <admin_token>` or JSON `token`; returns `401`/`403` otherwise)

---

## 5. Security Comparison: 1P vs. 1P*

| Security Property | Base 1P (`95f2142`) | 1P* (Hardened) |
|---|---|---|
| **Default SSH Challenge Keyspace** | $5^1 = 5$ (single round) | $5^3 = 125$ minimum, escalating with failures |
| **Default Admin/Config Keyspace** | $5^1 = 5$ | $5^6 = 15,625$ minimum, escalating with failures |
| **Legend Mapping** | Static 1:1 (`yellow=U`, etc.) | TRNG-shuffled per round (`generate_rotated_legend`) |
| **Keypad Color Leakage** | Color-coded direction buttons | Strictly monochrome / color-neutral buttons |
| **CCTV 2–3 Session Secret Recovery** | Vulnerable via bucket intersection | Defeated (per-round legend permutation + decoys) |
| **Throttle & Lockout** | Flat `2s`, unlimited retries | Exponential (`2s..60s`) + 15m/30m/1h lockouts |
| **Config Authorization** | No policy gating | 6+ round `ADMIN_CONFIG` challenge + `admin_token` |
| **Password Support** | Single char / fixed rounds | $1\text{–}64$ UTF-8 chars, cyclic + decoy Skip rounds |
