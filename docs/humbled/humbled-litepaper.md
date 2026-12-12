# Humbled Technical Lite Paper
### Hardware-Enforced Visual Presence (`1P*`) for Passwordless SSH & Proximity-Bound Signing

- **Document Version:** `1.3.0` (`2026-12-04`)
- **License:** [GNU General Public License v3.0 (GPLv3)](../../LICENSE)
- **Protocol Specification:** [`docs/1p-star-protocol.md`](../protocols/1p-star-protocol.md)
- **Public Audit Registry:** [`docs/audit/README.md`](../audit/README.md) (`HMB-AUD-2026-001` .. `009`)

---

## 1. Abstract

Modern developer workstations store unencrypted or memory-cached SSH private keys inside host agents (`ssh-agent`). Once malware obtains local execution, silent signatures can be requested against any production server or Git remote without the user's awareness. Even hardware tokens backed solely by single-touch approval suffer from silent relay, terminal phishing, or shoulder-surfing under physical camera surveillance.

**Humbled** eliminates host-extractable private keys by moving `ed25519-dalek::SigningKey` generation, non-exportable RRAM storage abstractions, monotonic anti-rollback counters, and visual challenge verification inside a hardware enclave (`humbled-signer` on **Baochip-1x / Dabao** over USB CDC-ACM or **ESP32-WROOM-32** Web Bluetooth GATT). Authorization requires solving an ephemeral, zero-knowledge **`1P*` Multi-Hue Visual Challenge** bound cryptographically to `Sha256(payload)` and (in coordinator mode) RFC 6238 TOTP.

---

## 2. System Topology & Reference Implementation

| Layer | Hardware / Runtime Role | Repository Implementation |
|---|---|---|
| **Silicon Signing Enclave** | Non-exportable Ed25519 identity, TRNG (`RCT`/`APT`), DPA masking, OWC anti-rollback, single-session state lock | [`services/signer/src/lib.rs`](../../services/signer/src/lib.rs), [`services/signer/src/dabao_enclave.rs`](../../services/signer/src/dabao_enclave.rs), [`services/signer/src/authorization/throttling.rs`](../../services/signer/src/authorization/throttling.rs) |
| **Protocol Core (`HMBL` v1 & `1P*`)** | Binary framing (`HMBL`, 64 KB ceiling), 12-hue mosaic & 4-active legend generator, UTF-8 domains, RFC 6238 TOTP | [`crates/protocol/src/lib.rs`](../../crates/protocol/src/lib.rs), [`crates/protocol/src/totp.rs`](../../crates/protocol/src/totp.rs) |
| **Native SSH Agent & BLE Bridge** | Named Pipe / Unix domain OpenSSH boundary, `PendingSignRegistry` (`128-bit req_id`, single-use `token`), HTTP `:8765` | [`apps/agent/src/main.rs`](../../apps/agent/src/main.rs), [`apps/agent/src/v11_ble.rs`](../../apps/agent/src/v11_ble.rs), [`apps/agent/src/http_bridge.rs`](../../apps/agent/src/http_bridge.rs) |
| **ESP32 Wireless Bridge** | Chunked `HMBL` BLE GATT relay over UART2 (`GPIO2`/`GPIO4` -> Baochip Dabao UART) | [`firmware/esp32-ble-bridge/src/main.cpp`](../../firmware/esp32-ble-bridge/src/main.cpp), [`sim/esp32/runner.py`](../../sim/esp32/runner.py) |
| **Offline-Ready Web Console** | SvelteKit 5 + Service Worker PWA, Apple-style proximity code confirmation, 5 spatial grid renderers | [`apps/web2/src/lib/components/ChallengeGrid.svelte`](../../apps/web2/src/lib/components/ChallengeGrid.svelte), [`apps/web2/src/routes/sign/+page.svelte`](../../apps/web2/src/routes/sign/+page.svelte), [`apps/web2/src/routes/oauth/device/+page.svelte`](../../apps/web2/src/routes/oauth/device/+page.svelte) |
| **Browser WASM Evaluation Twin** | Compiles the real Rust `SignerService` to `wasm32` in ephemeral browser RAM (`AG-06` sandboxed) | [`crates/wasm-enclave/src/lib.rs`](../../crates/wasm-enclave/src/lib.rs) |

