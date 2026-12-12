# Humbled Technical Whitepaper
### Hardware-Enforced Visual Presence (`1P*`) on Baochip-1x / Dabao Xous Silicon

- **Document Version:** `2.0.0` (`2026-12-13`)
- **License:** [GNU General Public License v3.0 (GPLv3)](../../LICENSE)
- **v2 Architecture & Bring-Up:** [`V2_MIGRATION.md`](../../V2_MIGRATION.md)
- **Protocol Specification:** [`docs/protocols/1p-star-protocol.md`](../protocols/1p-star-protocol.md)
- **Public Audit Registry:** [`docs/audit/README.md`](../audit/README.md) (`v1/001`–`v1/010`, `v2/001`–`v2/003`)

---

## 1. Abstract

Modern developer workstations cache unencrypted or unlock-once SSH private keys inside host memory (`ssh-agent`). Any malware or compromised process running as the user can silently request OpenSSH signatures against production servers or Git remotes without human awareness. Traditional tap-to-sign hardware tokens prevent key exfiltration, yet remain vulnerable to silent payload relay, terminal phishing, and brute-force or shoulder-surfing attacks if stolen.

**Humbled v2** eliminates host-extractable SSH private keys by running `ed25519-dalek::SigningKey` generation, **`HB03`** hardware-KEK RRAM vault sealing, hardware ring-oscillator TRNG entropy mixing, monotonic anti-rollback counters, and the **`1P*`** zero-knowledge visual authorization engine inside a standalone **Xous OS silicon enclave (`apps-dabao/humbled-enclave`)** on **Baochip-1x / Dabao** hardware. Every SSH signature is cryptographically bound to `Sha256(payload)` and released only after solving a multi-round `1P*` visual challenge (plus optional coordinator RFC 6238 TOTP) — with **zero passphrase re-entry after onboarding** (`HB03`), **challenge-request burst limiting**, **exponential round explosion on failure**, and **exponential step-down decay on genuine success**.

---

## 2. v2 Baochip-1x Silicon & Transport Architecture

In v2, Humbled moved out of the shared `dabao-console` text shell into a dedicated, swapless Xous OS process (`~1.17–1.20 MB` `apps.uf2`) modeled on [`RailBao`](../../.ai/references/RailBao/README.md):

| Layer | Hardware / Runtime Role | Repository Implementation |
|---|---|---|
| **Standalone Silicon Enclave (`humbled-enclave`)** | Isolated Xous process owning `1P*` state machine, `HB03` RRAM slots (`199..264`), `bao1x-hal-service` TRNG, USB HID loop (`5 ms` IN pacing), and `_humbled-enclave-uart2_` BLE listener | [`lib/xous-core/apps-dabao/humbled-enclave/src/main.rs`](../../lib/xous-core/apps-dabao/humbled-enclave/src/main.rs), [`keystore_store.rs`](../../lib/xous-core/apps-dabao/humbled-enclave/src/keystore_store.rs), [`firmware/bao-xous/src/lib.rs`](../../firmware/bao-xous/src/lib.rs) |
| **Enclave Cryptography, `HB03` Vault & Throttling** | Non-exportable Ed25519 keys (`export_private_key` -> `NotPermitted`), `HB03` Keystore KEK auto-unseal, NIST SP 800-90B `RCT`/`APT` TRNG health, DPA chaff passes, OWC anti-rollback, exponential escalation & challenge request limiting | [`services/signer/src/lib.rs`](../../services/signer/src/lib.rs), [`xous_enclave.rs`](../../services/signer/src/xous_enclave.rs), [`kdf_vault.rs`](../../services/signer/src/kdf_vault.rs), [`dabao_enclave.rs`](../../services/signer/src/dabao_enclave.rs), [`throttling.rs`](../../services/signer/src/authorization/throttling.rs) |
| **Protocol Core (`HMBL` v1, `HMBL-HID` v1 & `1P*`)** | Binary framing (`65,536` B payload ceiling), 64-byte USB HID chunking (`0x1D50:0x6197`, `UsagePage=0xF1D0`), 16-hue uniform grid + `cvd_safe` placement, cyclic `1–64` char UTF-8 domains, RFC 6238 TOTP | [`crates/protocol/src/lib.rs`](../../crates/protocol/src/lib.rs), [`crates/protocol/src/hid.rs`](../../crates/protocol/src/hid.rs), [`crates/protocol/src/totp.rs`](../../crates/protocol/src/totp.rs) |
| **Native SSH Agent & Relay (`humbled-agent`)** | Windows Named Pipe / POSIX Unix domain OpenSSH boundary, `GetPublicKey` fallback, serialized `signing_lock`, `PendingSignRegistry`, HTTP `:44556`/`:44557`/`:9999` | [`apps/agent/src/main.rs`](../../apps/agent/src/main.rs), [`apps/agent/src/lib.rs`](../../apps/agent/src/lib.rs), [`apps/agent/src/http_bridge.rs`](../../apps/agent/src/http_bridge.rs) |
| **ESP32 Wireless Bridge** | Untrusted BLE GATT ↔ UART2 relay (`PB13`/`PB14` @ `1,000,000` baud) + `sim/esp32/runner.py` (`localhost:8080`) | [`firmware/esp32-ble-bridge/src/main.cpp`](../../firmware/esp32-ble-bridge/src/main.cpp), [`sim/esp32/runner.py`](../../sim/esp32/runner.py) |
| **Web Console & WASM Sandbox (`apps/web2`)** | SvelteKit 5 + Chrome **WebHID** (`0x1D50:0x6197`), **Web Bluetooth**, `1P*` onboarding, offline PWA, and Rust WASM evaluation twin | [`apps/web2/src/lib/hid/transport.ts`](../../apps/web2/src/lib/hid/transport.ts), [`apps/web2/src/routes/onboarding/+page.svelte`](../../apps/web2/src/routes/onboarding/+page.svelte), [`crates/wasm-enclave/src/lib.rs`](../../crates/wasm-enclave/src/lib.rs) |

