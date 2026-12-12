# Security Audit Report 001 — Base 1P Protocol & Web2 Authorization

- **Audit ID:** `HMB-AUDIT-001`
- **Date:** 2026-11-28
- **Audited Repository Commit:** `95f2142220732b76c5f0dc9bfc5888c4656b86dd` (`95f2142`)
- **Related Prior Milestones:** `a234de6` (`v0.7.0`), `94aac97` (Baochip Dabao USB serial)
- **Scope:**
  - Protocol specification: [`docs/protocols/1p-whitepaper.pdf`](../../protocols/1p-whitepaper.pdf)
  - Wire & challenge engine: `crates/protocol/src/lib.rs`
  - Signer & throttling: `services/signer/src/lib.rs`, `services/signer/src/authorization/throttling.rs`, `services/signer/src/main.rs`
  - Browser challenge UI & settings: `apps/web2/src/lib/components/ChallengeGrid.svelte`, `apps/web2/src/lib/components/DirectionPad.svelte`, `apps/web2/src/routes/configuration/+page.svelte`, `apps/web2/src/routes/settings/+page.svelte`
  - HTTP coordinator bridges: `apps/agent/src/http_bridge.rs`, `apps/web/server.py`

---

## Executive Summary

An internal adversarial review of Humbled at commit `95f2142` confirmed that while Ed25519 key isolation, atomic single-use device PIN burning (`DabaoOwc`), payload digest binding, and RFC 6238 TOTP augmentation worked as designed, the underlying **1P visual authentication layer** had **five structural security weaknesses** under physical theft and camera surveillance threat models.

| Finding ID | Severity | Title | Status |
|---|---|---|---|
| `HMB-2026-001` | **CRITICAL** | Static 1:1 Color-to-Direction Legend & Keypad Color Coupling (CCTV Attack) | Remediated in [002](002-1p-star-remediation-verification.md) |
| `HMB-2026-002` | **HIGH** | Single-Round Physical Brute-Force Feasibility (~50s Exhaustion) | Remediated in [002](002-1p-star-remediation-verification.md) |
| `HMB-2026-003` | **HIGH** | Missing Stronger Authorization & Policy Gating for Config / Admin | Remediated in [002](002-1p-star-remediation-verification.md) |
| `HMB-2026-004` | **MEDIUM** | Flat 2-Second Throttling Without Exponential Backoff or Lockout | Remediated in [002](002-1p-star-remediation-verification.md) |
| `HMB-2026-005` | **MEDIUM** | Password Length Inference Without Decoy Rounds | Remediated in [002](002-1p-star-remediation-verification.md) |

---

## Detailed Findings

### `HMB-2026-001` [CRITICAL] — Static 1:1 Color-to-Direction Legend & Keypad Color Leakage

- **Affected Locations (at `95f2142`):**
  - `crates/protocol/src/lib.rs` (`default_direction_legend`: fixed `yellow -> U`, `green -> D`, `blue -> R`, `red -> L`)
  - `services/signer/src/lib.rs` (`SignerInner.direction_legend` initialized once and reused for every session and round)
  - `apps/web2/src/lib/components/ChallengeGrid.svelte` (hardcoded `mapping` array and `colorThemes` `dirName` strings)
  - `apps/web2/src/lib/components/DirectionPad.svelte` (`text-amber-400` on `Up`, `text-emerald-400` on `Down`, `text-sky-400` on `Right`, `text-red-400` on `Left`)
- **Attack Scenario (Full CCTV / Shoulder-Surfing):**
  1. An attacker observing via CCTV or local HTTP inspection records the 64-character `color_groups` sent to the UI.
  2. Because the legend is fixed (`Up` is always `Yellow`) and the keypad buttons themselves display matching colors, observing a single directional keystroke immediately identifies which 16-character color bucket contains the secret.
  3. Across just 2–3 observed sessions, intersecting the 16-character candidate sets narrows $64 \to 16 \to 4 \to 1$, recovering the secret character with high probability.
- **Root Cause:** No per-round randomization of the color-to-direction mapping and static color coding on the directional input pad.
- **Recommendation:** Rotate the legend via hardware TRNG (`DabaoTrng`) on every single round, transmit the round's ephemeral legend dynamically, remove all hardcoded mappings from `ChallengeGrid.svelte`, and make `DirectionPad.svelte` strictly color-neutral.

