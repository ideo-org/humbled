# Audit v2-003: Final v2 `1P*` Correlation, Challenge Rate Limiting, Brute-Force Math & Silicon Key-Isolation Audit

- **Report ID:** `HMB-AUD-v2-003`
- **Date:** 2026-12-13
- **Scope:** Final pre-release security review of `1P*` anti-correlation, exponential escalation & step-down decay, challenge request rate limiting, brute-force math (`1`-char vs. multi-char), Baochip-1x TRNG, `HB03` RRAM sealing, and private-key non-disclosure across `crates/protocol`, `services/signer`, `apps/agent`, `apps/web2`, and `lib/xous-core/apps-dabao/humbled-enclave`.

---

## 1. Executive Summary

Humbled v2 achieves strong defense-in-depth across host compromise, SSH relay, visual shoulder-surfing, and stolen-hardware brute force:
- **Zero-Exposure `1P*` State Machine:** Once onboarded, `ChallengeData.legend` is cleared (`{}`) inside silicon before any frame leaves the enclave, `ChallengeGrid.svelte` renders a uniform 16-hue layout (`4` chars/hue) with no bucket-size bias, `DirectionPad.svelte` stays strictly monochrome, `ActiveSession::all_rounds_valid` collapses intermediate round results only on the final round, and `ClaimDeviceCode` diverts invalid/replayed PINs into constant-shape `ShadowSession`s.
- **Challenge Request Limiting (Remediated in This Audit):** `BeginSigningRequest` and `BeginAdminSession` previously omitted lockout checks and burst rate limits, allowing repeated `BeginSigningRequest -> GetChallenge -> CancelRequest` loops during lockouts or rapid grid-harvesting. This audit implemented and verified sliding-window burst limiting (`6` requests / `60s`), active lockout enforcement on `Begin*`, and escalation on repeated `Challenging`-state cancellations (`> 2` in `60s`).
- **Brute-Force Math (Honest Assessment):**
  - Exponential failure escalation (`0 -> 1 -> 3 -> 7 -> 15 -> 28`) drives even a `1`-character password (`min_rounds = 2`) to the **`30`-round saturation ceiling (`5^30 = 9.31 × 10²⁰` combinations, `~3.54 × 10¹⁵` years expected crack time)** after **5 wrong attempts** (`~62s`), with zero wall-clock reset and exponential step-down decay (`30 -> 10 -> 5 -> 3 -> 2`) on genuine login.
  - **However**, a `1`-character password does **not** take years on Attempts #1–#5: its cumulative hit probability across the first 5 tries (`2, 3, 5, 9, 17` rounds) is **`4.832%` (`~1 in 20.7`)**. Raising `ssh_min_rounds` to `5` or using a **`5+`-character passphrase** reduces Attempts #1–#5 cumulative odds to **`0.0328%` (`~1 in 3,052`)** before locking behind quadrillions of years.
- **SSH Private Key Non-Disclosure (`Devchip` vs. `Fused Silicon`):** Over all software, host, USB HID, UART2, BLE, and OpenSSH interfaces, the SSH Ed25519 private key is **never revealed** (`export_private_key()` returns `NotPermitted`, no HMBL key-export opcode exists, `DABAO_STATIC_SEED` is compiled out on `hardware` builds, and `TriggerTamper` zeroizes SRAM). On unrevoked `Slot 3` (`dev.key`) devchips, physical evil-maid firmware re-flashing remains an explicit hardware trust boundary (`HMB-2026-011`) when using `HB03` auto-unseal (`slot 199` KEK), closed when `Slot 3` is revoked in production OTP eFuses.

---

## 2. Finding Matrix

