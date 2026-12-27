# 1P* Protocol Specification — Hardened Multi-Round Visual Authentication

- **Version:** 1.0 (Implemented on Humbled v0.7+ / post-`95f2142`)
- **Published Paper (Zenodo):** Hiro A.H (2026). *"1P\*: Visual Challenge-Response Leakage Analysis, Retry-Escalating Protocol Specification, and a Hardware Feasibility Study."* [https://doi.org/10.5281/zenodo.25626200](https://doi.org/10.5281/zenodo.25626200) (ORCID: [0009-0005-7786-9542](https://orcid.org/0009-0005-7786-9542))
- **Preprint Archive & Verification Scripts:** [`1p-star-paper/`](1p-star-paper/) ([`1p_star_protocol.pdf`](1p-star-paper/1p_star_protocol.pdf), [`1p_star_protocol.tex`](1p-star-paper/1p_star_protocol.tex), [`verify_1p_star_fsm.py`](1p-star-paper/verify_1p_star_fsm.py), [`reproduce_1p_star_math.py`](1p-star-paper/reproduce_1p_star_math.py), [`CITATION.cff`](1p-star-paper/CITATION.cff), [`SHA256SUMS.txt`](1p-star-paper/SHA256SUMS.txt))
- **Supersedes:** Base 1P Protocol ([`1p-whitepaper.pdf`](1p-whitepaper.pdf))
- **Status:** Implemented & Verified
- **Related Audit:** [Security Audit 001](../audit/v1/001-1p-protocol-security-audit.md) | [Remediation Verification 002](../audit/v1/002-1p-star-remediation-verification.md)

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

- **Verifier (Trusted Enclave):** Standalone `humbled-enclave` on Baochip-1x Dabao silicon (USB HID `HMBL-HID` v1 / UART2 BLE bridge) or hosted `humbled-signer`. Holds the secret password $P = [c_0, c_1, \dots, c_{L-1}]$ ($1 \le L \le 64$), hardware TRNG (`DabaoTrng` / `bao1x-hal-service`), monotonic OWC (`DabaoOwc`), and Ed25519 signing keys sealed in RRAM (`HB03` KEK slot `199`).
- **Coordinator (`humbled-agent` / `apps/web/server.py`):** Relays opaque `HMBL` frames and attaches server-side RFC 6238 TOTP codes without ever exposing TOTP seeds or 1P\* secrets to the browser.
- **Untrusted Display / Input Client (`apps/web2` / ESP32 SPIFFS):** Renders the ephemeral 64-character colored grid and the round's rotated legend, then submits only a single direction token (`U`, `D`, `L`, `R`, `S`).

---

## 3. Core 1P* Mechanisms

### 3.1 General $M$-Hue Distractor Grid & Hardware TRNG Bijective Legend (`generate_1p_star_legend`)

At the protocol level, 1P\* does **not** fix the visual palette size to a single constant. Instead, a deployment configures a palette $\mathcal{C}$ of size $M = |\mathcal{C}| \ge 4$ (for example, $M = 12$, $M = 16$ in Humbled's current `ALL_1P_STAR_COLORS`, or $M = 16 + c$ when user-defined `custom_*` colors are added).

In every round $r \in \{1, \dots, n\}$, the Verifier draws fresh entropy from `DabaoTrng` (NIST SP 800-90B continuous health checks) to select an active subset $\mathcal{A}_r \subset \mathcal{C}$ of **4 distinct active hues** and maps them **bijectively (1:1)** onto $\{\text{U}, \text{D}, \text{L}, \text{R}\}$:

$$\pi_r : \mathcal{A}_r = \{c_{i_1}, c_{i_2}, c_{i_3}, c_{i_4}\} \xrightarrow{\text{TRNG bijection}} \{\text{U}, \text{D}, \text{L}, \text{R}\}, \qquad \pi_r(c_{\text{other}}) = \pi_r(\text{absent}) = \text{S}$$

- **General Per-Round Legend Space:** For palette size $M$, there are $P(M, 4) = \frac{M!}{(M-4)!}$ distinct color-to-direction bijections:
  - $M = 4$ (baseline 1P): $P(4, 4) = 24$
  - $M = 12$: $P(12, 4) = 11{,}880$
  - $M = 16$ *(Humbled reference default)*: $P(16, 4) = \mathbf{43{,}680}$
  - $M = 20$: $P(20, 4) = 116{,}280$
  - $M = 24$: $P(24, 4) = 255{,}024$
- **Uniform Bucket Distribution (No Bucket-Size Leak) & Skip-Parity Rejection Sampling:** All $G$ grid characters (e.g., $G = 64$) are distributed **uniformly across all $M$ hues** ($\lfloor G/M \rfloor$ or $\lceil G/M \rceil$ tiles per hue; exact `4` tiles/hue when $M = 16, G = 64$). Because every hue has identical cardinality, **an observer viewing the grid without the legend cannot distinguish active hues from unmapped distractor hues by bucket size**. To restore near-uniform `~1/5` `Skip` probability despite the larger fraction of unmapped hues ($\frac{M-4}{M}$), `SignerInner::generate_guarded_1p_star_round` uses TRNG rejection sampling (accepting a non-decoy `expected == "S"` draw with probability $1/5$, up to 32 TRNG iterations) and enforces an explicit session Skip quota (`<= floor(total_rounds / 2)`) so **no multi-round session can ever be solved by all-`Skip` (`0%` Skip-spam success rate)**.
- **Spatial Interleaving (`ChallengeGrid.svelte`):** All $M$ visual hues are interleaved in TRNG grid order across `Honeycomb`, `Radar Dial`, `Orbital`, `Spiral`, and `Matrix` with **no** quadrant clustering (`UP/DOWN/LEFT/RIGHT` boxes removed).
- **Color-Neutral Keypad (`DirectionPad.svelte`):** Directional controls remain strictly monochrome so no key reveals a hue under camera surveillance.
- **Dual Legend Delivery Modes (Enclave-Sealed vs. Ephemeral Rotated):**
  1. **Enclave-Sealed Mode (`enclave-sealed`, Humbled onboarded production default):** At onboarding, the user picks a 4-color bijective legend $\pi_{\text{user}}$ once and memorizes it. It is sealed inside the Verifier and **never transmitted on the wire or rendered on screen** — `services/signer/src/lib.rs` explicitly calls `data.legend.clear()` on both real rounds (`line 537`) and shadow sessions (`lines 1637, 1981`), and `get_auth_policy()` omits stored `palette_colors` (`None`). The frontend likewise keeps `this.legend = null` outside mock mode (`apps/web2/src/lib/stores/challenge.svelte.ts:162`). Even a full single-session screen+hand observer cannot invert $\pi_{\text{user}}$ from the frame.
  2. **Ephemeral Rotated Mode (pre-onboarding / mock / sandbox):** The Verifier samples a fresh TRNG bijection $\pi_r$ per round via `generate_1p_star_legend` and populates `ChallengeData.legend` for zero-memorization display.
  - *Implementation architecture note:* In Humbled today, `ChallengeData` assembly and `data.legend.clear()` enforcement run in `services/signer/src/lib.rs` (host-side signer service); `lib/xous-core/apps-dabao/humbled-enclave/src/` contains no `ChallengeData`, `legend`, or `color_buckets` logic.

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
| `SSH_SIGNING` | `2` (variadic floor) | `1` | `2s` | `10` consecutive fails | `900s` (15 min) |
| `ADMIN_CONFIG` | `6` | `2` | `4s` | `5` consecutive fails | `1800s` (30 min) |
| `KEY_MANAGEMENT` | `8` | `3` | `4s` | `3` consecutive fails | `3600s` (1 hour) |

Effective rounds for a session are computed **variadically** (`compute_rounds`), starting at policy **$n_{\min}$** (default **2 rounds** for SSH, independent of passphrase length $L$ so observers never learn $L$) plus persistent escalation penalty $f_{\text{recent}}$ (**never decays or resets after 24 hours**), with configurable round timeout $t_{\text{round}} \in [10, 60]$ seconds (**default `30s/round`**):

$$n = \min\Big(n_{\max},\; n_{\min} + f_{\text{recent}}\Big), \quad n_{\max} = 30$$

- `SSH_SIGNING` is variadic: starts at **$n_{\min} = 2$** and auto-escalates **exponentially** on consecutive failures (`0 -> 1 -> 3 -> 7 -> 15 -> 28` extra rounds, reaching the $30$-round / $5^{30} \approx 9.31 \times 10^{20}$ ceiling within 5 failures; challenge request timeouts also escalate failed/abandoned `Challenging` sessions). Because time never clears $f_{\text{recent}}$, **no attacker ever gets repeated 2-round attempts**, even by waiting weeks between guesses. Every failed guess also emits `[SECURITY ALERT] BRUTEFORCE_ATTEMPT` / `BRUTEFORCE_LOCKOUT` events surfaced live in the Humbled console (`/` & `/settings`).
- **Entangled Round Superposition (Zero Per-Round Oracle):** During intermediate rounds ($r < n$), `submit_response` evaluates the submitted move in constant time and folds it into `ActiveSession::all_rounds_valid` without branching, throttling, logging failure, or aborting early. Both valid and invalid intermediate moves advance smoothly to round $r + 1$ with identical latency, rotated legend, and neutral status (`"Round r recorded. Proceeding to round r+1 of n."`), indistinguishable from `ShadowSession` flows. The session collapses to `Authorized` or `Failed` (`AUTH_FAILED_CODE` + `+1` escalation) **strictly on the final round ($r = n$)**, denying brute-forcers any $O(5n)$ round-by-round probing oracle and preventing observers from isolating which round failed.
- Wrong, consumed, or cancelled 6-digit device PIN claims are diverted into **constant-shape shadow sessions** (`ShadowSession`) that run all $n$ rounds and reject uniformly on the final round without leaking PIN validity or visual error details.
- A full successful verification clears `consecutive_failures` and steps $f_{\text{recent}}$ down **exponentially** (`step_down_escalation`, e.g. from `30` rounds at base 2: **`30 -> 10 -> 5 -> 3 -> 2`**).

### 3.4 Exponential Backoff & Adaptive Lockout (`ExponentialThrottle`)

1P\* replaces fixed 2-second pacing with `ExponentialThrottle`:

- **Base delay (0 consecutive failures):** $t_{\text{base}}$ (`2s` for SSH, `4s` for Admin) on round 1 or duplicate round submissions. Clean sequential round advances ($r > 1$ when consecutive failures $= 0$) proceed smoothly without inter-round friction for legitimate humans.
- **On consecutive failures ($k \ge 1$):**

$$\text{delay}(k) = \min\big(60\text{s},\; t_{\text{base}} \cdot 2^{\min(k, 6)}\big)$$

  - SSH progression (`k = 0..9` before lockout): `2s, 4s, 8s, 16s, 32s, 60s, 60s, 60s, 60s` = `302s` (`5m 02s`) cumulative backoff, plus `900s` (`15m 00s`) lockout on failure `10` = **`1,202s` (`20m 02s`) per 10-guess cycle**.
  - Admin progression (`k = 0..4` before lockout): `4s, 8s, 16s, 32s` = `60s`, plus `1,800s` (`30m`) lockout on failure `5` = **`1,860s` (`31m 00s`) per 5-guess cycle**.
- **Lockout & Persistent Escalation:**
  - Reaching `lockout_threshold` triggers `SignerError::LockedOut` for `900s` (SSH) or `1800s` (Admin), then resets `consecutive_failures` cooldown on expiry while **preserving escalated rounds (`f_recent`) indefinitely** (only full session recovery steps it down exponentially).
  - Reaching `TAMPER_LOCKOUT_THRESHOLD = 20` consecutive failures (when configured threshold >= 20) triggers a `TAMPER_LOCKOUT_SECS = 3600s` (1-hour) tamper lockout and records `[SIMULATED HARDWARE EVENT] TAMPER_LOCKOUT`.

### 3.5 Sequential Hardware Lock (`SignerError::Busy`), `Skip` Entropy & Geometric Attack Resistance

1. **Aggressive Single-Session Lock (`SignerError::Busy`):** Only one active challenge session may exist at any moment (`services/signer/src/lib.rs:885-898, 1057-1060`). Parallel cracking is impossible, while clean in-session round progression stays frictionless (`check_admission_for_round`).
2. **Geometric Escalation Bound (Lifetime Guarantee, Zero Time-Reset):** Because each failed guess permanently raises the required round count $n_k = \max(2, L) + (k - 1)$ with **no 24-hour reset**, any sequence of attacks (fast or arbitrarily slow over years) converges irreversibly to $30$ rounds ($5^{30} \approx 9.31 \times 10^{20}$ combinations), bounding cumulative lifetime success probability to a small geometric sum:
   $$\sum_{k=1}^{30 - n_{\text{base}}} 5^{-(n_{\text{base}} + k - 1)} < \frac{5^{-n_{\text{base}}}}{1 - 1/5} = \frac{5}{4} \cdot 5^{-n_{\text{base}}}$$
3. **Guarded Skip-Round & Multi-Hue Ambiguity Amplification:** On every round, the uniform $M$-hue grid hides active hues from bucket-size inspection, while guarded TRNG rejection sampling preserves near-uniform `<= 20%` `Skip` parity and enforces `max_skips = floor(total_rounds / 2)` so **all-`Skip` guessing succeeds `0%` of the time**. With $M = 16$ hues, each round admits $P(16,4) = 43{,}680$ color-to-direction legends (or $5{,}241{,}600$ with optional bijective Action–Symbol Indirection $\sigma \in S_5$; see Section 3.6).

| Passphrase Profile ($n_{\text{base}}$) | Attempt #1 Hit Odds | Total **Lifetime** Win Ceiling *(Any Speed or Multi-Year Slow Drip)* | Step-Down Path From `30` Rounds *(Per Cleared Session)* | Escalation Saturation Ceiling |
|---|---|---|---|---|
| **Variadic `2+` Floor** ($L \le 2$) | $4.00\%$ | **Strict `< 5.0%`** ($\sum 5^{-k}$) before locking permanently at $5^{30}$ | **`30 -> 10 -> 5 -> 3 -> 2`** | `30` rounds ($5^{30} \approx 9.31\times 10^{20}$) |
| **`4`-Char Variadic** ($L = 4$) | $0.16\%$ | **Strict `< 0.20%`** | **`30 -> 11 -> 6 -> 5 -> 4`** | `30` rounds ($5^{30}$) |
| **`5+`-Char Variadic** *(Recommended)* | $0.032\%$ | **Strict `< 0.040%`** | **`30 -> 12 -> 7 -> 6 -> 5`** | `30` rounds ($5^{30}$) |
| **`6`-Char / Admin** | $0.0064\%$ | **Strict `< 0.0080%`** | **`30 -> 13 -> 8 -> 7 -> 6`** | `30` rounds ($5^{30}$) |

- **Lost-Device Alerting & SLA:** Every failed attempt logs `[SECURITY ALERT] BRUTEFORCE_ATTEMPT` / `BRUTEFORCE_LOCKOUT` telemetry (surfaced in the `/` desktop & `/settings` alerts). Because escalation never decays back to baseline with time, attackers cannot wait out `24h` windows to bypass it (`< 5%` to `< 0.04%` lifetime cap before latching $5^{30}$), while legitimate owners clear back down via exponential step-down (`30 -> 10 -> 5 -> 3 -> 2`). Operators should revoke lost SSH keys as soon as possible.

### 3.6 Optional Security Layer: Bijective Action–Symbol Indirection ($\sigma \in S_5$)

In **default mode**, physical/on-screen keys use the familiar 1:1 binding `↑→U`, `↓→D`, `←→L`, `→→R`, `X→S` so users have zero extra memorization burden. However, under default binding, an observer watching a user's fingers or capturing raw keystrokes learns a 1-bit **role leak**: pressing any arrow proves the round is *not* a decoy and the secret lies in an active hue, whereas pressing `X` (`Skip`) proves the secret is absent or unmapped.

For higher-security deployments, 1P\* defines an **optional, strictly bijective input-key permutation** over any 5 physical or custom keys $\mathcal{K} = \{k_1, k_2, k_3, k_4, k_5\}$ (standard arrows + `X`, or 5 arbitrary custom keys):

$$\sigma : \mathcal{K} \xrightarrow{\text{bijection}} \{\text{U}, \text{D}, \text{L}, \text{R}, \text{S}\}$$

- **`Skip` Is Just Another Peer Role:** Because $\sigma$ is a bijection over **all 5 roles**, an arrow key can encode `Skip` (`S`), and the `Skip` key (`X`) can encode a real cardinal direction (`U/D/L/R`).
- **$120\times$ Expanded Mapping Space:** Composing $\pi_r$ with $\sigma$ multiplies the full color-to-key space by $5! = 120$:
  $$|\Pi_{\text{full}}| = P(M, 4) \times 5! = 120 \cdot \frac{M!}{(M - 4)!}$$
  At $M = 16$, this gives **$43{,}680 \times 120 = 5{,}241{,}600$** distinct color-to-key mappings per round.
- **Exact $5^{-n}$ Brute-Force Preservation:** Because $\sigma$ is strictly 1:1 (bijective, never many-to-one), blind guessing odds remain exactly $1/5$ per round ($5^{-n}$ across $n$ rounds).
- **Key-Placement Models (Security vs. UX Tradeoff):** *(Protocol specification — not yet enabled in the default Humbled client/enclave build.)*

| Indirection Mode | Stops Hand-CCTV / Keylogger? | Stops Compromised Host / Wire? | Stops Single-Session Screen+Hand Video? | UX Cost |
|---|---|---|---|---|
| **Default (fixed `↑↓←→X`)** | Partial (no hue known) | No (wire sees `"S"`) | No | None |
| **A. Client-side custom keys** | Yes (without legend) | No (client sends `"U/D/L/R/S"`) | No | Low |
| **B. Verifier TRNG $\sigma_r$ (raw `k_i` on wire)** | **Yes** (0-bit role leak) | **Yes** (wire sees opaque `k_i`) | No (if legend & finger share frame) | Low |
| **C. Verifier private $\sigma_{\text{user}}$ (unrendered)** | **Yes** | **Yes** | **Yes** (single session) | Medium (memorize 5 keys) |
| **D. Hybrid ($\pi_r$ TRNG + private $\sigma_{\text{user}}$)** | **Yes** | **Yes** | **Strongest** | Medium |

### 3.7 Zero-Leakage Color-Vision Deficiency (CVD) Adaptation

A naive accessibility fix—shrinking the palette to only 4–6 CVD-safe hues—visibly announces that the user has CVD and collapses $P(M, 4)$ from $43{,}680$ down to $24\text{–}360$.

1P\* adapts **without shrinking $\mathcal{C}$ or altering public tile statistics** (implemented in `crates/protocol/src/lib.rs` via `is_cvd_confusable` and `cvd_safe`):

1. **Invariant Full Palette:** All $M$ hues remain present with identical uniform tile counts ($\lfloor G/M \rfloor$ or $\lceil G/M \rceil$ per hue) and TRNG-shuffled positions.
2. **Symmetric Confusability Relation ($\sim_{\text{CVD}}$):** Defines pairs of hues that are hard to distinguish under common deuteranopia/protanopia/tritanopia profiles (e.g., `red`–`green`, `blue`–`purple`–`indigo`–`navy`, `orange`–`red`–`yellow`, `lime`–`yellow`–`green`, `coral`–`orange`–`pink`–`red`, `brown`–`red`–`green`–`orange`, `magenta`–`pink`–`purple`, `green`–`teal`, `sky`–`teal`, `black`–`slate`, `navy`–`slate`).
3. **Secret Target-Tile Swap:** On a non-decoy round, if `target_char` lands on an unmapped (`Skip`) hue $c_t$ that is confusable with any active legend hue $a \in \mathcal{A}_r$ ($c_t \sim_{\text{CVD}} a$), the Verifier silently swaps `target_char`'s color slot with a TRNG-chosen tile whose hue is either active or non-confusable with every active hue.
4. **Honest Residual-Bias Caveat:** Single-shot visual histograms and hue sets are **100% invariant**. However, if a Bayesian adversary *knows* `cvd_safe = true` and observes many rounds, tiles carrying unmapped hues confusable with $\mathcal{A}_r$ have slightly reduced prior probability of holding `target_char` on non-decoy rounds. Pairing `cvd_safe` with cyclic multi-character indexing, decoy rounds, and optional $\sigma$ indirection (plus future dual texture/shape encoding) mitigates this residual prior.

---

## 4. Wire & REST Extensions

### 4.1 `ChallengeData` (`Opcode::GetChallenge = 0x07`, `Opcode::ClaimDeviceCode = 0x17`)

Returns `color_buckets` across all $M$ hues (example below shows 12 hues; Humbled default uses $M = 16+$) without revealing `target_char`, password length, or decoy status. **In onboarded `enclave-sealed` mode, `legend` is ALWAYS empty (`{}`) — never exposed on the wire or screen.** The populated `legend` example below applies only to pre-onboarding / mock / ephemeral-rotated flows:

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
  "color_buckets": {
    "yellow": ["..."], "green": ["..."], "blue": ["..."], "red": ["..."],
    "purple": ["..."], "orange": ["..."], "cyan": ["..."], "pink": ["..."],
    "lime": ["..."], "indigo": ["..."], "teal": ["..."], "coral": ["..."]
  },
  "colors": {
    "red": "#EF4444", "green": "#10B981", "blue": "#3B82F6", "yellow": "#F59E0B",
    "purple": "#A855F7", "orange": "#F97316", "cyan": "#06B6D4", "pink": "#EC4899",
    "lime": "#84CC16", "indigo": "#818CF8", "teal": "#14B8A6", "coral": "#FB7185"
  },
  "legend": {},  // ALWAYS {} in onboarded enclave-sealed mode; populated only in pre-onboarding/mock ephemeral-rotated mode: {"purple":"L","cyan":"U","coral":"R","lime":"D","skip":"S"}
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

| Security Property | Base 1P (`95f2142`) | 1P* (Multi-Hue Hardened) |
|---|---|---|
| **Default SSH Challenge Keyspace** | $5^1 = 5$ (fixed single round) | **Variadic starting at $2$ rounds** ($\max(2, L) + f_{\text{recent}}$, up to $5^{30}$) at `30s/round` default |
| **Brute-Force User Alerts** | Silent until fail-closed | Real-time `[SECURITY ALERT] BRUTEFORCE_ATTEMPT` / `BRUTEFORCE_LOCKOUT` telemetry & UI banners |
| **Default Admin/Config Keyspace** | $5^1 = 5$ | $5^6 = 15,625$ minimum, escalating to $5^{30}$ on failures |
| **Grid Hues vs. Legend Keys** | Static 1:1 (`4` hues = `4` legend entries; `4!` = 24) | **Parameterizable $M$ hues** ($M=16$ default -> **$43{,}680$** legends; uniform bucket counts); optional **$\sigma \in S_5$** key indirection (**$5{,}241{,}600$** maps) |
| **Skip (`S`) Triggers** | Absent character only | Both **absent character** AND **unmapped tile color** (rejection-sampled to `<= 20%` parity, capped at `floor(rounds / 2)` -> `0%` all-`Skip` spam) |
| **Input Key-to-Role Binding** | Fixed `↑↓←→` vs. `X` (leaks decoy/presence) | Default `↑↓←→X`; **optional bijective $\sigma \in S_5$** (arrow can mean `Skip`, `X` can mean direction) |
| **CVD Accessibility** | None / naive palette shrink | **Invariant $M$-hue palette** + secret target-tile swap against $\sim_{\text{CVD}}$ |
| **Spatial Clustering / Quadrant Leaks** | Colored direction clusters | Shuffled mosaic order across all 5 visualizations (`ChallengeGrid.svelte`) |
| **Keypad Color Leakage** | Color-coded direction buttons | Strictly monochrome / color-neutral buttons |
| **Concurrency & Lockout** | Flat `2s`, unlimited retries | Single active session lock (`Busy`), exponential backoff (`2s..60s`) + `15m`/`30m`/`1h` lockouts |
| **Config Authorization** | No policy gating | 6+ round `ADMIN_CONFIG` challenge + `admin_token` |
| **Password Support** | Single char / fixed rounds | $1\text{–}64$ UTF-8 chars, cyclic + decoy Skip rounds |