### Proximity & Anti-Phishing Trust Model
- **Close Physical Proximity (`USB` or `BLE`):** Hardware signing assumes physical proximity between the user's Baochip/ESP32 device and workstation.
- **Apple AirDrop / iCloud-Style Terminal Confirmation:** On [`/oauth/device`](../../apps/web2/src/routes/oauth/device/+page.svelte) and [`/sign`](../../apps/web2/src/routes/sign/+page.svelte), the SSH CLI displays a single-use 6-digit PIN or `128-bit` `req_id` that the human visually confirms matches their nearby terminal before claiming or signing. Wrong or replayed PINs execute constant-shape shadow sessions without oracle leakage.
- **Offline Cloudflare PWA UX:** Static assets cache cleanly via [`apps/web2/src/service-worker.ts`](../../apps/web2/src/service-worker.ts), while live `/api/`, `/oauth/`, `/auth/`, `/sign`, and `?code=` requests bypass the cache.

---

## 3. `1P*` Multi-Hue Protocol Mechanics

Traditional visual challenge schemes fail under multi-session surveillance when all colors map 1:1 to directions. **Humbled `1P*`** (`crates/protocol/src/lib.rs`, `ALL_1P_STAR_COLORS`, `generate_1p_star_legend`) enforces four orthogonal defenses:

1. **12 Visual Grid Colors vs. 4 Active Legend Mappings (`11,880` Per-Round Legends via Hardware TRNG):**
   Each 64-character challenge uses `DabaoTrng` (`RCT`/`APT`-verified) to paint letters across all **12 distinct colors** (`yellow`, `green`, `blue`, `red`, `purple`, `orange`, `cyan`, `pink`, `lime`, `indigo`, `teal`, `coral`), yet only **4 randomly chosen hues** appear in `ChallengeData.legend` mapped bijectively onto `{U, D, L, R}`:
   $$P(12, 4) = 12 \times 11 \times 10 \times 9 = \mathbf{11{,}880\text{ possible round legends}}$$
2. **Exact `<= 1/5` Probability Parity & Anti-Skip-Spam Enforcement:**
   The **4 active legend hues hold `13` characters each** (`52` total -> `20.31%` per direction `U/D/L/R`), while the remaining **8 unmapped hues hold `12` distractor characters** (`18.75%` natural unmapped-color `Skip` rate <= `20%`). `ChallengeData::resolve_expected_direction` returns `"S"` whenever the secret character is absent (`is_decoy`) **or** colored in an unmapped distractor hue. Crucially, `SignerInner::generate_guarded_1p_star_round` enforces an explicit **per-session Skip quota (`<= floor(total_rounds / 2)`)** with TRNG re-iteration so **no multi-round session ever solves cleanly to all-`Skip` (`0%` Skip-spam success probability)** — keeping every single guess facing hash-like uniform $5^{-n}$ brute-force odds!
3. **Zero Spatial Clustering & Color-Neutral Keypad:**
   [`ChallengeGrid.svelte`](../../apps/web2/src/lib/components/ChallengeGrid.svelte) interleaves all 12 hues in TRNG `grid` order across Honeycomb, Radar Dial, Orbital, Spiral, and 8×8 Matrix layouts without quadrant labels, paired with the monochrome keypad ([`DirectionPad.svelte`](../../apps/web2/src/lib/components/DirectionPad.svelte)).
4. **Why 2–3 Observed Surveillance Sessions Do Not Crack:**
   Even against a full-screen observer recording every tile and keypress across 2–3 sessions (`2–3` rounds/session):
   - Any **`Skip (S)`** round leaves **`42+` candidate characters** (`12` unmapped on-screen chars + `~30+` omitted domain symbols -> near-zero entropy reduction).
   - Any **direction hit (`U/D/L/R`)** leaves a **`13`-character bucket** (`13/64` density). Across a multi-character passphrase (`L >= 4`) mixed with guarded `Skip` rounds (`<= 20%` per round), `2–3` sessions leave multiple overlapping candidates per position ($13^2 \text{ to } 13^4$ combinations) plus `11,880` legend combinations against partial/coarse camera observation.

---

## 4. Enclave Hardware Security Limits & Enforcements