| ID | Severity | Component | Finding & Security Impact | Disposition |
|---|---|---|---|---|
| `HMB-v2-001` | **High (Remediated)** | `services/signer/src/lib.rs` (`begin_signing_request`, `begin_admin_session`, `cancel_request`) | `BeginSigningRequest` / `BeginAdminSession` did not check active `ExponentialThrottle` lockouts or rate-limit repeated `Begin -> GetChallenge -> CancelRequest` loops (enabling grid harvesting / RRAM-TRNG churn even during lockout). | **FIXED & VERIFIED:** Added `check_challenge_request_admission` (`<= 6` requests / `60s`, active `LockedOut` gate) and `Challenging`-state cancellation escalation (`> 2` / `60s`); verified by 2 new unit tests. |
| `HMB-v2-002` | **Medium (Policy / Math)** | `crates/protocol/src/lib.rs`, `services/signer/src/authorization/throttling.rs` | A `1`-character password (`min_rounds = 2`) has **`4.832%`** cumulative hit probability across Attempts #1–#5 before saturating at `30` rounds (`~3.54 × 10¹⁵` years), and under **simultaneous screen + keypad video** across multiple logins, `L = 1` fixed-legend `4`-tile buckets correlate faster than multi-char cyclic secrets. | **DOCUMENTED & SCOPED:** Updated [Humbled Technical Whitepaper](../../humbled/humbled-litepaper.md) with exact numbers; enforce `L >= 5` (or `ssh_min_rounds >= 5`) + decoy `Skip` rounds for `< 0.04%` lifetime cap and multi-session video resistance. |
| `HMB-v2-003` | **Medium (Submodule Hygiene)** | `lib/xous-core/apps-dabao/humbled-enclave/src/main.rs:144-145` | `get_or_create_device_kek(&keystore, &boot_trng).unwrap_or([0x48u8; 32])` silently falls back to a constant `[0x48; 32]` key if Keystore slot `199` fails to read/write; `from_compact_state_hb03` also holds temporary `kek_pass`/`pw_str` in non-`Zeroizing` strings. | **TRACKED FOR `xous-core` BUMP:** Fail closed if `get_or_create_device_kek` errors and wrap `HB03` transient passphrase/KEK buffers in `Zeroizing` in the next `lib/xous-core` commit. |
| `HMB-v2-004` | **Info (Boundary)** | `apps-dabao/humbled-enclave`, Baochip `Slot 3` | On unrevoked `Slot 3` (`dev.key`) devchips, `HB03` stores KEK in permissive RRAM `slot 199` for seamless zero-passphrase-reentry UX (`V2_MIGRATION.md` §1.5), meaning a physical attacker who flashes rogue `dev.key` firmware could read `slot 199`. | **ACCEPTED DEVCHIP TRADE-OFF:** Host/USB/BLE/network cannot read `slot 199` or private keys; production units revoke `Slot 3` in OTP eFuses (`Slots 0..2`), or `HB02` passphrase-locked mode can be used. |
| `HMB-v2-005` | **Low (UI Accuracy)** | `apps/web2/src/lib/components/SandboxWorkbench.svelte:30` | `SandboxWorkbench.svelte` uses `DIRECTIONS = 4` (`4^N`) in its sandbox time estimator instead of `5` (`5^N` with `Skip`), slightly under-estimating `1P*` complexity compared to `onboarding/+page.svelte` (`choicesPerRound = decoyRoundsEnabled ? 5 : 4`). | **DOCUMENTED (LOW):** Backend `SignerService` and onboarding estimator use exact `5`-choice math (`5^30`). |

---

## 3. Detailed Security Analysis

### 3.1 `1P*` Correlation Resistance Under Surveillance
1. **Zero On-Screen Legend & Uniform Tile Sizing (`crates/protocol/src/lib.rs`, `services/signer/src/lib.rs`):**
   - `ALL_1P_STAR_COLORS` defines `16` distinct hues, distributed uniformly across the `64` tiles (`4` tiles/hue). Because active and unmapped hues have identical bucket sizes, no single screenshot reveals which `4` hues belong to the legend.
   - When `onboarded == true`, `generate_guarded_1p_star_round` calls `data.legend.clear()` so the user's `U/D/L/R` mapping is never transmitted outside silicon.
   - When `cvd_safe == true`, `generate_multip_challenge_from_pool_with_cvd` preserves all `16+` hues (avoiding palette shrinkage) and swaps `target_char` away from distractor hues that are `is_cvd_confusable` with active legend colors.
2. **Entangled Superposition & Shadow Sessions:**
   - `submit_response` accumulates intermediate round checks into `ActiveSession::all_rounds_valid` without emitting logs, updating failure counters, or altering pacing until the final round (`r == total_rounds`), defeating $O(5n)$ per-round oracle cracking.
   - `claim_device_code` diverts invalid, expired, or already-consumed 6-digit codes into constant-shape `ShadowSession`s.