> **Trust Boundary (`humbled-signer` vs. Baochip `humbled-enclave`):** The host `humbled-signer` process is treated as an **untrusted** USB/TCP transport relay whenever physical hardware is attached (`--serial auto` / `hid`). All authoritative `1P*` controls — `ExponentialThrottle`, challenge-request rate limiting, `Challenging`-timeout escalation, `all_rounds_valid` superposition, `HB03` sealing, and Ed25519 signing — execute inside **`apps-dabao/humbled-enclave` on Baochip silicon** (which compiles `SignerService` directly into `apps.uf2`) using on-chip monotonic `Ticktimer` (`Instant::now()`) and hardware TRNG.
### Hardware TRNG, `HB03` RRAM Sealing & Zero Passphrase Disclosure
1. **Hardware Ring-Oscillator TRNG (`bao1x-hal-service` + `DabaoTrng`):**
   On boot and before every `HMBL` / `UART2` dispatch, `humbled-enclave` draws raw 32-bit entropy words from the Baochip-1x ring-oscillator TRNG (`Trng::get_u32`) and mixes them into `DabaoTrng` (`mix_hardware_entropy`), running continuous NIST SP 800-90B Repetition Count (`RCT_CUTOFF = 8`) and Adaptive Proportion (`APT_CUTOFF = 32` over `512`-sample windows) health checks plus SHA-256 accumulator reseeding every `128` words.
2. **`HB03` Hardware-KEK Auto-Unseal (Zero Passphrase Re-Entry):**
   Prior `HB02` designs forced users to type their plaintext `1P*` passphrase into a `/unlock` form after every chip reboot, contradicting `1P*`'s core non-disclosure invariant. **`HB03`** generates a 32-byte TRNG Device KEK in RRAM `HMBL_KEK_SLOT = 199` and seals both the Ed25519 seed (`PBKDF2-HMAC-SHA256` + `HKDF-SHA256` + `AES-256-GCM`) and the `1P*` secret across `HMBLB001` CRC-32 protected slots `200..264`. On reboot, `humbled-enclave` auto-unseals inside silicon SRAM without ever asking the user to type their passphrase again, while gating every SSH signature on full `1P*` visual collapse.

---

## 3. `1P*` Protocol: Anti-Correlation & Anti-Surveillance Design

Traditional 4-color `1P` leaks a static 1:1 color-to-direction legend under multi-session surveillance. **Humbled `1P*`** hardens visual authentication across four orthogonal layers:

