#!/usr/bin/env python3
"""
verify_1p_star_fsm.py (v1.0)
============================
Bounded executable BFS model checker for the 1P* abstract authentication
workflow and striped OWC counter-pool state machine (canonical v1.0 spec).

Model Architecture:
  - Suite A separates E=1 Path B, E=1 Path A, and E>1 On-Die transition
    profiles via explicit stride_mode parameterization, enforcing terminal
    OWC_FAULT_HALT on adversarial seq_max > owc_tot tamper under E=1.
  - Class 1 signing uses a 3-commit volatile-context design: Commit 3
    persists the refunded counter tuple while volatile ram_op_ctx vanishes
    on transmit or power loss, preserving INV-10 (no post-reboot signing
    re-execution without a fresh Init and full authentication).
  - Suite F explicitly models PresenceSignal binding to full canonical
    h_init, NeedPP volatile request latching, bounded expiry, single-use
    consumption, reboot wipe of unconsumed presses, and persistent
    abuse_latch activation/ADMIN-only clearing (Commit1 => ValidFreshPP).

Suites Executed:
  Suite A — Core 3-Tier Abstract State Machine Exploration:
    - 10 Canonical E=1 Path B models: single-tier SSH (4,16), ADMIN (6,20),
      VAULT (6,30), and full 3-tier SSH+ADMIN+VAULT under Opt 1A/1B and
      strict-pp/esc-pp (unified F_MAX_GLOBAL = 5)
    - Dedicated 3-tier E=1 Path A fail-stop profile run
    - Dedicated 3-tier E>1 on-die non-snapshot profile run
    - 10 invariants (INV-1 .. INV-10) + arithmetic recovery check under
      uninterrupted legitimate owner access + cross-tier regression tests

  Suite B — 2-Caller Concurrent Init Interleaving (Positive + Negative):
    - Positive control (atomic CAS): 0 mutual-exclusion violations
    - Negative control (non-atomic check-then-set): exact race witness

  Suite C — Explicit Round-Index Progression (r = 1 .. n_sess):
    - Explores n_sess in {4, 6} against duplicate (r-1), out-of-order (r+1),
      premature final submission, and timeout/late packets

  Suite D — Scalar Numeric (seq, owc_epoch) Repeated Snapshot Restoration:
    - Negative control (E=4 write-then-increment): exact bypass witness
    - Positive control (E=1 increment-before-action): 0 bypassed guesses

  Suite E — Vector K-Word Striped OWC Counter-Pool Model (K=3, C_OWC=2):
    Explicitly models the physical K-word vector W = (w_0, ..., w_{K-1})
    with per-word write ceiling C_OWC (total capacity K * C_OWC = 6):
      1. Normal rotation across words (w_0 -> w_1 -> w_2)
      2. Single-word exhaustion and seamless rollover to next word
      3. Full-pool exhaustion -> terminal fail-closed OWC_FAULT_HALT
      4. Power loss during an OWC word increment (no-effect vs. committed)
      5. Power loss after OWC increment before ReRAM journal commit:
         - Path B (Canonical Default, E=1): 1-step lag on Class-1 commit
           triggers conservative penalty catch-up (f+1, d+1, max_tier) with
           0 extra OWC writes and NO bricking; Class-2 policy-bank swaps use
           a 2-tick OWC fence so rolling back a policy swap yields lag >= 2
           and halts fail-closed (0 rolled-back policies, 0 bypassed guesses;
           single power cut post-Tick-2 before journal commit intentionally
           halts fail-closed in OWC_FAULT_HALT, tracked by cl2_tick2_halts)
         - Path A (Optional Fail-Stop Profile, E=1): any lag != 0 triggers
           terminal OWC_FAULT_HALT (0 rolled-back commits)
         - Negative control: Path B WITHOUT 2-tick policy fence catches the
           exact policy-rollback witness
      6. E > 1 (E=2) striped-pool evaluation:
         - Positive control (on-die non-snapshot): 0 violations across
           rotation, lag reconciliation, and full-pool exhaustion
         - Negative control (E=2 with repeated snapshot replay): reproduces
           exact coarse-stride rollback bypass witness

  Suite F — PresenceSignal Binding, Immutable NeedPP Latch, & Class 2 abuse_latch:
    Complementary, separately exhaustive finite abstractions (not a single
    integrated 9-field lifecycle state space):
      Suite F.1 (Stateful 3-Tier Lifecycle Over (tier, payload) Projection & Class 2 abuse_latch):
        Models all 3 tiers (SSH, ADMIN, VAULT) x 2 payloads (P1, P2), explicit
        session phases (IDLE, CL1_SESS, CL2_SESS, CL2_PRE_EVAL, CL2_STAGED,
        CL2_TICK1, HALTED), immutable volatile NeedPP latching with latched
        presence requirement, dirty-counter clearing strictly upon completed
        authentication (never while a NeedPP latch is active), and full
        persistent abuse_latch (flags_u8 bit 0) clearing ONLY after completed
        ADMIN authentication + inactive-bank staging + 2-tick OWC Commit 3:
        - Positive controls (strict-pp & esc-pp + Class 2 abuse_latch): 0 violations
        - Negative controls (8): INV_F1 (payload subst.), INV_F2 (expiry),
          INV_F3 (replay), INV_F4 (post-reboot press), INV_F5 (mutable NeedPP
          replacement), INV_F6 (tier-omitted SSH->ADMIN), INV_F7 (esc-pp dirty
          clear bypassing pending NeedPP without PP), INV_F8 (premature
          abuse_latch clear before Class 2 Commit 3) -> 8/8 witnesses caught
      Suite F.2 (Exact Binary Eq. 1 Canonical SHA-256 h_init Single-Field Suite):
        Implements the exact Eq. (1) binary serializer SHA-256("1P*-INIT-v2" ||
        u32_be(policy_ver) || u8(op_tier) || u8(key_slot) || u8(pp_policy) ||
        u8(render_mode) || lp(rp_id) || lp(purpose) || payload_digest_256 ||
        rp_nonce_128) with strict NFC/ASCII/length validation and raw 32-byte /
        16-byte digests and nonces:
        - Fail-closed validation checks: rejects malformed/non-canonical inputs
        - Positive controls (9/9 fields): mutating any single field is rejected
        - Negative controls (9/9 fields): omitting any single field catches its
          exact 3-step substitution witness

Explicit Modeling Boundary (What This Script Does NOT Verify):
  - Physical Baochip-1x ReRAM preload/load/write silicon stages, physical OWC
    brownout atomicity (including binary-carry rollover; modeled as binary
    no-effect vs. completed), full uint64 wrap, bit-level KEK-MAC checks,
    Sv32 MMU page-table setup, cryptographic PRF/DRBG/hash security, RP-side
    persistent nonce consumption, dual-channel/chosen-display leakage (Sec. 5),
    compiled binary constant-time disassembly, and physical glitch/EM sensors.
  - Bounded recovery is an arithmetic check under uninterrupted legitimate
    owner access, not a temporal liveness proof under arbitrary fault storms.
  - INV-10 checks abstract volatile-context wipe and non-re-execution only,
    not cryptographic nonce uniqueness or RP-side idempotency.

Requirements: Python >= 3.10 (standard library only, zero external packages).
Usage:
  python3 verify_1p_star_fsm.py --option both --pp-mode both --d-max 6
"""

from __future__ import annotations

import argparse
import hashlib
import unicodedata
from collections import deque
from dataclasses import dataclass
from typing import Dict, List, Tuple


@dataclass(frozen=True)
class TierSpec:
    tier_id: int
    name: str
    n_base: int
    n_max: int
    f_max_tier: int


TIERS: Dict[int, TierSpec] = {
    1: TierSpec(tier_id=1, name="SSH", n_base=4, n_max=16, f_max_tier=4),
    2: TierSpec(tier_id=2, name="ADMIN", n_base=6, n_max=20, f_max_tier=4),
    3: TierSpec(tier_id=3, name="VAULT", n_base=6, n_max=30, f_max_tier=5),
}

F_MAX_GLOBAL: int = max(t.f_max_tier for t in TIERS.values())  # 5


def calc_n(tier_id: int, f: int, d: int, w_d: int = 1) -> int:
    """Derive active round count n from global persisted counters (f, d)."""
    spec = TIERS[tier_id]
    exp_penalty = (2 ** f - 1) if f > 0 else 0
    return min(spec.n_max, spec.n_base + exp_penalty + w_d * d)


