# Security Audit Report 004 — Baochip Developer Silicon Threat Model & Simulator E2E Proof

**Report ID:** `HMB-AUD-2026-004`  
**Audit Date:** 2026-11-29  
**Audited Baseline Commit:** `a4331eb` (`security(audit-003,ui): anti-oracle wrong-PIN shadow sessions, 1-30 rounds, light header theme & crack flow`)  
**Status:** **Hardware Threat Model Documented • 128/128 Rust Tests & Full-Stack OpenSSH Simulator E2E Verified**

---

## 1. Executive Summary

This audit examines Humbled's security posture when running on an **unrevoked Baochip-1x / Dabao developer board** (where `Slot 3` / `dev.key` remains active rather than production-fused), evaluates naive at-rest encryption proposals (such as embedding a static encryption key or salt inside the Rust firmware binary), and documents an end-to-end live verification across the Dabao silicon simulator (`services/signer/src/dabao_enclave.rs`), hosted Xous signer, stock Windows OpenSSH, and Playwright UI.

Key conclusions:
1. **Do NOT revoke `Slot 3` on a developer board:** `boot0` slot revocation in Baochip silicon uses irreversible hardware eFuses. Revoking `Slot 3` permanently locks out developer-signed firmware builds unless you hold the factory vendor private keys (`Slots 0–2`).
2. **Firmware-embedded encryption keys fail under physical attack:** Putting an encryption key or salt in Rust source code/flash allows an attacker with USB/SWD access to extract the key directly from the binary or flash dump.
3. **Why the system remains safe without production fuses:** Humbled protects secrets against laptop malware, network eavesdropping, rollback downgrades, DPA power side-channels, and fault injection via **1P\*** zero-knowledge rotated challenges, **constant-shape shadow sessions**, **monotonically increasing OWC counters**, **DPA chaff passes**, and **active-mesh SRAM zeroization** — while requiring physical at-rest vaults to derive wrapping keys from **user-held secrets (KDF)** rather than firmware-stored constants.

---

## 2. Baochip-1x `Slot 3` Boot Boundary & Developer Hardware Reality

```text
+-----------------------------------------------------------------------------+
| Baochip-1x Silicon boot0 ROM (4 Ed25519 Key Slots)                          |
+-----------------------------------------------------------------------------+
| Slot 0..2 : Factory / Vendor Production Signing Keys                        |
| Slot 3    : Public Developer Key (dev.key)                                  |
|             -> Booting a Slot 3 image increments an internal OWC marking    |
|                the unit as a Dev Chip and wipes factory root secrets.       |
|             -> Revoking Slot 3 in OTP eFuses is IRREVERSIBLE: developer     |
|                builds can NEVER be flashed onto that chip again.            |
+-----------------------------------------------------------------------------+
```

### Physical Dev-Board Attacker vs. Remote / Laptop Malware Attacker

| Threat Actor | Capability on Unrevoked Dev Chip | Humbled Defense & Outcome |
|---|---|---|
| **Laptop Malware / Root Compromised Host** | Intercepts `SSH_AUTH_SOCK`, reads localhost HTTP traffic, injects fake signing payloads, probes 6-digit PINs | **Blocked fail-closed:** `1P*` per-round TRNG legend rotation leaks 0 bits of user secret; wrong PINs trigger constant-shape `ShadowSession` + exponential throttling; `DabaoOwc` burns codes single-use; private keys never leave enclave (`SigningKey` export prohibited). |
| **Physical Firmware Downgrade** | Attempts to flash an older firmware image or decrement state counters | **Blocked fail-closed:** Hardware Monotonic One-Way Counter (`DabaoOwc`) strictly increments and rejects counter rollbacks. |
| **Voltage / Clock Glitch & Probe** | Attempts physical fault injection or power side-channel analysis | **Blocked fail-closed:** `DabaoRram` runs Fisher-Yates chaff + nuisance passes (`CHAFF_KEY_SLOTS = 16`, `NUISANCE_KEY_SLOTS = 8`); `DabaoTamper` triggers instant SRAM/key clearing (`lock.keys.clear()`). |
| **Physical Evil-Maid Flasher (Slot 3 Active)** | Uses public `dev.key` bootloader to flash custom rogue firmware to dump flash/RRAM | **Architectural boundary (`HMB-2026-011`, `HMB-2026-012`):** Any key hardcoded inside firmware is extractable; long-term RRAM vaults on physical silicon must be wrapped via **user-secret KDF** so resting RRAM is indistinguishable ciphertext when unplugged. |