1. **16-Hue Uniform Tile Distribution (Zero Bucket-Count Leakage):**
   [`crates/protocol/src/lib.rs`](../../crates/protocol/src/lib.rs) (`ALL_1P_STAR_COLORS`) distributes all 64 challenge characters uniformly across **16 visual hues** (4 characters per hue, plus optional `custom_*` colors). Because active and distractor hues have identical tile counts (`4` tiles each), a single screenshot reveals zero statistical clue about which 4 hues belong to the user's legend.
   - **Pre-Onboarding / Rotated Mode:** `generate_1p_star_legend` draws 4 active colors out of 16 via `DabaoTrng` on every round (`P(16, 4) = 43,680` round legends).
   - **Onboarded Memorized-Legend Mode:** The user maps their chosen 4 hues (`U`, `D`, `L`, `R`) once during `/onboarding` Step 2. During daily authentication (`onboarded == true`), **`ChallengeData.legend` is strictly cleared (`{}`) before leaving silicon** — the direction legend never appears on screen or in host RAM.
2. **`cvd_safe` Without Palette Shrinkage:**
   When `cvd_safe = true`, `generate_multip_challenge_from_pool_with_cvd` keeps all 16+ hues uniformly populated (never shrinking the grid to 4 colors) and swaps `target_char` out of any unmapped distractor color that is `is_cvd_confusable` with the user's active legend hues.
3. **Guarded `Skip (S)` Quota & Cyclic Multi-Character Passwords:**
   `generate_round_schedule` indexes $c_{\text{target}}(r) = P[(r - 1) \bmod L]$ ($1 \le L \le 64$ UTF-8 chars) and injects decoy `Skip` rounds (omitting $c_{\text{target}}$ from the grid). `generate_guarded_1p_star_round` caps total `Skip` rounds per session at $\lfloor R / 2 \rfloor$, guaranteeing **`0%` all-`Skip` blind guessing success**.
4. **Entangled Round Superposition (`all_rounds_valid`) & Anti-Oracle Shadow Sessions:**
   During intermediate rounds ($r < R$), `submit_response` folds round validity into `ActiveSession::all_rounds_valid` and advances smoothly to round $r + 1$ with identical latency and neutral status (`"Round r recorded. Proceeding to round r+1 of R."`) — emitting **zero logs, zero failure counters, and zero timing changes** until the final round $r = R$. Similarly, wrong or consumed 6-digit device codes in `ClaimDeviceCode` execute constant-shape `ShadowSession` flows.
5. **Surveillance & Bucket-Intersection Analysis (Honest Scope):**
   - Against an attacker who sees only the screen OR only the keypad, `data.legend.clear()` + monochrome [`DirectionPad.svelte`](../../apps/web2/src/lib/components/DirectionPad.svelte) + shuffled [`ChallengeGrid.svelte`](../../apps/web2/src/lib/components/ChallengeGrid.svelte) prevents learning the user's legend or secret.
   - Against a **full-video attacker recording BOTH the screen and every keypad tap across multiple sessions**, a **fixed memorized legend with `1`-character passwords (`L = 1`)** can be intersected via `4`-tile color buckets across 2–3 matching direction presses (`64 -> 4 -> <= 1`). Using a **multi-character passphrase (`L >= 5`) with decoy `Skip` rounds enabled** (or per-round rotated legends) spreads observations across distinct character positions and `48`-char unmapped `Skip` sets, preserving strong resistance even under repeated camera observation.

---

## 4. Enclave Security Limits, Challenge Request Limiting & Brute-Force Math

### 4.1 Enforced Hardware & Protocol Controls