# ==============================================================================
# SUITE A (v1.0): Core 3-Tier Abstract State Machine Exploration
#   - Strictly separates E=1 Path B, E=1 Path A, and E>1 On-Die transitions
#   - Uses 3-commit volatile-context signing (no false-positive SIGNING flag)
# ==============================================================================
def verify_fsm(
    option: str = "1A",
    pp_mode: str = "strict-pp",
    stride_mode: str = "E1_path_b",
    d_max: int = 6,
    w_d: int = 1,
    active_tiers: Tuple[int, ...] = (1, 2, 3),
) -> Dict[str, object]:
    """Exhaustively explore all reachable states of the 1P* abstract FSM (v1.0)."""
    assert option in ("1A", "1B")
    assert pp_mode in ("strict-pp", "esc-pp")
    assert stride_mode in ("E1_path_b", "E1_path_a", "E_gt1")

    f_max_global = max(TIERS[t].f_max_tier for t in active_tiers)
    max_tier_id = max(active_tiers)
    start = (
        0, 0, 0, 0, 0,          # nvm_f, nvm_d, nvm_btier, seq_ep, owc_ep
        False, False, False,    # ram_ready, busy_lock, ram_op_ctx
        "BOOT_START",           # phase
        0, 0, 0, False,         # op_tier, f_prev, d_prev, timer_expired
        False, 0, 0, 0, False,  # ghost: unpaid_delay, min_req_f, min_req_d, min_req_btier, interrupted_sign
    )

    visited = {start}
    queue = deque([(start, [])])
    violations: List[Tuple[str, tuple, List[str]]] = []
    stats = {
        "transitions_checked": 0,
        "torn_writes_checked": 0,
        "owc_reconciles_checked": 0,
        "pathb_penalties_applied": 0,
        "owc_halts_reached": 0,
        "tamper_seq_gt_owc_halts": 0,
        "power_yanks_checked": 0,
        "concurrent_inits_rejected": 0,
        "pp_gates_enforced": 0,
        "late_responses_rejected": 0,
        "executing_power_yanks": 0,
    }

    while queue:
        st, trace = queue.popleft()
        (
            nvm_f, nvm_d, nvm_btier, seq_ep, owc_ep,
            ram_ready, busy_lock, ram_op_ctx, phase,
            op_tier, f_prev, d_prev, timer_expired,
            unpaid_delay, min_req_f, min_req_d, min_req_btier, interrupted_sign,
        ) = st

        if phase == "IN_SESSION" and unpaid_delay:
            violations.append(("INV1_UNPAID_BOOT_DELAY", st, trace)); break
        if phase in ("IN_SESSION", "FINAL_EVAL") and nvm_f < min_req_f:
            violations.append(("INV2_FAILURE_DOWNGRADE", st, trace)); break
        if phase == "IN_SESSION" and f_prev == min_req_f and d_prev < min_req_d:
            violations.append(("INV3_DIRTY_BYPASS", st, trace)); break
        if option == "1A" and phase == "BOOT_DELAYING" and nvm_btier < min_req_btier:
            violations.append(("INV4_BOOT_TIER_DOWNGRADE", st, trace)); break
        if phase in ("AUTH_COMMIT", "EXECUTING_SIGN") and timer_expired:
            violations.append(("INV5_LATE_RESPONSE_ACCEPTED", st, trace)); break
        if phase == "READY" and (not ram_ready or busy_lock or ram_op_ctx):
            violations.append(("INV6_READY_LOCK_INCONSISTENT", st, trace)); break
        if phase == "IN_SESSION" and calc_n(op_tier, f_prev, d_prev, w_d) < TIERS[op_tier].n_base:
            violations.append(("INV7_POLICY_TIER_FLOOR_VIOLATED", st, trace)); break
        if phase in ("PHASE1_COMMIT", "IN_SESSION", "PHASE2_COMMIT", "FINAL_EVAL", "AUTH_COMMIT", "EXECUTING_SIGN"):
            if ram_ready or not busy_lock:
                violations.append(("INV8_CONCURRENT_INIT_RACE", st, trace)); break
        if phase in ("READY", "PHASE1_COMMIT", "IN_SESSION", "PHASE2_COMMIT", "FINAL_EVAL", "AUTH_COMMIT", "EXECUTING_SIGN"):
            if seq_ep != owc_ep:
                violations.append(("INV9_UNRECONCILED_OWC_STATE", st, trace)); break
        if phase == "OWC_FAULT_HALT" and (ram_ready or busy_lock or ram_op_ctx):
            violations.append(("INV9_HALT_FLAG_VIOLATED", st, trace)); break
        if phase == "BOOT_START" and ram_op_ctx:
            violations.append(("INV10_VOLATILE_CTX_SURVIVED_REBOOT", st, trace)); break
        if phase == "EXECUTING_SIGN" and (not ram_op_ctx or interrupted_sign):
            violations.append(("INV10_REEXECUTED_INTERRUPTED_SIGNING", st, trace)); break

        next_states: List[Tuple[str, tuple]] = []

        # Universal power yank (wipes volatile RAM: ram_ready, busy_lock, ram_op_ctx)
        py_unpaid, py_min_f, py_min_d, py_min_btier, py_interrupted = (
            unpaid_delay, min_req_f, min_req_d, min_req_btier, interrupted_sign
        )
        if phase == "IN_SESSION":
            py_unpaid = True
            py_min_d = min(d_max, d_prev + 1)
            if option == "1A":
                py_min_btier = max(min_req_btier, op_tier)
        elif phase == "FINAL_EVAL":
            py_unpaid = True
            py_min_f = min(f_max_global, f_prev + 1)
            py_min_d = d_prev
            if option == "1A":
                py_min_btier = max(min_req_btier, op_tier)
        elif phase == "EXECUTING_SIGN":
            stats["executing_power_yanks"] += 1
            py_unpaid = (nvm_f > 0 or nvm_d > 0)
            py_min_f, py_min_d = nvm_f, nvm_d
            py_min_btier = nvm_btier if option == "1A" else 0
            py_interrupted = True

        stats["power_yanks_checked"] += 1
        next_states.append((
            f"POWER_YANK@{phase}",
            (
                nvm_f, nvm_d, nvm_btier, seq_ep, owc_ep,
                False, False, False, "BOOT_START",
                0, 0, 0, False,
                py_unpaid, py_min_f, py_min_d, py_min_btier, py_interrupted,
            ),
        ))

        if phase != "READY":
            stats["concurrent_inits_rejected"] += 1
            next_states.append(("CONCURRENT_INIT_REJECT", st))

        if phase == "BOOT_START":
            if stride_mode in ("E1_path_b", "E1_path_a"):
                if owc_ep == seq_ep:
                    if nvm_f > 0 or nvm_d > 0:
                        next_states.append((
                            "START_BOOT_DELAY",
                            (nvm_f, nvm_d, nvm_btier, 0, 0,
                             False, False, False, "BOOT_DELAYING", 0, 0, 0, False,
                             unpaid_delay, min_req_f, min_req_d, min_req_btier, interrupted_sign),
                        ))
                    else:
                        next_states.append((
                            "CLEAN_BOOT",
                            (nvm_f, nvm_d, nvm_btier, 0, 0,
                             True, False, False, "READY", 0, 0, 0, False,
                             False, 0, 0, 0, interrupted_sign),
                        ))
                elif stride_mode == "E1_path_b" and owc_ep == seq_ep + 1:
                    stats["pathb_penalties_applied"] += 1
                    pf = min(f_max_global, nvm_f + 1)
                    pd = min(d_max, nvm_d + 1)
                    pbt = max_tier_id if option == "1A" else 0
                    next_states.append((
                        "PATHB_1STEP_PENALTY_RECONCILE",
                        (pf, pd, pbt, 0, 0,
                         False, False, False, "BOOT_DELAYING", 0, 0, 0, False,
                         True, max(min_req_f, pf), max(min_req_d, pd), max(min_req_btier, pbt), interrupted_sign),
                    ))
                    stats["torn_writes_checked"] += 1
                    next_states.append((
                        "PATHB_CATCHUP_TORN_REBOOT",
                        (nvm_f, nvm_d, nvm_btier, seq_ep, owc_ep,
                         False, False, False, "BOOT_START", 0, 0, 0, False,
                         True, min_req_f, min_req_d, min_req_btier, interrupted_sign),
                    ))
                else:
                    # E=1: lag >= 2, ANY seq_ep > owc_ep (tamper), or Path A lag != 0 -> terminal halt
                    stats["owc_halts_reached"] += 1
                    if seq_ep > owc_ep:
                        stats["tamper_seq_gt_owc_halts"] += 1
                    next_states.append((
                        "BOOT_E1_TAMPER_OR_LAG_HALT",
                        (nvm_f, nvm_d, nvm_btier, seq_ep, owc_ep,
                         False, False, False, "OWC_FAULT_HALT", 0, 0, 0, False,
                         True, min_req_f, min_req_d, min_req_btier, interrupted_sign),
                    ))
            else:
                # On-die non-snapshot E > 1 profile
                if seq_ep == owc_ep:
                    if nvm_f > 0 or nvm_d > 0:
                        next_states.append((
                            "START_BOOT_DELAY",
                            (nvm_f, nvm_d, nvm_btier, 0, 0,
                             False, False, False, "BOOT_DELAYING", 0, 0, 0, False,
                             unpaid_delay, min_req_f, min_req_d, min_req_btier, interrupted_sign),
                        ))
                    else:
                        next_states.append((
                            "CLEAN_BOOT",
                            (nvm_f, nvm_d, nvm_btier, 0, 0,
                             True, False, False, "READY", 0, 0, 0, False,
                             False, 0, 0, 0, interrupted_sign),
                        ))
                elif seq_ep == owc_ep + 1:
                    next_states.append((
                        "ENTER_BOOT_RECONCILE",
                        (nvm_f, nvm_d, nvm_btier, seq_ep, owc_ep,
                         False, False, False, "BOOT_RECONCILE", 0, 0, 0, False,
                         unpaid_delay, min_req_f, min_req_d, min_req_btier, interrupted_sign),
                    ))
                else:
                    stats["owc_halts_reached"] += 1
                    next_states.append((
                        "BOOT_EGT1_TAMPER_HALT",
                        (nvm_f, nvm_d, nvm_btier, seq_ep, owc_ep,
                         False, False, False, "OWC_FAULT_HALT", 0, 0, 0, False,
                         True, min_req_f, min_req_d, min_req_btier, interrupted_sign),
                    ))

        elif phase == "BOOT_RECONCILE":
            stats["owc_reconciles_checked"] += 1
            if nvm_f > 0 or nvm_d > 0:
                next_states.append((
                    "RECONCILE_OK_DELAY",
                    (nvm_f, nvm_d, nvm_btier, 0, 0,
                     False, False, False, "BOOT_DELAYING", 0, 0, 0, False,
                     unpaid_delay, min_req_f, min_req_d, min_req_btier, interrupted_sign),
                ))
            else:
                next_states.append((
                    "RECONCILE_OK_READY",
                    (nvm_f, nvm_d, nvm_btier, 0, 0,
                     True, False, False, "READY", 0, 0, 0, False,
                     False, 0, 0, 0, interrupted_sign),
                ))
            stats["owc_halts_reached"] += 1
            next_states.append((
                "RECONCILE_OWC_FAIL_HALT",
                (nvm_f, nvm_d, nvm_btier, seq_ep, owc_ep,
                 False, False, False, "OWC_FAULT_HALT", 0, 0, 0, False,
                 True, min_req_f, min_req_d, min_req_btier, interrupted_sign),
            ))

        elif phase == "OWC_FAULT_HALT":
            pass

        elif phase == "BOOT_DELAYING":
            next_states.append((
                "FINISH_BOOT_DELAY",
                (nvm_f, nvm_d, nvm_btier, 0, 0,
                 True, False, False, "READY", 0, 0, 0, False,
                 False, min_req_f, min_req_d, min_req_btier, interrupted_sign),
            ))

        elif phase == "READY":
            next_states.append((
                "ADV_NVM_ROLLBACK_LAG2_REBOOT",
                (nvm_f, nvm_d, nvm_btier, 0, 2,
                 False, False, False, "BOOT_START", 0, 0, 0, False,
                 True, min_req_f, min_req_d, min_req_btier, interrupted_sign),
            ))
            if stride_mode in ("E1_path_b", "E1_path_a"):
                next_states.append((
                    "ADV_TAMPER_SEQ_GT_OWC_REBOOT",
                    (nvm_f, nvm_d, nvm_btier, 1, 0,
                     False, False, False, "BOOT_START", 0, 0, 0, False,
                     True, min_req_f, min_req_d, min_req_btier, interrupted_sign),
                ))
            for t in active_tiers:
                pp_required = (pp_mode == "strict-pp") or (nvm_f + nvm_d >= 1) or (t >= 2)
                if pp_required:
                    stats["pp_gates_enforced"] += 1
                    next_states.append((f"INIT_T{t}_BAD_OR_NO_PP_REJECT", st))
                # Fresh Init begins a brand-new operation context, clearing prior interrupted_sign
                next_states.append((
                    f"BEGIN_PHASE1_T{t}",
                    (nvm_f, nvm_d, nvm_btier, 0, 0,
                     False, True, False, "PHASE1_COMMIT", t, nvm_f, nvm_d, False,
                     unpaid_delay, min_req_f, min_req_d, min_req_btier, False),
                ))

        elif phase == "PHASE1_COMMIT":
            new_d = min(d_max, d_prev + 1)
            new_btier = max(nvm_btier, op_tier) if option == "1A" else 0
            next_states.append((
                "PHASE1_COMMIT_OK_EMIT_R1",
                (nvm_f, new_d, new_btier, 0, 0,
                 False, True, False, "IN_SESSION", op_tier, f_prev, d_prev, False,
                 unpaid_delay, min_req_f, min_req_d, min_req_btier, False),
            ))
            if stride_mode in ("E1_path_b", "E1_path_a"):
                next_states.append((
                    "PHASE1_OWC_AHEAD_1_REBOOT",
                    (nvm_f, nvm_d, nvm_btier, 0, 1,
                     False, False, False, "BOOT_START", 0, 0, 0, False,
                     True, min_req_f, min_req_d, min_req_btier, False),
                ))
            else:
                next_states.append((
                    "PHASE1_OWC_LAG_REBOOT",
                    (nvm_f, new_d, new_btier, 1, 0,
                     False, False, False, "BOOT_START", 0, 0, 0, False,
                     True, min_req_f, new_d, new_btier if option == "1A" else 0, False),
                ))
            stats["torn_writes_checked"] += 1
            next_states.append((
                "PHASE1_TORN_WRITE_REBOOT",
                (nvm_f, nvm_d, nvm_btier, 0, 0,
                 False, False, False, "BOOT_START", 0, 0, 0, False,
                 unpaid_delay, min_req_f, min_req_d, min_req_btier, False),
            ))

        elif phase == "IN_SESSION":
            new_btier_req = max(min_req_btier, op_tier) if option == "1A" else 0
            if not timer_expired:
                next_states.append((
                    "TIMER_EXPIRE",
                    (nvm_f, nvm_d, nvm_btier, 0, 0,
                     False, True, False, "IN_SESSION", op_tier, f_prev, d_prev, True,
                     unpaid_delay, min_req_f, min_req_d, min_req_btier, False),
                ))
                next_states.append((
                    "HOST_ABORT_OR_TIMEOUT_REBOOT",
                    (nvm_f, nvm_d, nvm_btier, 0, 0,
                     False, False, False, "BOOT_START", 0, 0, 0, False,
                     True, min_req_f, min(d_max, d_prev + 1), new_btier_req, False),
                ))
            if timer_expired:
                stats["late_responses_rejected"] += 1
                next_states.append((
                    "LATE_RESPONSE_REJECT_REBOOT",
                    (nvm_f, nvm_d, nvm_btier, 0, 0,
                     False, False, False, "BOOT_START", 0, 0, 0, False,
                     True, min_req_f, min(d_max, d_prev + 1), new_btier_req, False),
                ))
            else:
                next_states.append((
                    "BEGIN_PHASE2_COMMIT",
                    (nvm_f, nvm_d, nvm_btier, 0, 0,
                     False, True, False, "PHASE2_COMMIT", op_tier, f_prev, d_prev, False,
                     unpaid_delay, min_req_f, min_req_d, min_req_btier, False),
                ))

        elif phase == "PHASE2_COMMIT":
            new_btier_req = max(min_req_btier, op_tier) if option == "1A" else 0
            f_arm = min(f_max_global, f_prev + 1)
            next_states.append((
                "PHASE2_COMMIT_OK",
                (f_arm, d_prev, nvm_btier, 0, 0,
                 False, True, False, "FINAL_EVAL", op_tier, f_prev, d_prev, False,
                 unpaid_delay, max(min_req_f, f_arm), min_req_d, min_req_btier, False),
            ))
            if stride_mode in ("E1_path_b", "E1_path_a"):
                next_states.append((
                    "PHASE2_OWC_AHEAD_1_REBOOT",
                    (nvm_f, nvm_d, nvm_btier, 0, 1,
                     False, False, False, "BOOT_START", 0, 0, 0, False,
                     True, min_req_f, min(d_max, d_prev + 1), new_btier_req, False),
                ))
            else:
                next_states.append((
                    "PHASE2_OWC_LAG_REBOOT",
                    (f_arm, d_prev, nvm_btier, 1, 0,
                     False, False, False, "BOOT_START", 0, 0, 0, False,
                     True, max(min_req_f, f_arm), d_prev, new_btier_req, False),
                ))
            stats["torn_writes_checked"] += 1
            next_states.append((
                "PHASE2_TORN_WRITE_REBOOT",
                (nvm_f, nvm_d, nvm_btier, 0, 0,
                 False, False, False, "BOOT_START", 0, 0, 0, False,
                 True, min_req_f, min(d_max, d_prev + 1), new_btier_req, False),
            ))

        elif phase == "FINAL_EVAL":
            new_btier_req = max(min_req_btier, op_tier) if option == "1A" else 0
            next_states.append((
                "EVAL_VALID_BEGIN_REFUND",
                (nvm_f, nvm_d, nvm_btier, 0, 0,
                 False, True, False, "AUTH_COMMIT", op_tier, f_prev, d_prev, False,
                 unpaid_delay, min_req_f, min_req_d, min_req_btier, False),
            ))
            next_states.append((
                "EVAL_FAIL_REBOOT",
                (nvm_f, nvm_d, nvm_btier, 0, 0,
                 False, False, False, "BOOT_START", 0, 0, 0, False,
                 True, nvm_f, nvm_d, new_btier_req, False),
            ))

        elif phase == "AUTH_COMMIT":
            nf, nd = max(0, f_prev - 1), max(0, d_prev - 1)
            nbt = 0 if (nf == 0 and nd == 0) else nvm_btier
            new_btier_req = max(min_req_btier, op_tier) if option == "1A" else 0
            next_states.append((
                "AUTH_REFUND_OK_ENTER_SIGNING",
                (nf, nd, nbt, 0, 0,
                 False, True, True, "EXECUTING_SIGN", op_tier, 0, 0, False,
                 False, nf, nd, nbt if option == "1A" else 0, False),
            ))
            next_states.append((
                "AUTH_STATEFUL_DUALBANK_SWAP_READY",
                (nf, nd, nbt, 0, 0,
                 True, False, False, "READY", 0, 0, 0, False,
                 False, nf, nd, nbt if option == "1A" else 0, False),
            ))
            if stride_mode in ("E1_path_b", "E1_path_a"):
                next_states.append((
                    "AUTH_OWC_AHEAD_1_REBOOT",
                    (nvm_f, nvm_d, nvm_btier, 0, 1,
                     False, False, False, "BOOT_START", 0, 0, 0, False,
                     True, nvm_f, nvm_d, new_btier_req, False),
                ))
            else:
                next_states.append((
                    "AUTH_OWC_LAG_FAIL_CLOSED",
                    (nf, nd, nbt, 1, 0,
                     False, False, False, "BOOT_START", 0, 0, 0, False,
                     (nf > 0 or nd > 0), nf, nd, nbt if option == "1A" else 0, True),
                ))
            stats["torn_writes_checked"] += 1
            next_states.append((
                "AUTH_TORN_WRITE_FAIL_CLOSED",
                (nvm_f, nvm_d, nvm_btier, 0, 0,
                 False, False, False, "BOOT_START", 0, 0, 0, False,
                 True, nvm_f, nvm_d, new_btier_req, False),
            ))

        elif phase == "EXECUTING_SIGN":
            next_states.append((
                "SIGN_TX_WIPE_SET_READY",
                (nvm_f, nvm_d, nvm_btier, 0, 0,
                 True, False, False, "READY", 0, 0, 0, False,
                 False, nvm_f, nvm_d, nvm_btier if option == "1A" else 0, False),
            ))

        for act, nxt in next_states:
            stats["transitions_checked"] += 1
            if nxt not in visited:
                visited.add(nxt)
                queue.append((nxt, trace + [act]))

    # Fidelity assertions: E=1 never runs E>1 BOOT_RECONCILE and always halts on seq > owc
    if stride_mode in ("E1_path_b", "E1_path_a"):
        assert stats["owc_reconciles_checked"] == 0
        assert stats["tamper_seq_gt_owc_halts"] > 0
        if stride_mode == "E1_path_a":
            assert stats["pathb_penalties_applied"] == 0
    else:
        assert stats["owc_reconciles_checked"] > 0
        assert stats["pathb_penalties_applied"] == 0

    ready_nvm_tuples = sorted({(s[0], s[1], s[2]) for s in visited if s[8] == "READY"})
    max_recovery_steps = 0
    for f0, d0, bt0 in ready_nvm_tuples:
        cf, cd, cbt, steps = f0, d0, bt0, 0
        while cf > 0 or cd > 0:
            cf, cd = max(0, cf - 1), max(0, cd - 1)
            cbt = 0 if (cf == 0 and cd == 0) else cbt
            steps += 1
            if steps > max(f_max_global, d_max) + 1:
                violations.append(("LIVENESS_STUCK", (f0, d0, bt0), []))
                break
        assert cbt == 0
        max_recovery_steps = max(max_recovery_steps, steps)

    return {
        "option": option, "pp_mode": pp_mode, "stride_mode": stride_mode,
        "f_max_global": f_max_global, "d_max": d_max,
        "reachable_states": len(visited), "ready_nvm_states": len(ready_nvm_tuples),
        "max_recovery_logins": max_recovery_steps, "violations": violations, "stats": stats,
    }


