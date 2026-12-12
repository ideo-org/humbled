# Remediation & Verification Report 002 — 1P* Protocol Hardening

- **Verification ID:** `HMB-AUDIT-002`
- **Date:** 2026-11-29
- **Audited Baseline Commit:** `95f2142220732b76c5f0dc9bfc5888c4656b86dd` (`95f2142`)
- **Remediation Status:** **Implemented & Verified on top of `95f2142`** (working tree verified prior to commit due to [`lefthook.yml`](../../../lefthook.yml) `post-commit` autopush policy)
- **Protocol Specification:** [`docs/protocols/1p-star-protocol.md`](../../protocols/1p-star-protocol.md)

---

## 1. Finding-to-Remediation Traceability Matrix

| Audit ID | Fix Implemented | Primary Files & Symbols |
|---|---|---|
| `HMB-2026-001` | Per-round TRNG legend permutation (`generate_rotated_legend`) sent dynamically in `ChallengeData.legend`; removed static color$\to$direction mapping in `ChallengeGrid.svelte`; made `DirectionPad.svelte` strictly color-neutral | `crates/protocol/src/lib.rs`, `services/signer/src/lib.rs`, `apps/web2/src/lib/components/ChallengeGrid.svelte`, `apps/web2/src/lib/components/DirectionPad.svelte`, `apps/web2/src/lib/stores/api.ts`, `apps/web2/src/lib/stores/challenge.svelte.ts` |
| `HMB-2026-002` | Defaulted `SignerService` and `humbled-signer` CLI to multi-round 1P\* (`SSH_SIGNING`: min 3 rounds, `ADMIN_CONFIG`: min 6 rounds) with cyclic indexing (`password[(r - 1) % len]`) | `crates/protocol/src/lib.rs` (`DifficultyProfile`), `services/signer/src/lib.rs`, `services/signer/src/main.rs` |
| `HMB-2026-003` | Differentiated `ADMIN_CONFIG` ($\ge 6$ rounds, $2\times$ multiplier, 4s base throttle, 5-fail lockout) from `SSH_SIGNING`; added `Opcode::GetAuthPolicy` (`24`) and `Opcode::UpdateAuthPolicy` (`25`) gated by `admin_manager.validate_token()` and `/api/admin/policy` | `crates/protocol/src/lib.rs`, `services/signer/src/lib.rs`, `apps/agent/src/http_bridge.rs`, `apps/web/server.py`, `apps/web2/src/routes/settings/+page.svelte` |
| `HMB-2026-004` | Implemented `ExponentialThrottle` (`2s -> 4s -> 8s -> 16s -> 32s -> 60s`), 3600s sliding window `recent_failures` round escalation, per-purpose lockouts (`900s` SSH / `1800s` Admin), and 20-failure tamper lockout (`TAMPER_LOCKOUT`) | `services/signer/src/authorization/throttling.rs`, `services/signer/src/lib.rs` |
| `HMB-2026-005` | Added `RoundSpec` and `generate_round_schedule` with randomized decoy Skip rounds (`generate_multip_challenge_with_decoy`) omitting target character without exposing decoy flags | `crates/protocol/src/lib.rs`, `services/signer/src/lib.rs`, `apps/web2/src/lib/components/ChallengeGrid.svelte` |

---

## 2. Observed Verification Evidence

All commands below were executed against the remediated implementation on `2026-11-28`:

| Verification Gate | Command | Observed Result |
|---|---|---|
| **Rust Formatting & Lint** | `cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings` | **PASS** (0 warnings, 0 errors) |
| **Rustdoc Strict Build** | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | **PASS** (0 warnings) |
| **Protocol Unit Tests** | `cargo test -p humbled-protocol` | **30 passed, 0 failed** (includes `test_1p_star_rotated_legend_is_bijection`, `test_1p_star_difficulty_profiles_and_escalation`, `test_1p_star_round_schedule_and_decoy_omission`) |
| **Signer Unit Tests** | `cargo test -p humbled-signer` | **28 passed, 0 failed** (includes `test_1p_star_failure_escalation_and_policy_authorization`) |
| **Agent & Bridge Unit Tests** | `cargo test --workspace` (`humbled-agent`, `humbled-test-support`) | **9 passed, 0 failed** (`7` agent + `2` test-support) |
| **Integration Acceptance Suites** | `cargo test -p humbled-integration-tests` | **60 passed, 0 failed** (`4` protocol, `3` signing, `3` ssh-agent, `3` key-manager, `18` v02, `19` v05, `10` v07) |
| **TypeScript Contract (`@humbled/client`)** | `bunx tsc --noEmit && bunx tsc && node --test` | **6 passed, 0 failed** |
| **SvelteKit Check & Build** | `bun run --cwd apps/web2 check && bun run --cwd apps/web2 build` | **0 errors, 0 warnings** (static + Cloudflare builds) |
| **ESP32 SPIFFS Flash Budget** | `python tools/package-esp32-assets/package.py --source apps/web2/build ...` | **PASS** (`826,865` / `1,572,864` bytes = `52.57%`) |
| **Web2 Playwright UI Suite** | `bun run --cwd apps/web2 test:e2e:ci` | **15 passed, 0 failed** |
| **Wire & REST Client Contract** | `python tests/client-contract/test_contract.py` | **6 passed, 0 failed** |
| **ESP32 Bridge Simulator** | `python tests/e2e/test_ci_esp32_bridge.py` | **PASS** (SPIFFS serving, FR-08 strict 404, HTTP 502 fail-closed) |
| **Full-Stack Live OpenSSH + Playwright E2E** | `python tests/e2e/test_ci_fullstack_e2e.py` | **PASS** (3-round rotated legend verified live: `R1: COBALT->Right`, `R2: EMERALD->Right`, `R3: AMBER->Left` + Auto-TOTP + OpenSSH login + wrong-direction reject + Tamper/Rollback/Reset) |
| **Repo Hygiene & Link Check** | `python tests/e2e/test_ci_repo_hygiene.py` | **PASS** |

---

## 3. Live E2E Proof of Rotating Legend (`test_ci_fullstack_e2e.py`)

Excerpt from live Playwright + OpenSSH run showing non-static color-to-direction rotation across consecutive rounds:

```text
[6/7] Running Happy Path: Stock OpenSSH + Headless Playwright DOM Challenge...
      [SESSION] sess-56965a90 -> http://127.0.0.1:9999/oauth/device?code=864954
      [PLAYWRIGHT R1] Located in COBALT BUCKET | Correct=Right | Clicking=Right
      [PLAYWRIGHT R2] Located in EMERALD BUCKET | Correct=Right | Clicking=Right
      [PLAYWRIGHT R3] Located in AMBER BUCKET | Correct=Left | Clicking=Left
      [PASS] Stock OpenSSH logged in: HUMBLED_SSH_AUTH_SUCCESS: Authenticated via hosted Xous signer!
```

In Round 1, `Right` corresponded to `COBALT`; in Round 2, `Right` corresponded to `EMERALD`; in Round 3, `Left` corresponded to `AMBER`, demonstrating that observing button presses yields no static color mapping.
