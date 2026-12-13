# Security Advisory 005: Host-Side Throttling and Round Escalation Bypass

**Date:** 2026-12-13  
**Severity:** High (Host-compromise / Custom-client bypass)  
**Components:** `services/signer` (`humbled-signer`), `lib/xous-core/apps-dabao/humbled-enclave` (Baochip enclave)

---

## Summary

Rate-limiting (`ExponentialThrottle`), lockout timers, and variadic 1P* round escalation (`ssh_effective_rounds` / `total_rounds`) are enforced exclusively on the host in `humbled-signer` rather than inside the hardware enclave (`humbled-enclave`). While `humbled-enclave` persists the `recent_failures` counters (`ssh_recent_failures`, `admin_recent_failures`), it does not enforce cooldowns or required round counts itself.

---

## Technical Details

1. **Host-Side Throttling & Lockouts (`humbled-signer`):**
   - `services/signer/src/authorization/throttling.rs` and `services/signer/src/lib.rs` implement `ExponentialThrottle` (`throttle_ssh`, `throttle_admin`) with exponential backoff (`2s -> 4s -> 8s -> 16s -> 32s -> 60s`), lockouts, and failure escalation.
   - Because this logic relies on host wall-clock time (`Duration`), it runs in `humbled-signer` on the host.

2. **Host-Side Round Enforcement:**
   - `humbled-signer` reads `recent_failures` from the enclave (`services/signer/src/xous_enclave.rs`) and computes/enforces the required number of 1P* challenge rounds.
   - `lib/xous-core/apps-dabao/humbled-enclave/src` has no `round` or `recent_failures` enforcement logic; it only stores the counters for persistence across host restarts.

---

## Impact

- **Malicious / Compromised Host or Custom Client:** An attacker with local host control or direct USB-HID access to the Baochip can run a custom `humbled-signer` (or speak `HMBL-HID` directly) and completely bypass:
  - Exponential backoff cooldowns and lockout timers.
  - Escalated 1P* round counts.
- **Remote / Unprivileged Attacker:** Still constrained by `humbled-signer` if they cannot modify the host binary or talk directly to USB-HID.

---

## Remediation

1. **Enforce Round Counts in `humbled-enclave`:** Move 1P* round-count enforcement and challenge-response verification into `humbled-enclave` so the silicon refuses to sign unless the escalated number of rounds derived from `recent_failures` has been completed.
2. **Hardware-Backed Cooldowns:** Where hardware timers/tick counters are available in Xous on Baochip, enforce minimum inter-attempt delays inside `humbled-enclave` rather than relying solely on the host.