# ==============================================================================
# SUITE B: 2-Caller Concurrent Init Interleaving
# ==============================================================================
def verify_concurrent_init_interleaving(atomic_cas: bool = True) -> Dict[str, object]:
    start = (False, "IDLE", "IDLE")
    visited, queue, violations, transitions = {start}, deque([(start, [])]), [], 0
    while queue:
        (lock_held, pcA, pcB), trace = queue.popleft()
        if pcA == "ENTER_CS" and pcB == "ENTER_CS":
            violations.append(("MUTEX_VIOLATION_BOTH_IN_PHASE1", (lock_held, pcA, pcB), trace))
            break
        cands = []
        for who, pc, other in (("A", pcA, pcB), ("B", pcB, pcA)):
            mk = lambda nl, np: (nl, np, other) if who == "A" else (nl, other, np)
            if pc == "IDLE":
                if atomic_cas:
                    cands.append((f"{who}:CAS_ACQUIRE_OK", mk(True, "ENTER_CS")) if not lock_held else (f"{who}:CAS_BUSY", mk(lock_held, "BUSY")))
                else:
                    cands.append((f"{who}:CHECK_SEES_FREE", mk(lock_held, "READ_FREE")) if not lock_held else (f"{who}:CHECK_SEES_BUSY", mk(lock_held, "BUSY")))
            elif pc == "READ_FREE":
                cands.append((f"{who}:NONATOMIC_SET_LOCK_ENTER_CS", mk(True, "ENTER_CS")))
            elif pc == "ENTER_CS":
                cands.append((f"{who}:RELEASE_LOCK_DONE", mk(False, "DONE")))
        for act, nxt in cands:
            transitions += 1
            if nxt not in visited:
                visited.add(nxt); queue.append((nxt, trace + [act]))
    return {"reachable_states": len(visited), "transitions_checked": transitions, "violations": violations}


# ==============================================================================
# SUITE C: Explicit Round-Index Progression (r = 1 .. n_sess)
# ==============================================================================
def verify_round_progression(n_sess: int = 6) -> Dict[str, object]:
    start = (1, False, False)
    visited, queue, violations = {start}, deque([start]), []
    rejected_dup = rejected_ooo = rejected_premature = rejected_late = transitions = 0
    while queue:
        r, evaluated, aborted = queue.popleft()
        if evaluated and r != n_sess:
            violations.append(f"PREMATURE_EVAL_AT_R={r}"); break
        if evaluated or aborted:
            continue
        transitions += 1
        nxt = (r + 1, False, False) if r < n_sess else (n_sess, True, False)
        if nxt not in visited: visited.add(nxt); queue.append(nxt)
        if r > 1:
            transitions += 1; rejected_dup += 1
            nxt = (r, False, True)
            if nxt not in visited: visited.add(nxt); queue.append(nxt)
        if r < n_sess:
            transitions += 1; rejected_ooo += 1
            nxt = (r, False, True)
            if nxt not in visited: visited.add(nxt); queue.append(nxt)
            transitions += 1; rejected_premature += 1
            nxt = (r, False, True)
            if nxt not in visited: visited.add(nxt); queue.append(nxt)
        transitions += 1; rejected_late += 1
        nxt = (r, False, True)
        if nxt not in visited: visited.add(nxt); queue.append(nxt)
    return {"n_sess": n_sess, "reachable_states": len(visited), "transitions_checked": transitions,
            "rejected_dup": rejected_dup, "rejected_ooo": rejected_ooo,
            "rejected_premature": rejected_premature, "rejected_late": rejected_late, "violations": violations}