| Primitive | Enforced Limit / Parameter | Implementation Reference |
|---|---|---|
| **TRNG Health Monitoring** | Ring-oscillator `bao1x-hal-service` + `DabaoTrng`; reseed every `128` words; NIST SP 800-90B `RCT_CUTOFF = 8`, `APT_CUTOFF = 32` (`512` window) | [`DabaoTrng` (`dabao_enclave.rs`)](../../services/signer/src/dabao_enclave.rs), [`humbled-enclave/src/main.rs`](../../lib/xous-core/apps-dabao/humbled-enclave/src/main.rs) |
| **RRAM DPA Masking & OWC** | `CHAFF_KEY_SLOTS = 16`, `NUISANCE_KEY_SLOTS = 8` rotated before signing; strictly non-decreasing `DabaoOwc` | [`DabaoRram` (`dabao_enclave.rs`)](../../services/signer/src/dabao_enclave.rs), [`DabaoOwc` (`services/signer/src/lib.rs`)](../../services/signer/src/lib.rs) |
| **Tamper Zeroization Lockdown** | `DabaoTamper` / `TriggerTamper` clears volatile `SigningKey` bytes (`lock_vault`), wipes `sealed_vault` + salt, and blocks signing until `ResetEnclave` | [`xous_enclave.rs`](../../services/signer/src/xous_enclave.rs), [`services/signer/src/lib.rs`](../../services/signer/src/lib.rs) |
| **Single Active Session Lock** | Rejects concurrent challenge creation with `SignerError::Busy` | [`begin_signing_request` (`services/signer/src/lib.rs`)](../../services/signer/src/lib.rs) |
| **Challenge Request Rate Limit & Lockout Gate** | Executed **on-chip in `humbled-enclave`**: `BeginSigningRequest` & `BeginAdminSession` enforce active lockouts (`SignerError::LockedOut`) and cap bursts at **`6` requests / `60s`** (`SignerError::RateLimited`); `> 2` `Challenging`-state cancellations / `60s` or `Challenging` timeouts trigger failure escalation | [`check_challenge_request_admission` (`services/signer/src/lib.rs`)](../../services/signer/src/lib.rs) |
| **Privilege Separation (`DifficultyProfile`)** | `SSH_SIGNING`: `min=2`, `30s/round` default, `2s` base, `10`-fail/`900s` lock; `ADMIN_CONFIG`: `min=6`, `4s` base, `5`-fail/`1800s` lock; `max_rounds=30` | [`DifficultyProfile` (`crates/protocol/src/lib.rs`)](../../crates/protocol/src/lib.rs) |
| **Exponential Escalation & Step-Down** | Failure penalty escalates **`0 -> 1 -> 3 -> 7 -> 15 -> 28`** (reaching `30` rounds in 5 misses); zero wall-clock reset; valid auth decays exponentially (`30 -> 10 -> 5 -> 3 -> 2`); `2s..60s` backoff + `3600s` tamper lock at `20` fails | [`ExponentialThrottle` (`throttling.rs`)](../../services/signer/src/authorization/throttling.rs) |

### 4.2 Exact Brute-Force Numbers (Honest Analysis: 1-Char vs. Multi-Char Passphrases)

Clean human logins incur **zero inter-round delay** after Round 1 (`check_admission_for_round` when `consecutive_failures == 0`). If an attacker steals the chip and guesses blindly across `{U, D, L, R, S}` ($5$ choices/round):

1. **Exponential Round Explosion on Failures:**
   `record_failure_with_cap` updates `recent_failures = (recent_failures * 2 + 1).min(max_escalation)`, producing extra rounds **`0 -> 1 -> 3 -> 7 -> 15 -> 28`**. Even for the shortest possible `1`-character password (`base = 2` rounds), required rounds explode across the first 5 wrong attempts:
   $$\text{Rounds per attempt} = 2 \;\xrightarrow{\text{fail 1}}\; 3 \;\xrightarrow{\text{fail 2}}\; 5 \;\xrightarrow{\text{fail 3}}\; 9 \;\xrightarrow{\text{fail 4}}\; 17 \;\xrightarrow{\text{fail 5}}\; \mathbf{30\text{ rounds (saturated)}}$$