| Primitive | Enforced Limit / Parameter | Implementation Reference |
|---|---|---|
| **TRNG Health Monitoring** | Ring-oscillator seed model; reseed every `128` words; NIST SP 800-90B `RCT_CUTOFF = 8`, `APT_CUTOFF = 32` (`512` window) | [`DabaoTrng` (`dabao_enclave.rs:21-89`)](../../services/signer/src/dabao_enclave.rs#L21-L89) |
| **RRAM DPA Masking** | `CHAFF_KEY_SLOTS = 16`, `NUISANCE_KEY_SLOTS = 8` rotated before sensitive operations | [`DabaoRram` (`dabao_enclave.rs:29-32, 223-249`)](../../services/signer/src/dabao_enclave.rs#L29-L32) |
| **Monotonic Anti-Rollback & Burn** | `DabaoOwc` strictly non-decreasing monotonic counters; single-use device PIN burn | [`DabaoOwc` (`services/signer/src/lib.rs`)](../../services/signer/src/lib.rs) |
| **Tamper Zeroization Lockdown** | Physical mesh / glitch detection zeroes all key slots and blocks signing until `Opcode::ResetEnclave` | [`DabaoTamper` (`services/signer/src/dabao_enclave.rs`)](../../services/signer/src/dabao_enclave.rs) |
| **Single Active Session Lock** | Rejects concurrent challenge creation with `SignerError::Busy` — zero parallel brute force | [`services/signer/src/lib.rs:885-898`](../../services/signer/src/lib.rs#L885-L898), [`1057-1060`](../../services/signer/src/lib.rs#L1057-L1060) |
| **Privilege Separation & Timeout (`DifficultyProfile`)** | Variadic `SSH_SIGNING`: **`min=2`** (`max(2, L) + f_recent`), **`30s/round` default**, `2s` base, `10`-fail/`900s`; `ADMIN_CONFIG`: `min=6`, `4s` base, `5`-fail/`1800s`; `max_rounds=30` | [`DifficultyProfile` (`crates/protocol/src/lib.rs`)](../../crates/protocol/src/lib.rs), [`SignerInner` (`services/signer/src/lib.rs`)](../../services/signer/src/lib.rs) |
| **Brute-Force User Alerting** | Logs `[SECURITY ALERT] BRUTEFORCE_ATTEMPT` / `BRUTEFORCE_LOCKOUT` + surfaces live alert banners on `/` and `/settings` | [`record_bruteforce_failure` (`services/signer/src/lib.rs`)](../../services/signer/src/lib.rs) |
| **Exponential Backoff & Persistent Step-Down** | `2s -> 4s -> 8s -> 16s -> 32s -> 60s` (`MAX_BACKOFF_SECS = 60`), persistent monotonic escalation (zero 24h reset, `MAX_ESCALATION_PENALTY = 30`), exponential step-down (`step_down_escalation`: `30 -> 10 -> 5 -> 3 -> 2`), `TAMPER_LOCKOUT_THRESHOLD = 20` (`3600s`) | [`ExponentialThrottle` (`throttling.rs:16-240`)](../../services/signer/src/authorization/throttling.rs#L16-L240) |
| **Baochip Dev Chip `Slot 3` Notice** | Production chips revoke debug provisioning; open-source dev chips remain re-flashable with ephemeral enclave boundaries modeled faithfully in CI | [`docs/audit/v1/004-baochip-dev-chip-security-audit.md`](../audit/v1/004-baochip-dev-chip-security-audit.md) |

---

## 5. Stolen-Device Brute-Force Math & Lost-Hardware Recovery SLA

### 5.1 Zero-Friction Normal UX vs. Persistent Escalating Barrier
Clean human logins incur **zero inter-round delay** after Round 1 (`ExponentialThrottle::check_admission_for_round`, [`throttling.rs:124-167`](../../services/signer/src/authorization/throttling.rs#L124-L167)): when `consecutive_failures == 0`, advancing cleanly from Round `1 -> 2 -> ... -> N` completes smoothly at `30s/round` default pacing.

An attacker who steals a physical chip cannot brute-force at low rounds OR wait out a 24-hour timer because **four compounding hardware defenses interlock**:

1. **Strict Single-Session Serialization (`SignerError::Busy`) + Exponential Pacing:**
   Zero concurrent sessions are permitted. On consecutive failures ($k \ge 0$), delays scale `2s -> 4s -> 8s -> 16s -> 32s -> 60s` (`MAX_BACKOFF_SECS = 60`), summing `302s` + `900s` (`15m`) SSH lockout every `10` attempts (`1,202s` per 10-guess cycle).
2. **Non-Resetting Persistent Round Escalation (Zero 24-Hour Time Decay):**
   Waiting `24 hours`, `30 days`, or `10 years` between attempts **never reduces escalated rounds** back to `2`. Every wrong guess permanently latches `+1` round via `record_failure_with_cap` (`max(2, L) + f_recent`, saturating cleanly at `30` rounds / $5^{30} \approx 9.31 \times 10^{20}$). Therefore, **across the entire physical lifetime of the chip** (whether rapid-fire or spaced over decades), cumulative brute-force win probability is bounded by a single geometric series:
   $$P(\text{ever crack before } 5^{30}\text{ lock}) \le \sum_{k=1}^{30 - n_{\text{base}}} 5^{-(n_{\text{base}} + k - 1)} < \frac{5}{4} \cdot 5^{-n_{\text{base}}}$$
3. **Exponential Step-Down Recovery (`30 -> 10 -> 5 -> 3 -> 2`) on Genuine Auth:**
   Even when a legitimate user or unlikely recovery session clears an escalated challenge, `ExponentialThrottle::record_success` does **not** snap straight back to `2` rounds in one shot. Instead, `step_down_escalation` steps penalty down exponentially by factor ~`0.30` per fully cleared session — e.g. from the `30`-round saturation ceiling at `base = 2`: **`30 -> clear -> 10 -> clear -> 5 -> clear -> 3 -> clear -> 2`**.
4. **`Skip (S)` Balanced Parity & Guarded `0%` All-Skip Guarantee:**
   Because `Skip (S)` occurs at balanced hardware parity (`18.75% <= 20%`, capped at `<= floor(total_rounds / 2)` via `generate_guarded_1p_star_round`), blind `Skip`-spamming yields **0%** across multi-round logins, while any single `Skip` observation preserves **`42+` domain candidates** and active legend hits retain **`13`-character buckets**.
5. **Entangled Round Superposition (Zero Per-Round Failure Oracle):**
   Intermediate rounds ($r < n$) evaluate answers into `ActiveSession::all_rounds_valid` without failing early, leaking logs, or shifting throttle pacing. Whether an intermediate move succeeded or failed, the enclave advances through all $n$ rounds identically and collapses to `Authorized` or `Failed` **only at round $n$**, preserving full exponential $5^n$ cracking hardness (preventing linear $O(5n)$ round-by-round guessing) and masking failed rounds under physical observation.

### 5.2 Attack Resistance & Lost-Device SLA Table

| Passphrase Profile ($n_{\text{base}}$) | Attempt #1 Hit Odds ($5^{-n_{\text{base}}}$) | Total **Lifetime** Win Ceiling *(Any Speed or Slow Drip Forever)* | Step-Down Path After Reaching `30` Rounds *(Per Full Valid Login)* | Alerting & Revocation SLA |
|---|---|---|---|---|
| **Variadic `2+` Floor** ($L \le 2$) | $4.00\%$ (1 try only) | **Strict `< 5.0%` lifetime total** -> latches permanently at $5^{30}$ | **`30 -> 10 -> 5 -> 3 -> 2`** | Live `BRUTEFORCE_ATTEMPT` alert; use `4–5+` chars or revoke ASAP |
| **`4`-Char Variadic** ($L = 4$) | $0.16\%$ | **Strict `< 0.20%` lifetime total** -> latches permanently at $5^{30}$ | **`30 -> 11 -> 6 -> 5 -> 4`** | Revoke lost key (`99.80%+` immune lifetime) |
| **`5+`-Char Variadic** *(Recommended $L \ge 5$)* | $0.032\%$ | **Strict `< 0.040%` lifetime total** -> latches permanently at $5^{30}$ | **`30 -> 12 -> 7 -> 6 -> 5`** | Revoke lost key (`99.96%+` immune lifetime) |
| **`6`-Char / Admin** | $0.0064\%$ | **Strict `< 0.0080%` lifetime total** -> latches permanently at $5^{30}$ | **`30 -> 13 -> 8 -> 7 -> 6`** | `99.992%+` immune lifetime |

> **Operational SLA Disclaimer:** Because failed probes **never time-reset** (even across weeks or months) and `[SECURITY ALERT] BRUTEFORCE_ATTEMPT` alerts surface immediately, an attacker who steals your hardware cannot wait out a 24h cooldown to get fresh 2-round attempts. Revoking a lost Humbled SSH key remains recommended right away, backed by a `< 5%` (`2+` floor) to `< 0.04%` (`5+` char) permanent lifetime crack ceiling and exponential step-down recovery (`30 -> 10 -> 5 -> 3 -> 2`).

---

## 6. Future Optional Roadmap (`Trusted Devices`)

Planned future updates may introduce a strictly **optional** workstation-binding layer (**Add Trusted Device**, WebAuthn Passkeys, wrapped local workstation secrets in `localStorage`, or optional 2FA) to further lock down chip access on personal machines without complicating or blocking baseline `1P*` onboarding.