# ==============================================================================
# SUITE D: Scalar Numeric (seq, owc_epoch) Repeated Snapshot Restoration
# ==============================================================================
def verify_repeated_snapshot_rollback(stride_e: int = 1, inc_before_action: bool = True, max_seq: int = 6) -> Dict[str, object]:
    start = (0, 0, 0, False, frozenset({(0, 0)}), 0, False)
    visited, queue = {start}, deque([(start, [])])
    bypass_witness, halts, restores_tested, transitions = None, 0, 0, 0
    while queue:
        st, trace = queue.popleft()
        seq, f, owc_ep, halted, snaps, max_f_seen, bypassed = st
        if bypassed:
            bypass_witness = (st, trace); break
        if halted:
            halts += 1; continue
        cands = []
        if seq + 1 <= max_seq:
            new_seq, new_f = seq + 1, min(F_MAX_GLOBAL, f + 1)
            if inc_before_action:
                new_owc = owc_ep + 1
                cands.append((f"PWR_CUT_AFTER_OWC_INC@{new_owc}", (seq, f, new_owc, True, snaps, max_f_seen, False)))
            else:
                new_owc = new_seq // stride_e
            cands.append((f"FAIL_COMMIT(seq={new_seq},f={new_f},owc={new_owc})",
                          (new_seq, new_f, new_owc, False, snaps | {(new_seq, new_f)}, max(max_f_seen, new_f), False)))
        for s_seq, s_f in snaps:
            if (s_seq, s_f) == (seq, f): continue
            restores_tested += 1
            if inc_before_action:
                if s_seq < owc_ep:
                    cands.append((f"RESTORE_BLOCKED_HALT(seq={s_seq}<owc={owc_ep})", (s_seq, s_f, owc_ep, True, snaps, max_f_seen, False)))
                else:
                    cands.append((f"RESTORE_ACCEPTED(seq={s_seq},f={s_f},owc={owc_ep})", (s_seq, s_f, owc_ep, False, snaps, max_f_seen, s_f < max_f_seen)))
            else:
                exp_ep = s_seq // stride_e
                if exp_ep < owc_ep:
                    cands.append((f"RESTORE_BLOCKED_HALT(exp={exp_ep}<owc={owc_ep})", (s_seq, s_f, owc_ep, True, snaps, max_f_seen, False)))
                else:
                    cands.append((f"RESTORE_BYPASS(seq={s_seq},f={s_f}<max_f={max_f_seen},owc={owc_ep})", (s_seq, s_f, owc_ep, False, snaps, max_f_seen, s_f < max_f_seen)))
        for act, nxt in cands:
            transitions += 1
            if nxt not in visited: visited.add(nxt); queue.append((nxt, trace + [act]))
    return {"reachable_states": len(visited), "transitions_checked": transitions,
            "restores_tested": restores_tested, "halts_triggered": halts,
            "bypass_found": bypass_witness is not None, "bypass_trace": bypass_witness[1] if bypass_witness else []}


# ==============================================================================
# SUITE E: Vector K-Word Striped OWC Counter-Pool Model (E=1 Path B/A & E=2)
# ==============================================================================
def _inc_striped_pool(pool: Tuple[int, ...], cap: int) -> Tuple[bool, Tuple[int, ...], bool]:
    """Increment the lowest-index non-exhausted word in vector pool W = (w_0, ..., w_{K-1})."""
    for idx, val in enumerate(pool):
        if val < cap:
            lst = list(pool)
            lst[idx] = val + 1
            rotated = (lst[idx] == cap) and (idx + 1 < len(pool))
            return True, tuple(lst), rotated
    return False, pool, False


def verify_striped_owc_pool(
    mode: str = "path_b",
    k_words: int = 3,
    word_cap: int = 2,
    policy_2tick_fence: bool = True,
) -> Dict[str, object]:
    """Exhaustive BFS over K-word striped OWC pool W = (w_0, ..., w_{K-1}) under E=1."""
    assert mode in ("path_b", "path_a", "path_b_no_fence")
    init_pool = (0,) * k_words
    init_snap = (0, 0, 1)  # (seq, f, pver)
    start = (init_pool, 0, 0, 1, False, frozenset({init_snap}), 0, 1)

    visited = {start}
    queue = deque([(start, [])])
    violations: List[Tuple[str, tuple, List[str]]] = []
    stats = {
        "transitions_checked": 0,
        "rotations_observed": 0,
        "exhaustion_halts": 0,
        "pwr_cut_during_inc_no_effect": 0,
        "pwr_cut_after_inc_before_jrn": 0,
        "pathb_recoveries": 0,
        "restores_tested": 0,
        "restore_halts": 0,
        "cl2_tick2_halts": 0,
        "policy_swaps_done": 0,
    }

    def boot_reconcile(
        pool: Tuple[int, ...], s_seq: int, s_f: int, s_pver: int,
        snaps: frozenset, mf: int, mp: int, act_tag: str
    ) -> List[Tuple[str, tuple]]:
        owc_tot = sum(pool)
        if owc_tot == s_seq:
            return [(act_tag + "->SYNC_OK", (pool, s_seq, s_f, s_pver, False, snaps, mf, mp))]
        if mode == "path_a":
            stats["restore_halts"] += 1
            return [(act_tag + "->PATHA_HALT", (pool, s_seq, s_f, s_pver, True, snaps, mf, mp))]
        if owc_tot == s_seq + 1:
            stats["pathb_recoveries"] += 1
            nf = min(F_MAX_GLOBAL, s_f + 1)
            new_snaps = snaps | {(owc_tot, nf, s_pver)}
            return [(act_tag + f"->PATHB_PENALTY(seq={owc_tot},f={nf})",
                     (pool, owc_tot, nf, s_pver, False, new_snaps, max(mf, nf), mp))]
        stats["restore_halts"] += 1
        return [(act_tag + f"->LAG{owc_tot - s_seq}_HALT", (pool, s_seq, s_f, s_pver, True, snaps, mf, mp))]

    while queue:
        st, trace = queue.popleft()
        pool, seq, f, pver, halted, snaps, max_f, max_pver = st

        if not halted:
            if f < max_f:
                violations.append(("INV_E1_COUNTER_DOWNGRADE", st, trace)); break
            if pver < max_pver:
                violations.append(("INV_E2_POLICY_ROLLBACK", st, trace)); break
            if sum(pool) > k_words * word_cap:
                violations.append(("INV_E3_POOL_OVERFLOW", st, trace)); break
        else:
            continue

        cands: List[Tuple[str, tuple]] = []

        ok1, p1, rot1 = _inc_striped_pool(pool, word_cap)
        if not ok1:
            stats["exhaustion_halts"] += 1
            cands.append(("CL1_POOL_EXHAUSTED_HALT", (pool, seq, f, pver, True, snaps, max_f, max_pver)))
        else:
            if rot1:
                stats["rotations_observed"] += 1
            stats["pwr_cut_during_inc_no_effect"] += 1
            cands += boot_reconcile(pool, seq, f, pver, snaps, max_f, max_pver, "CL1_PWRCUT_PRE_INC")
            stats["pwr_cut_after_inc_before_jrn"] += 1
            cands += boot_reconcile(p1, seq, f, pver, snaps, max_f, max_pver, "CL1_PWRCUT_POST_INC")
            nseq, nf = sum(p1), min(F_MAX_GLOBAL, f + 1)
            cands.append((
                f"CL1_FAIL_COMMIT(W={p1},seq={nseq},f={nf})",
                (p1, nseq, nf, pver, False, snaps | {(nseq, nf, pver)}, max(max_f, nf), max_pver),
            ))

        need_2ticks = (mode == "path_b" and policy_2tick_fence)
        if need_2ticks:
            ok_a, pa, rot_a = _inc_striped_pool(pool, word_cap)
            ok_b, pb, rot_b = _inc_striped_pool(pa, word_cap) if ok_a else (False, pa, False)
            if not (ok_a and ok_b):
                stats["exhaustion_halts"] += 1
                cands.append(("CL2_POOL_EXHAUSTED_HALT", (pool, seq, f, pver, True, snaps, max_f, max_pver)))
            else:
                if rot_a or rot_b:
                    stats["rotations_observed"] += 1
                stats["pwr_cut_after_inc_before_jrn"] += 1
                cands += boot_reconcile(pa, seq, f, pver, snaps, max_f, max_pver, "CL2_PWRCUT_TICK1")
                stats["cl2_tick2_halts"] += 1
                cands += boot_reconcile(pb, seq, f, pver, snaps, max_f, max_pver, "CL2_PWRCUT_TICK2")
                stats["policy_swaps_done"] += 1
                nseq, npver = sum(pb), pver + 1
                cands.append((
                    f"CL2_POLICY_SWAP_2TICK(W={pb},seq={nseq},pver={npver})",
                    (pb, nseq, f, npver, False, snaps | {(nseq, f, npver)}, max_f, max(max_pver, npver)),
                ))
        else:
            ok_a, pa, rot_a = _inc_striped_pool(pool, word_cap)
            if not ok_a:
                stats["exhaustion_halts"] += 1
                cands.append(("CL2_POOL_EXHAUSTED_HALT", (pool, seq, f, pver, True, snaps, max_f, max_pver)))
            else:
                if rot_a:
                    stats["rotations_observed"] += 1
                stats["policy_swaps_done"] += 1
                nseq, npver = sum(pa), pver + 1
                cands.append((
                    f"CL2_POLICY_SWAP_1TICK(W={pa},seq={nseq},pver={npver})",
                    (pa, nseq, f, npver, False, snaps | {(nseq, f, npver)}, max_f, max(max_pver, npver)),
                ))

        for s_seq, s_f, s_pver in snaps:
            if (s_seq, s_f, s_pver) == (seq, f, pver):
                continue
            stats["restores_tested"] += 1
            cands += boot_reconcile(
                pool, s_seq, s_f, s_pver, snaps, max_f, max_pver,
                f"RESTORE(seq={s_seq},f={s_f},pver={s_pver})"
            )

        for act, nxt in cands:
            stats["transitions_checked"] += 1
            if nxt not in visited:
                visited.add(nxt)
                queue.append((nxt, trace + [act]))

    return {
        "mode": mode, "k_words": k_words, "word_cap": word_cap,
        "reachable_states": len(visited), "violations": violations, "stats": stats,
    }