2. **What Happens Before vs. After the 5-Failure Saturation Wall:**
   - **Critical Honesty Check for `L = 1` (`min_rounds = 2`):** An attacker does **not** know whether a `2`-round session is a `1`-char or `2`-char secret (and `Skip` decoys + `all_rounds_valid` superposition mask round structure). Purely mathematically, across Attempts #1–#5 (`2, 3, 5, 9, 17` rounds, taking `~62s` under `2s -> 4s -> 8s -> 16s -> 32s` backoff), the cumulative chance of a blind guess hitting is:
     $$P_{L=1}(\text{hit in first 5 tries}) = 5^{-2} + 5^{-3} + 5^{-5} + 5^{-9} + 5^{-17} = \mathbf{4.832\%}\text{ ($\approx 1$ in $20.7$)}$$
     *(Note: If an organization requires `< 0.1%` Attempt #1 resistance even for a 1-character secret, set `ssh_min_rounds >= 5` during onboarding, which lowers Attempts #1–#5 cumulative win odds to `0.0328%`.)*
   - **Once Attempts #1–#5 Miss (`95.17%` of attacks on `L = 1`, `99.97%` on `L >= 5`):**
     The enclave permanently latches at **`30` rounds** ($5^{30} = 9.31 \times 10^{20}$ combinations) with **zero 24-hour reset**. At an average pace of `~240s` per `30`-round probe (`60s` throttle backoff + `30 * 2s` interaction + amortized `3600s / 20` tamper lockout):
     $$T_{\text{avg}}(30\text{ rounds}) = \frac{5^{30}}{2} \times 240\text{ s} \approx 1.118 \times 10^{23}\text{ s} \approx \mathbf{3.54 \times 10^{15}\text{ years}}$$
     Waiting days, months, or decades never drops the round count back down — only a genuine successful authentication steps it down exponentially (`30 -> 10 -> 5 -> 3 -> 2` via `step_down_escalation`).

| Passphrase Profile ($n_{\text{base}}$) | Attempt #1 Odds ($5^{-n_{\text{base}}}$) | Attempts #1–#5 Cumulative Odds *(Before `30`-Round Wall)* | Expected Time After `30`-Round Latch (`~240s`/try) | Step-Down Recovery Path |
|---|---|---|---|---|
| **1-Char (`min_rounds = 2`)** | `4.00%` (`1 in 25`) | **`4.832%`** (`1 in 20.7`) | **`~3.54 × 10¹⁵` years** | `30 -> 10 -> 5 -> 3 -> 2` |
| **4-Char (`L = 4`)** | `0.16%` (`1 in 625`) | **`0.165%`** (`1 in 606`) | **`~3.54 × 10¹⁵` years** | `30 -> 11 -> 6 -> 5 -> 4` |
| **5+ Char (`L >= 5`, or `min_rounds = 5`)** | `0.032%` (`1 in 3,125`) | **`0.0328%`** (`1 in 3,052`) | **`~3.54 × 10¹⁵` years** | `30 -> 12 -> 7 -> 6 -> 5` |
| **6-Char / Admin (`min_rounds = 6`)** | `0.0064%` (`1 in 15,625`) | **`0.0065%`** (`1 in 15,380`) | **`~3.54 × 10¹⁵` years** | `30 -> 13 -> 8 -> 7 -> 6` |

---

## 5. Private Key Non-Disclosure: Devchip (`Slot 3`) vs. Fused Silicon

Humbled guarantees that **no SSH private key is ever revealed over any software, host, network, or wire interface** — including on developer boards:
- `SignerService::export_private_key()` unconditionally returns `Err(SignerError::NotPermitted)`.
- Neither `HMBL` v1 (`0x00`–`0x1C`) nor `HMBL-HID` v1 nor the HTTP bridge exposes any private-key read or export opcode.
- Legacy unauthenticated raw signing commands (`clear`, `data`, `sign`) are permanently disabled in `xous_enclave.rs` (`HUMBLED_ERR:RAW_SIGN_REMOVED_USE_1P_STAR_HMBL`).
- Static fallback seeds (`DABAO_STATIC_SEED`) are compiled out on `#[cfg(feature = "hardware")]` and replaced on physical Xous boot by `bao1x-hal-service` hardware TRNG + `CompleteOnboarding`.
- At rest, `HB03` stores only `AES-256-GCM` ciphertext in RRAM slots `200..264` (never plaintext seeds or passphrases), and `TriggerTamper` invokes `lock_vault()` to overwrite working SRAM key bytes with zeros.

### Honest Physical Evil-Maid Boundary on Unrevoked `Slot 3` Devchips
Per [Security Audit v1-004](../audit/v1/004-baochip-dev-chip-security-audit.md) and [Security Audit v2-003](../audit/v2/003-v2-final-1p-star-and-silicon-security-audit.md):
- **On unrevoked `Slot 3` (`dev.key`) devchips:** Any party with physical USB-C bootloader (`PROG`) or SWD access can flash custom `dev.key`-signed firmware. Because Baochip `keystore` application slots are permissive across apps and `HB03` stores the Device KEK in RRAM `slot 199` to eliminate post-reboot passphrase prompts, rogue firmware flashed onto an **unrevoked** devchip could read `slot 199` and unseal `HB03`.
- **On production fused silicon (`Slot 3` revoked in OTP eFuses, signed by vendor `Slots 0..2`):** Rogue firmware cannot be flashed, closing physical evil-maid firmware extraction as well. (For devchips requiring physical evil-maid at-rest confidentiality, `HB02` passphrase-bound sealing remains implemented in `xous_enclave.rs` and `kdf_vault.rs`.)

---

## 6. Future Roadmap

1. **Dynamic / Unbounded Hue Space:** Expand beyond a fixed `16`-color set by dynamically sampling arbitrary distinct hues per session/round (building on existing `custom_*` palette support, VIBGYOR, and Color-Blind-Safe modes) so attackers have no fixed color universe to model.
2. **Optional Trusted Devices:** Strictly **optional** workstation-binding layer (**Add Trusted Device**, WebAuthn Passkeys, or optional 2FA) to further bind enrolled hosts without complicating baseline `1P*` onboarding.