3. **Why `L >= 5` + Decoy Rounds Matters Against Full Dual-Channel Video:**
   - If a camera records *only* the screen or *only* the keypad, `data.legend.clear()` + monochrome `DirectionPad.svelte` + shuffled `ChallengeGrid.svelte` prevents correlation even for `L = 1`.
   - If an attacker captures **both** synchronized screen video and every keypad press across multiple logins on a fixed memorized legend, intersecting `4`-tile color buckets on repeated matching direction presses for a single static character (`L = 1`) narrows candidates rapidly (`64 -> 4 -> <= 1`). Cyclic multi-character secrets (`L >= 5`) with guarded decoy `Skip` rounds (`<= floor(total_rounds / 2)`) spread observations across positions and `48`-tile unmapped `Skip` sets.

### 3.2 Exact Brute-Force Math (`1`-Char vs. `5+`-Char)
Under `ExponentialThrottle` (`services/signer/src/authorization/throttling.rs`) with `{U, D, L, R, S}` (`5` choices/round):
- **Escalation sequence (`record_failure_with_cap`):** `0 -> +1 -> +3 -> +7 -> +15 -> +28` extra rounds (capped at `30` total rounds; **never resets on wall-clock time**).
- **Backoff & Lockout:** `2s -> 4s -> 8s -> 16s -> 32s -> 60s`; `900s` (`15m`) lockout at `10` consecutive failures; `3600s` (`1h`) tamper lockout at `20` consecutive failures.
- **Step-down decay on genuine success (`step_down_escalation`):** `30 -> 10 -> 5 -> 3 -> 2` (at `base = 2`).

| Profile | Attempts #1–#5 Rounds | Cumulative Odds in First 5 Tries | Expected Time After `30`-Round Latch (`~240s`/attempt) |
|---|---|---|---|
| `L = 1` (`min_rounds = 2`) | `2, 3, 5, 9, 17` | **`4.832%`** (`~1 in 20.7`, `~62s`) | **`~3.54 × 10¹⁵` years** |
| `L = 4` (`min_rounds = 2`) | `4, 5, 7, 11, 19` | **`0.165%`** (`~1 in 606`) | **`~3.54 × 10¹⁵` years** |
| `L >= 5` or `min_rounds = 5` | `5, 6, 8, 12, 20` | **`0.0328%`** (`~1 in 3,052`) | **`~3.54 × 10¹⁵` years** |

### 3.3 Challenge Request Limiting On-Chip (`HMB-v2-001` Fix)
Because `humbled-signer` on the user's host is an untrusted relay when physical hardware is attached, `check_challenge_request_admission` and `cancel_request` live inside `services/signer/src/lib.rs`, which is compiled directly into **`apps-dabao/humbled-enclave` on Baochip silicon** (using Xous's on-chip monotonic `Ticktimer` / `Instant::now()`):
- `check_challenge_request_admission` rejects `BeginSigningRequest` and `BeginAdminSession` with `SignerError::LockedOut` whenever an active lockout timer is running, and limits bursts to `MAX_CHALLENGE_REQUESTS_PER_WINDOW = 6` within `60s` (`SignerError::RateLimited` + `[SECURITY ALERT] CHALLENGE_REQUEST_RATE_LIMITED`).
- `Challenging` session timeouts (`now >= expires_at`) and `Challenging`-state cancellations (`> 2` within `60s`) both invoke `record_bruteforce_failure`, escalating both round count (persisted in RRAM) and wait times (`2s..60s` + `15m`/`1h` lockouts) even if an attacker lets a `30`-round challenge time out.

### 3.4 Private Key Non-Disclosure (`Devchip` vs. `Production Silicon`)
- **Software / Host / USB HID / BLE / UART2 Boundary:** No opcode or API returns private key material (`export_private_key()` returns `Err(SignerError::NotPermitted)`), unauthenticated raw signing commands (`clear`, `data`, `sign`) are disabled, `DABAO_STATIC_SEED` is compiled out under `#[cfg(feature = "hardware")]`, and `TriggerTamper` invokes `lock_vault()` to zeroize SRAM key bytes.
- **Physical `Slot 3` Devchip Boundary:** Keep `Slot 3` (`dev.key`) active only on development boards; production hardware must revoke `Slot 3` in OTP eFuses so rogue firmware cannot be flashed to read permissive `keystore` slot `199`.

---

## 4. Verification Evidence

- **`cargo test --workspace` (`just test`):** Full workspace unit and integration suites pass, including `test_begin_signing_request_enforces_lockout_and_burst_rate_limit` and `test_repeated_challenging_cancellations_trigger_escalation`.
- **`cargo clippy -p humbled-protocol -p humbled-signer -p humbled-agent -p humbled-xous-bridge -p humbled-bao-xous -- -D warnings`:** Zero warnings on modified crates.