---

## 3. Finding Matrix & Hardware Threat Analysis

| ID | Severity | Component | Description | Disposition |
|---|---|---|---|---|
| `HMB-2026-011` | **High (Physical)** | Baochip-1x `Slot 3` Bootloader | Unrevoked `Slot 3` permits anyone with physical USB/SWD access to flash arbitrary `dev.key`-signed firmware onto the evaluation board | **Documented & Scoped:** Revoking `Slot 3` permanently bricks custom builds; physical evil-maid defense requires user-secret KDF unsealing into volatile SRAM on boot rather than trusting flash exclusivity |
| `HMB-2026-012` | **Critical (Anti-Pattern)** | Proposed Static Rust Key/Salt | Storing a fixed AES encryption key or salt inside the Rust firmware binary does **not** protect at-rest RRAM against rogue firmware or flash extraction | **Rejected Design Pattern:** Documented prohibition; at-rest encryption keys must derive from ephemeral user input (Argon2id/HKDF) so unplugged boards hold no decryption capability |
| `HMB-2026-013` | **Medium (Dev Seed)** | `services/signer/src/lib.rs` (`DABAO_STATIC_SEED`) | Pre-onboarding fallback and `reset_enclave()` instantiate a deterministic development identity (`DABAO_STATIC_SEED`) prior to `/onboarding` sealing | **Verified Boundary in Hosted Simulator:** `/onboarding` (`onboard_and_seal`) generates a fresh key backed by `DabaoTrng` and seals `onboarded = true`; physical Xous target builds must disable static test seeds |
| `HMB-2026-014` | **Verified Defense** | `dabao_enclave.rs`, `services/signer/src/lib.rs` | Simulator enforcement of TRNG NIST SP 800-90B checks, DPA chaffing, OWC anti-rollback, active-mesh zeroization, and anti-oracle `ShadowSession` | **Verified Green:** 128 Rust tests + 9 silicon acceptance tests + full-stack OpenSSH E2E pass |

---

## 4. Detailed Technical Notes

### `HMB-2026-011` & `HMB-2026-012` — Why Embedded Firmware Keys Fail on Dev Silicon
A common misconception when hardening embedded Rust firmware is assuming that encrypting RRAM/Flash with an AES key compiled into the Rust binary prevents rogue firmware from reading secrets. On a developer chip with `Slot 3` unrevoked:
1. An attacker with physical access can flash their own tiny inspection program via `Slot 3`, **or** extract the firmware image directly.
2. Any constant `[u8; 32]` key or salt compiled into `.rodata` sits right beside the firmware code.
3. **Correct Hardware Pattern (Volatile Unlock + KDF):**
   - Persist encrypted key material in RRAM using an encryption key derived solely from the user's secret at session/boot unlock (`K_wrap = KDF(user_secret, device_salt)`).
   - Keep the decrypted `SigningKey` strictly inside **volatile SRAM**.
   - When the Dabao board is unplugged, power loss naturally erases SRAM. If tampered while powered, active mesh detection scrubs SRAM to zeros. Physical extraction of RRAM without the user secret yields only unauthenticated ciphertext.

### `HMB-2026-013` — Deterministic Dev Seed vs. Onboarded Enclave State
In [`services/signer/src/lib.rs`](../../../services/signer/src/lib.rs), `reset_enclave()` and initial simulator bring-up instantiate `DABAO_STATIC_SEED` (`dabao@humbled-chip`) so automated OpenSSH test suites (`test_ci_fullstack_e2e.py`) have a known public key fingerprint before interactive provisioning. Executing the one-time onboarding ceremony (`onboard_and_seal`) replaces the active identity using `DabaoTrng` entropy, commits the custom 1P\* policy/palette, and transitions `onboarded = true`. Production/physical Xous deployment images must compile out deterministic fallback seeds.