---

### `HMB-2026-002` [HIGH] — Single-Round Physical Brute-Force Feasibility

- **Affected Locations (at `95f2142`):**
  - `services/signer/src/lib.rs` (`min_rounds: 1, max_rounds: 1`)
  - `services/signer/src/main.rs` (`--secret-char` launched single-round 1P)
- **Attack Scenario (Stolen Hardware):**
  - When a Baochip Dabao / workstation session is physically accessible with default 1-round settings, each attempt guesses from 5 inputs (`U/D/L/R/S`) with $20\%$ success probability per attempt.
  - Even with a 2-second throttle, exhausting all 25 combinations for $r = 2$ takes ~50 seconds, and at $r = 1$ an attacker succeeds in an average of ~3 attempts (< 10 seconds).
- **Recommendation:** Upgrade the default protocol to multi-round **1P\*** ($n \ge 3$ for SSH signing, $n \ge 6$ for Admin/Config) even for 1-character passwords via cyclic indexing.

---

### `HMB-2026-003` [HIGH] — Missing Stronger Authorization & Policy Gating for Config / Admin

- **Affected Locations (at `95f2142`):**
  - `services/signer/src/lib.rs` (`begin_admin_session` used the exact same `min_rounds = 1` as `begin_signing_request`)
  - `apps/web2/src/routes/configuration/+page.svelte` & `settings/+page.svelte` (no dedicated admin-token-protected protocol difficulty / credential configuration endpoint)
- **Risk:** Compromising a single low-difficulty session or reaching the local web UI exposed configuration surfaces without higher-assurance multi-round authentication or admin token verification on policy mutations.
- **Recommendation:** Enforce distinct per-purpose `DifficultyProfile` tiers (`ADMIN_CONFIG` requiring $\ge 6$ rounds and $2 \times \text{password\_len}$ scaling) and introduce `Opcode::GetAuthPolicy` / `Opcode::UpdateAuthPolicy` where mutations strictly require a valid `admin_token`.

---

### `HMB-2026-004` [MEDIUM] — Flat Attempt Throttling Without Exponential Backoff or Lockout

- **Affected Locations (at `95f2142`):**
  - `services/signer/src/authorization/throttling.rs` (`BackendThrottle` enforced a constant `MIN_VERIFICATION_INTERVAL = 2000ms` with no failure counter or lockout)
- **Risk:** An automated or physical attacker could sustain 30 guesses per minute indefinitely without triggering escalating delays, round inflation, or temporary/tamper lockouts.
- **Recommendation:** Implement `ExponentialThrottle` ($t_{\text{base}} \cdot 2^k$ capped at `60s`), track recent failures in a 1-hour sliding window to dynamically increase challenge round counts, and enforce purpose-specific lockouts plus a 20-failure high-abuse alert.

---

### `HMB-2026-005` [MEDIUM] — Password Length Inference Without Decoy Rounds

- **Affected Locations (at `95f2142`):**
  - `crates/protocol/src/lib.rs` (`generate_multip_challenge` always embedded the target character in every round when called sequentially)
- **Risk:** If round counts or round-to-round character repetitions mirror password length $L$, observers may infer $L$ over repeated sessions.
- **Recommendation:** Combine cyclic password indexing with randomly scheduled decoy rounds (`RoundSpec.is_decoy`) that omit the target character and expect `Skip (S)`, keeping decoy status hidden from client responses.

---

## Scope Boundaries & Disclosure Notes

1. **Software Enclave Simulation vs. Physical Silicon:** Unless `--hardware` is attached to physical Baochip-1x / Dabao silicon, `DabaoTrng`, `DabaoRram`, `DabaoOwc`, and `DabaoTamper` execute inside the hosted Rust enclave model (`services/signer/src/dabao_enclave.rs`).
2. **Direct USB Serial Mode:** Simplified development topologies connecting a MacBook/Linux host directly to Baochip Dabao over USB CDC-ACM (`/usb`) without an ESP32 LCD rely on the host browser display for rendering the grid and per-round legend; host compromise of the display DOM remains out of scope of a display-coupled client, though private keys and 1P\* secrets never leave the enclave.
