# Humbled Security & Feature Roadmap

This roadmap tracks upcoming security hardenings and protocol enhancements following the v2 migration ([`V2_MIGRATION.md`](V2_MIGRATION.md)).

---

## 1. Failed / Timed-Out Challenge Caching & Timeout Escalation Fix
**Reference Audit & Advisory:** [`docs/audit/v2/004-failed-challenge-caching-and-timeout-replay-audit.md`](docs/audit/v2/004-failed-challenge-caching-and-timeout-replay-audit.md) | [`docs/security/HMB-SA-2026-002.md`](docs/security/HMB-SA-2026-002.md) (baseline commit `ab967a3`)

### Findings
- **`HMB-v2-006` (`get_session_status` Timeout Penalty Bypass):** Polling `get_session_status` marks an expired `Challenging` session as `SessionState::Expired` without calling `record_bruteforce_failure`, causing the next `begin_signing_request` to skip timeout escalation.
- **`HMB-v2-007` (Round-1 Grid Regeneration Across Retries/Timeouts):** Every new `begin_signing_request` generates fresh TRNG `grid` and `color_buckets` for Round 1 (`P[0]`), letting an attacker collect distinct color-bucket samples across repeated timeouts or failures to deduce `P[0]`.

### Planned Mitigations
- [ ] **Record Timeout Escalation in All Expiration Paths:** Ensure `get_session_status` and `begin_admin_session` invoke `record_bruteforce_failure` whenever a `SessionState::Challenging` session expires before transitioning it to `SessionState::Expired`.
- [ ] **Cache Failed / Timed-Out / Cancelled Challenges Until Valid Auth:**
  - Cache the generated Round-1 `ChallengeData` (`grid`, `color_buckets`, `colors`, and `expected_answer`) whenever a `Challenging` session fails, times out, or is cancelled.
  - Replay that exact cached Round-1 layout on subsequent retries (updating only `session_id`, `challenge_id`, `payload_digest`, `total_rounds`, and `timeout_remaining_secs`) so retries and timeouts yield **zero** new correlation samples for `P[0]`.
  - **Discard on Success:** Immediately clear the cached challenge upon `SessionState::Authorized` (and on `CompleteOnboarding`, `UpdateAuthPolicy`, `ResetEnclave`) so legitimate users get a fresh TRNG grid on their next login.

---

## 2. Dynamic / Unbounded `1P*` Hue Space
**Reference:** [`docs/humbled/humbled-litepaper.md`](docs/humbled/humbled-litepaper.md) §6

- [ ] Expand beyond the fixed `16`-color set by dynamically sampling arbitrary distinct hues per session/round (building on `custom_*` palette support, VIBGYOR, and Color-Blind-Safe modes) so attackers have no fixed color universe to model.

---

## 3. Baochip `humbled-enclave` Submodule Hygiene (`HMB-v2-003`)
**Reference Audit:** [`docs/audit/v2/003-v2-final-1p-star-and-silicon-security-audit.md`](docs/audit/v2/003-v2-final-1p-star-and-silicon-security-audit.md)

- [ ] Fail closed in `lib/xous-core/apps-dabao/humbled-enclave/src/main.rs` if `get_or_create_device_kek` fails (remove `.unwrap_or([0x48u8; 32])` fallback).
- [ ] Wrap transient `HB03` passphrase/KEK buffers in `from_compact_state_hb03` with `Zeroizing`.

---

## 4. Optional Trusted Devices
- [ ] Add strictly **optional** workstation binding (**Add Trusted Device**, WebAuthn Passkeys, or optional 2FA) without complicating baseline `1P*` onboarding.