def verify_striped_owc_pool_stride_e(
    stride_e: int = 2,
    k_words: int = 3,
    word_cap: int = 2,
    allow_snapshot_restore: bool = False,
) -> Dict[str, object]:
    """Exhaustive BFS over K-word striped OWC pool W = (w_0, ..., w_{K-1}) under E > 1."""
    init_pool = (0,) * k_words
    max_seq = k_words * word_cap * stride_e
    start = (init_pool, 0, 0, False, frozenset({(0, 0)}), 0)
    visited, queue = {start}, deque([(start, [])])
    violations: List[Tuple[str, tuple, List[str]]] = []
    stats = {"transitions_checked": 0, "rotations_observed": 0, "lag_reconciles": 0,
             "exhaustion_halts": 0, "restores_tested": 0}

    while queue:
        st, trace = queue.popleft()
        pool, seq, f, halted, snaps, max_f = st
        if not halted and f < max_f:
            violations.append(("INV_E_GT1_COUNTER_DOWNGRADE", st, trace)); break
        if halted:
            continue
        cands: List[Tuple[str, tuple]] = []
        if seq + 1 <= max_seq:
            nseq, nf = seq + 1, min(F_MAX_GLOBAL, f + 1)
            need_owc = (nseq // stride_e) > sum(pool)
            if need_owc:
                ok, p1, rot = _inc_striped_pool(pool, word_cap)
                if not ok:
                    stats["exhaustion_halts"] += 1
                    cands.append(("E_GT1_POOL_EXHAUST_HALT", (pool, nseq, nf, True, snaps, max(max_f, nf))))
                else:
                    if rot:
                        stats["rotations_observed"] += 1
                    stats["lag_reconciles"] += 1
                    cands.append((f"E_GT1_LAG_RECONCILE(W={p1},seq={nseq},f={nf})",
                                  (p1, nseq, nf, False, snaps | {(nseq, nf)}, max(max_f, nf))))
            else:
                cands.append((f"E_GT1_COMMIT(W={pool},seq={nseq},f={nf})",
                              (pool, nseq, nf, False, snaps | {(nseq, nf)}, max(max_f, nf))))
        else:
            stats["exhaustion_halts"] += 1
            cands.append(("E_GT1_POOL_EXHAUST_HALT", (pool, seq, f, True, snaps, max_f)))

        if allow_snapshot_restore:
            for s_seq, s_f in snaps:
                if (s_seq, s_f) == (seq, f):
                    continue
                stats["restores_tested"] += 1
                exp_ep = s_seq // stride_e
                owc_tot = sum(pool)
                if exp_ep < owc_tot:
                    cands.append((f"E_GT1_RESTORE_HALT(exp={exp_ep}<owc={owc_tot})",
                                  (pool, s_seq, s_f, True, snaps, max_f)))
                else:
                    cands.append((f"E_GT1_RESTORE_BYPASS(seq={s_seq},f={s_f}<max_f={max_f})",
                                  (pool, s_seq, s_f, False, snaps, max_f)))

        for act, nxt in cands:
            stats["transitions_checked"] += 1
            if nxt not in visited:
                visited.add(nxt); queue.append((nxt, trace + [act]))

    return {"reachable_states": len(visited), "violations": violations, "stats": stats}



# ==============================================================================
# SUITE F: Full-Request PresenceSignal Binding, Immutable NeedPP Latch, & Class 2 abuse_latch
# ==============================================================================
def verify_presence_signal_and_abuse_latch(
    pp_mode: str = "esc-pp",
    bind_h_init: bool = True,
    include_tier_in_hinit: bool = True,
    single_use: bool = True,
    check_expiry: bool = True,
    wipe_on_reboot: bool = True,
    immutable_pending: bool = True,
    allow_dirty_clear_while_pending: bool = False,
    premature_latch_clear: bool = False,
) -> Dict[str, object]:
    """
    Suite F.1: Exhaustive BFS over the stateful 3-tier PresenceSignal binding,
    immutable NeedPP latch (with latched presence requirement), and full
    persistent Class 2 abuse_latch workflow across all 3 tiers (SSH, ADMIN,
    VAULT) and 2 payloads (P1, P2).

    Verifies four core invariants across all reachable states:
      1. Whenever presence is required (strict-pp, abuse_latch, f+d >= 1,
         tier in {ADMIN, VAULT}, or an active NeedPP latch for the request),
         reaching Commit 1 requires a fresh, unconsumed, post-boot hardware
         presence event bound to the exact canonical (tier, payload) tuple:
           Commit1(tier, payload) => ValidFreshPresence(tier, payload).
      2. While a pending NeedPP latch holds R1 = (t1, p1), any competing Init
         for R2 != R1 returns Busy without overwriting R1; R1 clears only on
         T_pp expiry, cancellation, reboot, or valid Commit 1 completion.
      3. Dirty-counter clearing (nvm_dirty 1 -> 0) occurs ONLY upon completed
         authentication (never as a standalone transition while NeedPP is
         pending), and a pending NeedPP request can never downgrade to a
         no-presence Commit 1 path.
      4. Persistent abuse_latch (flags_u8 bit 0) is cleared ONLY after an
         authenticated ADMIN Class 2 session completes Commit 2, valid eval,
         inactive-bank staging, and the 2-tick OWC fence Commit 3 (never by
         SSH or VAULT, and never if aborted, failed, or power-cut pre-Commit 3).
    """
    assert pp_mode in ("strict-pp", "esc-pp")
    start = (0, False, "IDLE", None, None, False, None, False)
    visited = {start}
    queue = deque([(start, [])])
    violations: List[Tuple[str, tuple, List[str]]] = []
    stats = {
        "transitions_checked": 0,
        "valid_pp_commit1": 0,
        "clean_escpp_ssh_commit1": 0,
        "rejected_busy_session": 0,
        "rejected_busy_pending": 0,
        "rejected_no_pp": 0,
        "rejected_payload_mismatch": 0,
        "rejected_cross_tier_mismatch": 0,
        "rejected_expired_pp": 0,
        "rejected_replayed_pp": 0,
        "pending_expiries": 0,
        "pending_cancels": 0,
        "reboots_checked": 0,
        "abuse_latch_activations": 0,
        "abuse_latch_ssh_clear_rejects": 0,
        "abuse_latch_vault_clear_rejects": 0,
        "abuse_latch_admin_cl2_clears": 0,
        "cl2_fail_or_yank_preserves_latch": 0,
        "cl2_tick2_halts": 0,
    }

    tiers = ("SSH", "ADMIN", "VAULT")
    payloads = ("P1", "P2")

    def derive_hinit(req: Tuple[str, str]) -> object:
        return req if include_tier_in_hinit else req[1]

    while queue:
        st, trace = queue.popleft()
        (nvm_dirty, abuse_latch, s_phase, s_tier, pending_req, pending_replaced, ev_state, prem_clr) = st

        # Structural invariant: no pending NeedPP latch may coexist with an active session
        assert (s_phase == "IDLE") or (pending_req is None)

        if s_phase == "HALTED":
            continue

        cands: List[Tuple[str, tuple]] = []

        # --- A. Handle Init(tier, payload) ---
        if s_phase != "IDLE":
            stats["rejected_busy_session"] += 1
            cands.append(("INIT_WHILE_SESSION_BUSY", st))
        else:
            for tier in tiers:
                for payload in payloads:
                    req = (tier, payload)
                    req_h = derive_hinit(req)

                    if immutable_pending and pending_req is not None and req_h != derive_hinit(pending_req):
                        stats["rejected_busy_pending"] += 1
                        cands.append((
                            f"INIT({tier},{payload})->BUSY_PENDING({pending_req[0]},{pending_req[1]})",
                            st,
                        ))
                        continue

                    latched_req_needs_pp = (
                        (not allow_dirty_clear_while_pending)
                        and pending_req is not None
                        and req_h == derive_hinit(pending_req)
                    )
                    pp_needed = (
                        (pp_mode == "strict-pp")
                        or abuse_latch
                        or (nvm_dirty > 0)
                        or (tier in ("ADMIN", "VAULT"))
                        or latched_req_needs_pp
                    )

                    if not pp_needed:
                        if pending_req is not None and req == pending_req:
                            violations.append((
                                "INV_F7_PENDING_NEEDPP_BYPASS_NO_PP",
                                st,
                                trace + [f"INIT({tier},{payload})->COMMIT1_NO_PP_VIOLATION"],
                            ))
                            break
                        stats["clean_escpp_ssh_commit1"] += 1
                        cands.append((
                            f"INIT_ESCPP_CLEAN_SSH({payload})->COMMIT1",
                            (1, abuse_latch, "CL1_SESS", "SSH", None, False, ev_state, False),
                        ))
                        continue

                    true_valid = (
                        ev_state is not None
                        and (ev_state[0], ev_state[1]) == req
                        and ev_state[2]
                        and (not ev_state[3])
                        and (not ev_state[4])
                        and (not ev_state[5])
                    )
                    impl_ok = ev_state is not None
                    if impl_ok and bind_h_init:
                        impl_ok = impl_ok and (derive_hinit((ev_state[0], ev_state[1])) == req_h)
                    if impl_ok and check_expiry:
                        impl_ok = impl_ok and ev_state[2]
                    if impl_ok and single_use:
                        impl_ok = impl_ok and (not ev_state[3])
                    if impl_ok and wipe_on_reboot:
                        impl_ok = impl_ok and (not ev_state[4])

                    if impl_ok:
                        if not true_valid:
                            if ev_state[5]:
                                vname = "INV_F5_PENDING_PP_REPLACEMENT_COMMIT1"
                            elif ev_state[4]:
                                vname = "INV_F4_POST_REBOOT_STALE_PP_COMMIT1"
                            elif ev_state[3]:
                                vname = "INV_F3_REPLAYED_PP_COMMIT1"
                            elif not ev_state[2]:
                                vname = "INV_F2_EXPIRED_PP_COMMIT1"
                            elif ev_state[1] == payload and ev_state[0] != tier:
                                vname = "INV_F6_CROSS_TIER_PP_ESCALATION_COMMIT1"
                            else:
                                vname = "INV_F1_MISMATCHED_HINIT_COMMIT1"
                            violations.append((vname, st, trace + [f"INIT({tier},{payload})->COMMIT1_VIOLATION"]))
                            break
                        stats["valid_pp_commit1"] += 1
                        consumed_ev = (ev_state[0], ev_state[1], ev_state[2], True, ev_state[4], ev_state[5])
                        cands.append((
                            f"INIT({tier},{payload})->VALID_PP_COMMIT1_CL1",
                            (1, abuse_latch, "CL1_SESS", tier, None, False, consumed_ev, False),
                        ))
                        if tier == "ADMIN" and abuse_latch:
                            if premature_latch_clear:
                                cands.append((
                                    f"INIT(ADMIN,{payload})->PREMATURE_CLEAR_AT_COMMIT1",
                                    (1, False, "CL2_SESS", "ADMIN", None, False, consumed_ev, True),
                                ))
                            else:
                                cands.append((
                                    f"INIT(ADMIN,{payload})->VALID_PP_COMMIT1_CL2_CLEAR",
                                    (1, True, "CL2_SESS", "ADMIN", None, False, consumed_ev, False),
                                ))
                    else:
                        if ev_state is None:
                            stats["rejected_no_pp"] += 1
                            tag = "NO_PP"
                        elif ev_state[3]:
                            stats["rejected_replayed_pp"] += 1
                            tag = "REPLAYED_PP"
                        elif not ev_state[2]:
                            stats["rejected_expired_pp"] += 1
                            tag = "EXPIRED_PP"
                        elif ev_state[1] == payload and ev_state[0] != tier:
                            stats["rejected_cross_tier_mismatch"] += 1
                            tag = "CROSS_TIER_MISMATCH"
                        elif ev_state[1] != payload:
                            stats["rejected_payload_mismatch"] += 1
                            tag = "PAYLOAD_MISMATCH"
                        else:
                            tag = "STALE_PP"

                        if immutable_pending and ev_state is not None and (ev_state[0], ev_state[1]) != req and ev_state[2] and (not ev_state[3]):
                            stats["rejected_busy_pending"] += 1
                            cands.append((
                                f"INIT({tier},{payload})->REJECT_{tag}_BUSY({ev_state[0]},{ev_state[1]})",
                                st,
                            ))
                            continue

                        was_replaced = (pending_req is not None and req != pending_req)
                        act = (
                            f"INIT({tier},{payload})->REPLACE_PENDING({pending_req[0]},{pending_req[1]}->{tier},{payload})_NEEDPP"
                            if was_replaced
                            else f"INIT({tier},{payload})->REJECT_{tag}_NEEDPP"
                        )
                        cands.append((
                            act,
                            (nvm_dirty, abuse_latch, "IDLE", None, req, pending_replaced or was_replaced, ev_state, False),
                        ))
                if violations:
                    break
            if violations:
                break

            # --- B. IDLE-only transitions: physical press, latch expiry/cancel, bug injection ---
            if pending_req is not None:
                cands.append((
                    f"PHYSICAL_PRESS({pending_req[0]},{pending_req[1]})",
                    (nvm_dirty, abuse_latch, "IDLE", None, None, False,
                     (pending_req[0], pending_req[1], True, False, False, pending_replaced), False),
                ))
                stats["pending_expiries"] += 1
                exp_ev = (ev_state[0], ev_state[1], False, ev_state[3], ev_state[4], ev_state[5]) if ev_state is not None else None
                cands.append((
                    f"EXPIRE_PENDING_LATCH({pending_req[0]},{pending_req[1]})",
                    (nvm_dirty, abuse_latch, "IDLE", None, None, False, exp_ev, False),
                ))
                stats["pending_cancels"] += 1
                cands.append((
                    f"CANCEL_PENDING_LATCH({pending_req[0]},{pending_req[1]})",
                    (nvm_dirty, abuse_latch, "IDLE", None, None, False, None, False),
                ))

            if ev_state is not None and ev_state[2]:
                cands.append((
                    f"EXPIRE_PP({ev_state[0]},{ev_state[1]})",
                    (nvm_dirty, abuse_latch, "IDLE", None, None, False,
                     (ev_state[0], ev_state[1], False, ev_state[3], ev_state[4], ev_state[5]), False),
                ))

            if allow_dirty_clear_while_pending and nvm_dirty == 1:
                cands.append((
                    "CLEAN_LOGIN_CLEAR_DIRTY",
                    (0, abuse_latch, "IDLE", None, pending_req, pending_replaced, ev_state, False),
                ))

        # --- C. Active Session Transitions (CL1 and Full Class 2 2-Tick Workflow) ---
        if s_phase == "CL1_SESS":
            if abuse_latch:
                if s_tier == "SSH":
                    stats["abuse_latch_ssh_clear_rejects"] += 1
                elif s_tier == "VAULT":
                    stats["abuse_latch_vault_clear_rejects"] += 1
            cands.append((
                f"CL1_AUTH_OK_COMMIT3({s_tier})",
                (0, abuse_latch, "IDLE", None, None, False, ev_state, False),
            ))
            cands.append((
                f"CL1_ABORT_OR_FAIL_REBOOT({s_tier})",
                (1, abuse_latch, "IDLE", None, None, False, None, False),
            ))
            if pp_mode == "esc-pp" and s_tier == "SSH" and not abuse_latch:
                stats["abuse_latch_activations"] += 1
                cands.append((
                    "ESCPP_SSH_ABORT_ACTIVATE_ABUSE_LATCH",
                    (1, True, "IDLE", None, None, False, None, False),
                ))

        elif s_phase == "CL2_SESS":
            cands.append((
                "CL2_COMMIT2_PRE_EVAL",
                (nvm_dirty, abuse_latch, "CL2_PRE_EVAL", "ADMIN", None, False, ev_state, prem_clr),
            ))
            if prem_clr and not abuse_latch:
                violations.append((
                    "INV_F8_PREMATURE_LATCH_CLEAR_BEFORE_CL2_COMMIT3",
                    st,
                    trace + ["CL2_ABORT_PRE_EVAL_REBOOT->LATCH_CLEARED_WITHOUT_AUTH"],
                ))
                break
            stats["cl2_fail_or_yank_preserves_latch"] += 1
            cands.append((
                "CL2_ABORT_PRE_EVAL_REBOOT",
                (1, abuse_latch, "IDLE", None, None, False, None, False),
            ))

        elif s_phase == "CL2_PRE_EVAL":
            if prem_clr and not abuse_latch:
                violations.append((
                    "INV_F8_PREMATURE_LATCH_CLEAR_BEFORE_CL2_COMMIT3",
                    st,
                    trace + ["CL2_EVAL_FAIL_REBOOT->LATCH_CLEARED_ON_FAILED_AUTH"],
                ))
                break
            stats["cl2_fail_or_yank_preserves_latch"] += 1
            cands.append((
                "CL2_EVAL_FAIL_REBOOT",
                (1, abuse_latch, "IDLE", None, None, False, None, False),
            ))
            cands.append((
                "CL2_EVAL_VALID_STAGE_INACTIVE_BANK",
                (nvm_dirty, abuse_latch, "CL2_STAGED", "ADMIN", None, False, ev_state, prem_clr),
            ))

        elif s_phase == "CL2_STAGED":
            cands.append((
                "CL2_OWC_TICK1",
                (nvm_dirty, abuse_latch, "CL2_TICK1", "ADMIN", None, False, ev_state, prem_clr),
            ))

        elif s_phase == "CL2_TICK1":
            stats["cl2_tick2_halts"] += 1
            cands.append((
                "CL2_OWC_TICK2_PWRCUT_HALT",
                (nvm_dirty, abuse_latch, "HALTED", None, None, False, None, False),
            ))
            stats["abuse_latch_admin_cl2_clears"] += 1
            cands.append((
                "CL2_COMMIT3_2TICK_CLEAR_LATCH_OK",
                (0, False, "IDLE", None, None, False, ev_state, False),
            ))

        # --- D. Universal Reboot / Power Yank (wipes volatile pending_req & ev_state; preserves flags_u8) ---
        if s_phase != "IDLE" or pending_req is not None or ev_state is not None:
            stats["reboots_checked"] += 1
        if s_phase in ("CL2_SESS", "CL2_PRE_EVAL", "CL2_STAGED", "CL2_TICK1"):
            if prem_clr and not abuse_latch:
                violations.append((
                    "INV_F8_PREMATURE_LATCH_CLEAR_BEFORE_CL2_COMMIT3",
                    st,
                    trace + [f"POWER_YANK@{s_phase}->LATCH_CLEARED_PRE_COMMIT3"],
                ))
                break
            stats["cl2_fail_or_yank_preserves_latch"] += 1
        reb_ev = None if wipe_on_reboot else (
            (ev_state[0], ev_state[1], ev_state[2], ev_state[3], True, ev_state[5]) if ev_state is not None else None
        )
        cands.append((
            f"REBOOT_POWER_YANK@{s_phase}",
            (nvm_dirty, abuse_latch, "IDLE", None, None, False, reb_ev, False),
        ))

        for act, nxt in cands:
            stats["transitions_checked"] += 1
            if nxt not in visited:
                visited.add(nxt)
                queue.append((nxt, trace + [act]))

    if (bind_h_init and include_tier_in_hinit and single_use and check_expiry
            and wipe_on_reboot and immutable_pending and (not allow_dirty_clear_while_pending)
            and (not premature_latch_clear)):
        assert not violations
        assert stats["rejected_busy_session"] > 0
        assert stats["rejected_busy_pending"] > 0
        assert stats["rejected_cross_tier_mismatch"] > 0
        assert stats["rejected_payload_mismatch"] > 0
        assert stats["rejected_expired_pp"] > 0
        assert stats["rejected_replayed_pp"] > 0
        assert stats["pending_expiries"] > 0
        assert stats["pending_cancels"] > 0
        assert stats["reboots_checked"] > 0
        if pp_mode == "esc-pp":
            assert stats["abuse_latch_activations"] > 0
            assert stats["abuse_latch_ssh_clear_rejects"] > 0
            assert stats["abuse_latch_vault_clear_rejects"] > 0
            assert stats["abuse_latch_admin_cl2_clears"] > 0
            assert stats["cl2_fail_or_yank_preserves_latch"] > 0
            assert stats["cl2_tick2_halts"] > 0

    return {
        "pp_mode": pp_mode,
        "reachable_states": len(visited),
        "violations": violations,
        "stats": stats,
    }


CANONICAL_HINIT_FIELDS: Tuple[str, ...] = (
    "policy_ver", "op_tier", "key_slot", "pp_policy", "render_mode",
    "rp_id", "purpose", "payload_digest", "rp_nonce",
)


def _validate_and_encode_rp_id(rp_id: object) -> bytes:
    if not isinstance(rp_id, str) or not rp_id:
        raise ValueError("rp_id must be a non-empty string")
    if unicodedata.normalize("NFC", rp_id) != rp_id:
        raise ValueError("rp_id must be UTF-8 NFC normalized")
    if any(unicodedata.category(ch).startswith("C") for ch in rp_id):
        raise ValueError("rp_id must not contain control characters")
    raw = rp_id.encode("utf-8")
    if len(raw) > 255:
        raise ValueError("rp_id UTF-8 encoding exceeds 255 bytes")
    return len(raw).to_bytes(2, "big") + raw


def _validate_and_encode_purpose(purpose: object) -> bytes:
    if not isinstance(purpose, str) or not purpose:
        raise ValueError("purpose must be a non-empty string")
    if any(ord(ch) < 0x20 or ord(ch) > 0x7E for ch in purpose):
        raise ValueError("purpose must be printable US-ASCII")
    raw = purpose.encode("ascii")
    if len(raw) > 64:
        raise ValueError("purpose exceeds 64 bytes")
    return len(raw).to_bytes(2, "big") + raw


def encode_canonical_h_init(rec: Dict[str, object], omit_field: str | None = None) -> bytes:
    """
    Exact Eq. (1) canonical binary serializer for h_init:
      "1P*-INIT-v2" || u32_be(ver) || u8(op_tier) || u8(key_slot)
      || u8(pp_pol) || u8(r_mode) || lp(rp_id) || lp(purpose)
      || payload_digest_256 (32 B) || rp_nonce_128 (16 B)
    """
    ver = rec["policy_ver"]
    if not isinstance(ver, int) or isinstance(ver, bool) or not (0 <= ver <= 0xFFFFFFFF):
        raise ValueError("policy_ver must fit in u32")
    u8_fields = ("op_tier", "key_slot", "pp_policy", "render_mode")
    for uf in u8_fields:
        v = rec[uf]
        if not isinstance(v, int) or isinstance(v, bool) or not (0 <= v <= 0xFF):
            raise ValueError(f"{uf} must fit in u8")
    rp_lp = _validate_and_encode_rp_id(rec["rp_id"])
    purp_lp = _validate_and_encode_purpose(rec["purpose"])
    pdgst = rec["payload_digest"]
    if not isinstance(pdgst, (bytes, bytearray)) or len(pdgst) != 32:
        raise ValueError("payload_digest must be exactly 32 raw bytes")
    rnonce = rec["rp_nonce"]
    if not isinstance(rnonce, (bytes, bytearray)) or len(rnonce) != 16:
        raise ValueError("rp_nonce must be exactly 16 raw bytes")

    chunks = [b"1P*-INIT-v2"]
    field_bytes = {
        "policy_ver": ver.to_bytes(4, "big"),
        "op_tier": bytes([rec["op_tier"]]),
        "key_slot": bytes([rec["key_slot"]]),
        "pp_policy": bytes([rec["pp_policy"]]),
        "render_mode": bytes([rec["render_mode"]]),
        "rp_id": rp_lp,
        "purpose": purp_lp,
        "payload_digest": bytes(pdgst),
        "rp_nonce": bytes(rnonce),
    }
    for fld in CANONICAL_HINIT_FIELDS:
        if fld == omit_field:
            continue
        chunks.append(field_bytes[fld])
    return b"".join(chunks)


def verify_full_9field_canonical_hinit() -> Dict[str, object]:
    """
    Suite F.2: Exhaustive 9-field canonical binary SHA-256 h_init binding
    verification matching Eq. (1) verbatim.
      - Fail-closed validation checks: verifies malformed/non-canonical inputs
        are rejected (non-NFC rp_id, control char, overlength rp_id/purpose,
        non-ASCII purpose, non-32-byte digest, non-16-byte nonce, bad widths).
      - Positive control (9/9 fields): mutating any single field between R0
        and R_mut(f) is exhaustively rejected with 0 Commit 1 bypasses.
      - Negative controls (9/9 fields): omitting field f from the Eq. (1)
        serializer reproduces the exact 3-step substitution witness.
    """
    base: Dict[str, object] = {
        "policy_ver": 1, "op_tier": 2, "key_slot": 1, "pp_policy": 1, "render_mode": 1,
        "rp_id": "rpA.example", "purpose": "sign",
        "payload_digest": hashlib.sha256(b"1P*-test-payload-A").digest(),
        "rp_nonce": bytes.fromhex("00112233445566778899aabbccddeeff"),
    }
    alt: Dict[str, object] = {
        "policy_ver": 2, "op_tier": 3, "key_slot": 2, "pp_policy": 0, "render_mode": 2,
        "rp_id": "rpB.example", "purpose": "policy",
        "payload_digest": hashlib.sha256(b"1P*-test-payload-B").digest(),
        "rp_nonce": bytes.fromhex("ffeeddccbbaa99887766554433221100"),
    }

    # Verify exact Eq. (1) serialized wire length on base (11+4+4+(2+11)+(2+4)+32+16 = 86 B)
    assert len(encode_canonical_h_init(base)) == 86
    # Verify fail-closed validation rejects non-canonical / malformed encodings
    bad_cases = [
        {**base, "rp_id": "e\u0301.example"},           # NFD (non-NFC)
        {**base, "rp_id": "rpA\x00.example"},           # NUL control char
        {**base, "rp_id": "a" * 256},                   # > 255 bytes
        {**base, "purpose": "sign\u00e9"},              # non-ASCII purpose
        {**base, "purpose": "p" * 65},                  # > 64 bytes
        {**base, "payload_digest": b"\x01" * 31},       # != 32 bytes
        {**base, "rp_nonce": b"\x02" * 15},             # != 16 bytes
        {**base, "policy_ver": 1 << 32},                # > u32
        {**base, "op_tier": 256},                       # > u8
    ]
    for bad in bad_cases:
        try:
            encode_canonical_h_init(bad)
            raise AssertionError(f"Expected fail-closed ValueError for malformed input: {bad}")
        except ValueError:
            pass

    def compute_h_init(rec: Dict[str, object], omit_field: str | None = None) -> bytes:
        return hashlib.sha256(encode_canonical_h_init(rec, omit_field=omit_field)).digest()

    def run_pair_bfs(r0: Dict[str, object], r1: Dict[str, object], omit_field: str | None) -> Tuple[int, int, List[str]]:
        reqs = (("R0", r0), ("R1", r1))
        start = (None, None)
        visited = {start}
        queue = deque([(start, [])])
        trans = 0
        while queue:
            (pend, ev), trace = queue.popleft()
            cands = []
            for lbl, rec in reqs:
                h_cur = compute_h_init(rec, omit_field)
                if pend is not None:
                    pend_rec = r0 if pend == "R0" else r1
                    if h_cur != compute_h_init(pend_rec, omit_field):
                        cands.append((f"INIT({lbl})->BUSY_PENDING({pend})", (pend, ev)))
                        continue
                if ev is not None and ev[1] and (not ev[2]):
                    ev_rec = r0 if ev[0] == "R0" else r1
                    if h_cur == compute_h_init(ev_rec, omit_field):
                        if ev[0] != lbl:
                            return len(visited), trans, trace + [f"INIT({lbl})->COMMIT1_SUBST_VIOLATION"]
                        cands.append((f"INIT({lbl})->VALID_COMMIT1", (None, (ev[0], True, True))))
                        continue
                    cands.append((f"INIT({lbl})->REJECT_MISMATCH_BUSY({ev[0]})", (pend, ev)))
                    continue
                cands.append((f"INIT({lbl})->NEEDPP", (lbl, ev)))
            if pend is not None:
                cands.append((f"PHYSICAL_PRESS({pend})", (None, (pend, True, False))))
                cands.append((f"EXPIRE_OR_CANCEL({pend})", (None, None)))
            if ev is not None and ev[1]:
                cands.append((f"EXPIRE_PP({ev[0]})", (None, (ev[0], False, ev[2]))))
            cands.append(("REBOOT_WIPE", (None, None)))
            for act, nxt in cands:
                trans += 1
                if nxt not in visited:
                    visited.add(nxt)
                    queue.append((nxt, trace + [act]))
        return len(visited), trans, []

    pos_states = pos_trans = 0
    neg_witnesses: Dict[str, List[str]] = {}
    for fld in CANONICAL_HINIT_FIELDS:
        mut = dict(base)
        mut[fld] = alt[fld]
        st_cnt, tr_cnt, viol = run_pair_bfs(base, mut, omit_field=None)
        assert not viol, f"Unexpected violation on canonical 9-field positive check for {fld}: {viol}"
        pos_states += st_cnt
        pos_trans += tr_cnt
        _, _, neg_w = run_pair_bfs(base, mut, omit_field=fld)
        assert neg_w, f"Negative control omitting {fld} failed to catch substitution!"
        neg_witnesses[fld] = neg_w

    return {
        "fields_checked": len(CANONICAL_HINIT_FIELDS),
        "malformed_rejected": len(bad_cases),
        "pos_total_states": pos_states,
        "pos_total_trans": pos_trans,
        "neg_caught": len(neg_witnesses),
        "neg_witnesses": neg_witnesses,
    }


def run_cross_tier_regression_tests() -> None:
    f = 0
    for _ in range(5): f = min(F_MAX_GLOBAL, f + 1)
    assert f == 5 and min(F_MAX_GLOBAL, f + 1) == 5
    assert (calc_n(1, 5, 0), calc_n(2, 5, 0), calc_n(3, 5, 0)) == (16, 20, 30)


def main() -> None:
    parser = argparse.ArgumentParser(description="1P* Abstract FSM & Striped OWC Pool Model Checker (v1.0)")
    parser.add_argument("--option", choices=["1A", "1B", "both"], default="both")
    parser.add_argument("--pp-mode", choices=["strict-pp", "esc-pp", "both"], default="both")
    parser.add_argument("--d-max", type=int, default=6)
    args = parser.parse_args()
    run_cross_tier_regression_tests()

    configs = []
    for pm in (["strict-pp", "esc-pp"] if args.pp_mode == "both" else [args.pp_mode]):
        if args.option in ("1A", "both"):
            configs += [
                ("1A", pm, "E1_path_b", (1,), args.d_max, f"Single-Tier SSH (4,16) [Opt 1A, {pm}, E=1 Path B]"),
                ("1A", pm, "E1_path_b", (2,), args.d_max, f"Single-Tier ADMIN (6,20) [Opt 1A, {pm}, E=1 Path B]"),
                ("1A", pm, "E1_path_b", (3,), args.d_max, f"Single-Tier VAULT (6,30) [Opt 1A, {pm}, E=1 Path B]"),
                ("1A", pm, "E1_path_b", (1, 2, 3), args.d_max, f"Full 3-Tier SSH+ADMIN+VAULT [Opt 1A, {pm}, E=1 Path B]"),
            ]
        if args.option in ("1B", "both"):
            configs.append(("1B", pm, "E1_path_b", (1, 2, 3), args.d_max, f"Full 3-Tier SSH+ADMIN+VAULT [Opt 1B, {pm}, E=1 Path B]"))

    # Dedicated profile separation runs (Path A fail-stop & On-Die E>1)
    if args.option in ("1A", "both"):
        pm_ref = "strict-pp" if args.pp_mode in ("strict-pp", "both") else args.pp_mode
        configs += [
            ("1A", pm_ref, "E1_path_a", (1, 2, 3), args.d_max, f"Full 3-Tier SSH+ADMIN+VAULT [Opt 1A, {pm_ref}, E=1 Path A Fail-Stop]"),
            ("1A", pm_ref, "E_gt1",     (1, 2, 3), args.d_max, f"Full 3-Tier SSH+ADMIN+VAULT [Opt 1A, {pm_ref}, E>1 On-Die Profile]"),
        ]

    all_ok = True
    print("=" * 96)
    print("1P* Bounded Executable Model Checker — Abstract FSM & Striped OWC Pool (v1.0, F_MAX_GLOBAL=5)")
    print("=" * 96)
    print("[Directed Cross-Tier Monotonicity Test] PASS (F_MAX_GLOBAL=5, 0 downgrades)")

    print("\n--- SUITE A: Core 3-Tier State-Machine Exploration (Separated E=1 Path B / Path A / E>1) ---")
    for opt, pm, sm, tiers, dmax, label in configs:
        res = verify_fsm(option=opt, pp_mode=pm, stride_mode=sm, d_max=dmax, active_tiers=tiers)
        ok = len(res["violations"]) == 0; all_ok = all_ok and ok
        print(f"\n[{label}]")
        print(f"  Status                      : {'PASS (0 violations)' if ok else 'FAIL'}")
        print(f"  States / Transitions        : {res['reachable_states']:,} / {res['stats']['transitions_checked']:,}")
        print(f"  Power-yanks (in SIGN)       : {res['stats']['power_yanks_checked']:,} ({res['stats']['executing_power_yanks']:,})")
        print(f"  Path-B recov. / E>1 rec.    : {res['stats']['pathb_penalties_applied']:,} / {res['stats']['owc_reconciles_checked']:,}")
        print(f"  Tamper(seq>owc) / OWC halts : {res['stats']['tamper_seq_gt_owc_halts']:,} / {res['stats']['owc_halts_reached']:,}")
        print(f"  Torn writes / PP gates      : {res['stats']['torn_writes_checked']:,} / {res['stats']['pp_gates_enforced']:,}")
        print(f"  Late rejects / READY        : {res['stats']['late_responses_rejected']:,} / {res['ready_nvm_states']}")
        print(f"  Max arithmetic recovery     : {res['max_recovery_logins']} clean logins (f_max_global={res['f_max_global']}, d_max={res['d_max']})")
        if not ok:
            print("  First violation             :", res["violations"][0])

    print("\n--- SUITE B: 2-Caller Concurrent Init Interleaving ---")
    bp, bn = verify_concurrent_init_interleaving(True), verify_concurrent_init_interleaving(False)
    all_ok = all_ok and (not bp["violations"]) and bool(bn["violations"])
    print(f"  [Positive: atomic CAS]       : PASS (states={bp['reachable_states']}, trans={bp['transitions_checked']}, violations=0)")
    print(f"  [Negative: non-atomic check] : EXPECTED FAIL (witness: {' -> '.join(bn['violations'][0][2])})")

    print("\n--- SUITE C: Explicit Round-Index Progression (r = 1 .. n_sess) ---")
    for ns in (4, 6):
        cr = verify_round_progression(ns); all_ok = all_ok and (not cr["violations"])
        print(f"  [n_sess={ns}] : PASS (states={cr['reachable_states']}, trans={cr['transitions_checked']}, dup={cr['rejected_dup']}, ooo={cr['rejected_ooo']}, premature={cr['rejected_premature']}, late={cr['rejected_late']}, violations=0)")

    print("\n--- SUITE D: Scalar Numeric (seq, owc_epoch) Repeated Snapshot Restoration (seq <= 6) ---")
    dn, dp = verify_repeated_snapshot_rollback(4, False, 6), verify_repeated_snapshot_rollback(1, True, 6)
    all_ok = all_ok and dn["bypass_found"] and (not dp["bypass_found"])
    print(f"  [Negative: E=4 write-then-inc] : EXPECTED BYPASS FOUND (witness: {' -> '.join(dn['bypass_trace'])})")
    print(f"  [Positive: E=1 inc-before-act] : PASS (0 bypassed guesses) (states={dp['reachable_states']:,}, trans={dp['transitions_checked']:,}, restores={dp['restores_tested']:,}, halts={dp['halts_triggered']:,})")

    print("\n--- SUITE E: Vector K-Word Striped OWC Counter-Pool (K=3 words, C_OWC=2 writes/word) ---")
    eb = verify_striped_owc_pool("path_b", k_words=3, word_cap=2, policy_2tick_fence=True)
    ea = verify_striped_owc_pool("path_a", k_words=3, word_cap=2, policy_2tick_fence=False)
    en = verify_striped_owc_pool("path_b_no_fence", k_words=3, word_cap=2, policy_2tick_fence=False)
    e2p = verify_striped_owc_pool_stride_e(stride_e=2, k_words=3, word_cap=2, allow_snapshot_restore=False)
    e2n = verify_striped_owc_pool_stride_e(stride_e=2, k_words=3, word_cap=2, allow_snapshot_restore=True)
    all_ok = all_ok and (not eb["violations"]) and (not ea["violations"]) and bool(en["violations"]) and (not e2p["violations"]) and bool(e2n["violations"])
    print(f"  [Positive: E=1 Path B Canonical + 2-Tick Fence]    : PASS (0 violations) | "
          f"states={eb['reachable_states']:,}, trans={eb['stats']['transitions_checked']:,}, "
          f"rotations={eb['stats']['rotations_observed']:,}, pathB_recov={eb['stats']['pathb_recoveries']:,}, "
          f"restores={eb['stats']['restores_tested']:,}, cl2_t2_halts={eb['stats']['cl2_tick2_halts']:,}, "
          f"exhaust_halts={eb['stats']['exhaustion_halts']:,}")
    print(f"  [Positive: E=1 Path A Optional Fail-Stop Profile]  : PASS (0 violations) | "
          f"states={ea['reachable_states']:,}, trans={ea['stats']['transitions_checked']:,}, "
          f"rotations={ea['stats']['rotations_observed']:,}, restores={ea['stats']['restores_tested']:,}, "
          f"exhaust_halts={ea['stats']['exhaustion_halts']:,}")
    print(f"  [Negative: E=1 Path B WITHOUT 2-Tick Policy Fence] : EXPECTED FAIL ({en['violations'][0][0]}) | "
          f"witness: {' -> '.join(en['violations'][0][2])}")
    print(f"  [Positive: E=2 On-Die Striped Pool (No Snapshots)] : PASS (0 violations) | "
          f"states={e2p['reachable_states']:,}, trans={e2p['stats']['transitions_checked']:,}, "
          f"rotations={e2p['stats']['rotations_observed']:,}, lag_rec={e2p['stats']['lag_reconciles']:,}, "
          f"exhaust_halts={e2p['stats']['exhaustion_halts']:,}")
    print(f"  [Negative: E=2 Striped Pool + Snapshot Replay]     : EXPECTED FAIL ({e2n['violations'][0][0]}) | "
          f"witness: {' -> '.join(e2n['violations'][0][2])}")

    print("\n--- SUITE F.1: Stateful 3-Tier PresenceSignal, Immutable NeedPP Latch, & Class 2 abuse_latch ---")
    fs = verify_presence_signal_and_abuse_latch(pp_mode="strict-pp")
    fe = verify_presence_signal_and_abuse_latch(pp_mode="esc-pp")
    fn_sub = verify_presence_signal_and_abuse_latch(pp_mode="strict-pp", bind_h_init=False)
    fn_exp = verify_presence_signal_and_abuse_latch(pp_mode="strict-pp", check_expiry=False)
    fn_rep = verify_presence_signal_and_abuse_latch(pp_mode="strict-pp", single_use=False)
    fn_reb = verify_presence_signal_and_abuse_latch(pp_mode="strict-pp", wipe_on_reboot=False)
    fn_rpl = verify_presence_signal_and_abuse_latch(pp_mode="strict-pp", immutable_pending=False)
    fn_tier = verify_presence_signal_and_abuse_latch(pp_mode="strict-pp", include_tier_in_hinit=False)
    fn_byp = verify_presence_signal_and_abuse_latch(pp_mode="esc-pp", allow_dirty_clear_while_pending=True)
    fn_prem = verify_presence_signal_and_abuse_latch(pp_mode="esc-pp", premature_latch_clear=True)
    f2 = verify_full_9field_canonical_hinit()
    all_ok = (
        all_ok
        and (not fs["violations"])
        and (not fe["violations"])
        and bool(fn_sub["violations"])
        and bool(fn_exp["violations"])
        and bool(fn_rep["violations"])
        and bool(fn_reb["violations"])
        and bool(fn_rpl["violations"])
        and bool(fn_tier["violations"])
        and bool(fn_byp["violations"])
        and bool(fn_prem["violations"])
        and (f2["fields_checked"] == 9 and f2["neg_caught"] == 9)
    )
    print(f"  [Positive: strict-pp immutable NeedPP + binding]  : PASS (0 violations) | "
          f"states={fs['reachable_states']:,}, trans={fs['stats']['transitions_checked']:,}, "
          f"valid_c1={fs['stats']['valid_pp_commit1']:,}, busy(sess/pend)={fs['stats']['rejected_busy_session']}/{fs['stats']['rejected_busy_pending']}, "
          f"rej(no/xTier/pay/exp/rep)={fs['stats']['rejected_no_pp']}/{fs['stats']['rejected_cross_tier_mismatch']}/"
          f"{fs['stats']['rejected_payload_mismatch']}/{fs['stats']['rejected_expired_pp']}/{fs['stats']['rejected_replayed_pp']}, "
          f"reb={fs['stats']['reboots_checked']:,}")
    print(f"  [Positive: esc-pp + Class 2 persistent latch]     : PASS (0 violations) | "
          f"states={fe['reachable_states']:,}, trans={fe['stats']['transitions_checked']:,}, "
          f"valid_c1={fe['stats']['valid_pp_commit1']:,}, busy(sess/pend)={fe['stats']['rejected_busy_session']}/{fe['stats']['rejected_busy_pending']}, "
          f"latch(act/sshRej/vltRej/admCl2Clr/cl2Pres/t2Halt)={fe['stats']['abuse_latch_activations']}/"
          f"{fe['stats']['abuse_latch_ssh_clear_rejects']}/{fe['stats']['abuse_latch_vault_clear_rejects']}/"
          f"{fe['stats']['abuse_latch_admin_cl2_clears']}/{fe['stats']['cl2_fail_or_yank_preserves_latch']}/{fe['stats']['cl2_tick2_halts']}")
    print(f"  [Negative 1: unbound host Boolean (subst.)]       : EXPECTED FAIL ({fn_sub['violations'][0][0]}) | "
          f"witness: {' -> '.join(fn_sub['violations'][0][2])}")
    print(f"  [Negative 2: unchecked T_pp expiry (stale)]       : EXPECTED FAIL ({fn_exp['violations'][0][0]}) | "
          f"witness: {' -> '.join(fn_exp['violations'][0][2])}")
    print(f"  [Negative 3: non-consumed PP event (replay)]      : EXPECTED FAIL ({fn_rep['violations'][0][0]}) | "
          f"witness: {' -> '.join(fn_rep['violations'][0][2])}")
    print(f"  [Negative 4: un-wiped reboot PP press]            : EXPECTED FAIL ({fn_reb['violations'][0][0]}) | "
          f"witness: {' -> '.join(fn_reb['violations'][0][2])}")
    print(f"  [Negative 5: mutable NeedPP replace (R1->R2)]     : EXPECTED FAIL ({fn_rpl['violations'][0][0]}) | "
          f"witness: {' -> '.join(fn_rpl['violations'][0][2])}")
    print(f"  [Negative 6: tier-omitted h_init (SSH->ADMIN)]    : EXPECTED FAIL ({fn_tier['violations'][0][0]}) | "
          f"witness: {' -> '.join(fn_tier['violations'][0][2])}")
    print(f"  [Negative 7: esc-pp dirty-clear NeedPP bypass]    : EXPECTED FAIL ({fn_byp['violations'][0][0]}) | "
          f"witness: {' -> '.join(fn_byp['violations'][0][2])}")
    print(f"  [Negative 8: premature latch clear pre-Commit 3]  : EXPECTED FAIL ({fn_prem['violations'][0][0]}) | "
          f"witness: {' -> '.join(fn_prem['violations'][0][2])}")

    print("\n--- SUITE F.2: Exact Eq. (1) Binary 9-Field Canonical SHA-256 h_init Binding ---")
    print(f"  [Positive: Eq.(1) binary 9-field + validation]    : PASS (9/9 fields, {f2['malformed_rejected']}/9 malformed rejected, 0 viol.) | "
          f"total states={f2['pos_total_states']:,}, trans={f2['pos_total_trans']:,}")
    print(f"  [Negative: single-field omission (9/9 fields)]    : EXPECTED FAIL (9/9 fields caught: "
          f"{', '.join(CANONICAL_HINIT_FIELDS)})")

    print("\n" + "=" * 96)
    print("OVERALL VERDICT:", "ALL SUITES PASSED (12 CORE MODELS + SUITES B/C/D/E/F POSITIVE & NEGATIVE CONTROLS)" if all_ok else "FAILED")
    print("=" * 96)
    if not all_ok:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