### `HMB-2026-014` — Verified Enclave Security Controls
Inspected in [`services/signer/src/dabao_enclave.rs`](../../../services/signer/src/dabao_enclave.rs) and [`services/signer/src/lib.rs`](../../../services/signer/src/lib.rs):
- **`DabaoTrng`:** Implements NIST SP 800-90B continuous health tests (Repetition Count Test with `RCT_CUTOFF = 8`, Adaptive Proportion Test over `APT_WINDOW_SIZE = 512` with `APT_CUTOFF = 32`) and reseeds every `RESEED_INTERVAL = 128` words.
- **`DabaoRram`:** Executes randomized Fisher-Yates chaff permutations across `CHAFF_KEY_SLOTS = 16` and reads across `NUISANCE_KEY_SLOTS = 8` on key generation and signing operations to mask DPA power traces.
- **`DabaoOwc`:** Burns every 6-digit device PIN (`devcode:<pin>`) atomically (`consume_token`) and strictly advances monotonic state; `simulate_rollback` rejects any target counter `< current`.
- **`DabaoTamper`:** `trigger_hardware_tamper` sets the hardware tamper latch, runs `lock.keys.clear()` and clears `lock.active_session = None`, causing all subsequent signing, key generation, session creation, and PIN claims to reject with `SignerError::HardwareTamperDetected`.

---

## 5. Observed End-to-End Simulator Proof (`2026-11-29`)

All verification suites below were executed after commit `a4331eb` against the active workspace on `2026-11-29`:

| Verification Target | Command | Observed Outcome |
|---|---|---|
| **Dabao Enclave Unit Tests** | `cargo test -p humbled-signer dabao -- --nocapture` | **3 passed, 0 failed** (`test_dabao_telemetry_reporting`, `test_dabao_tamper_zeroization_lockdown`, `test_dabao_wire_dispatch_telemetry_and_tamper`) |
| **v0.7 Silicon Acceptance Tests** | `cargo test -p humbled-integration-tests --test v07_acceptance_tests -- --nocapture` | **9 passed, 0 failed** (`test_v07_adversarial_active_mesh_tamper_lockdown`, `test_v07_adversarial_rollback_attack_rejected`, `test_v07_adversarial_replay_attack_rejected`, `test_v07_enclave_reset_and_reprovisioning`, plus wire/flag/mutation checks) |
| **Full Workspace Rust Suite** | `cargo test --workspace` | **128 passed, 0 failed** (`30` protocol, `30` signer, `7` agent, `2` test-support, `4` protocol integration, `3` signing, `3` ssh-agent, `3` key-manager, `18` v02 acceptance, `19` v05 acceptance, `9` v07 acceptance) |
| **Full-Stack OpenSSH + Playwright E2E** | `python tests/e2e/test_ci_fullstack_e2e.py` | **PASS** — Stock OpenSSH logged in across 3 rotated rounds (`R1: AMBER->Up`, `R2: CRIMSON->Right`, `R3: AMBER->Left`), wrong direction rejected (`ssh exit=255`), and OWC rollback rejection + tamper zeroization + enclave reset all verified green |

### Excerpt of Live E2E Simulator Run (`test_ci_fullstack_e2e.py`)

```text
[3/7] Starting apps/web/server.py on http://127.0.0.1:49531/...
      [KEY] ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIIUUz0XB/pxSgYAyKDnMqRlYkRCmOF9fqqAarUABfYyJ dabao@humbled-chip
[5/7] Starting humbled-agent on IPC endpoint: \\.\pipe\humbled-ci-e2e-680524...
      [SSH-ADD] 256 SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U dabao@humbled-chip (ED25519)
[6/7] Running Happy Path: Stock OpenSSH + Headless Playwright DOM Challenge...
      [SESSION] sess-e8348018 -> http://127.0.0.1:49531/oauth/device?code=556174
      [PLAYWRIGHT R1] Located in AMBER BUCKET | Correct=Up | Clicking=Up
      [PLAYWRIGHT R2] Located in CRIMSON BUCKET | Correct=Right | Clicking=Right
      [PLAYWRIGHT R3] Located in AMBER BUCKET | Correct=Left | Clicking=Left
      [PASS] Stock OpenSSH logged in: HUMBLED_SSH_AUTH_SUCCESS: Authenticated via hosted Xous signer!
[7/7] Running Negative Path: Wrong Direction in Playwright -> Fail-Closed Rejection...
      [SESSION] sess-70d35fd0 -> http://127.0.0.1:49531/oauth/device?code=631943
      [PLAYWRIGHT R1] Located in COBALT BUCKET | Correct=Up | Clicking=Down
      [PASS] Incorrect challenge cleanly rejected (ssh exit=255)
[ADV] Verifying Silicon Telemetry, Rollback Rejection, Tamper Zeroization & Reset...
      [PASS] Telemetry, OWC rollback rejection, tamper lockdown & enclave reset verified!
```
