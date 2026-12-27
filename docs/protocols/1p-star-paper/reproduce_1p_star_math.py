#!/usr/bin/env python3
"""
reproduce_1p_star_math.py (v1.0)
================================
Standalone, reproducible numerical calculator & assertion harness
(Python >= 3.10, standard library only) reproducing and asserting the
numerical tables and quantitative bounds explicitly covered below in the
canonical 1P* Protocol Specification & Security Analysis (v1.0).

Note on Scope:
  This script reproduces all numerical evaluations and checks the covered
  printed manuscript table values and inline bounds against exact/closed-form
  expressions via assertions. It is a reproducibility calculator and regression
  harness, not a formal theorem prover; qualitative tables, cryptographic
  hardness assumptions, and hardware claims lie outside script scope.

Synchronized Manuscript Cross-References (Table Numbers):
  [1] Prop. 3.1 & Table 6   : Near-balanced palette-size analysis (M in {4,5,6,8,12,16})
  [2] Prop. 3.2             : Balanced r-to-1 legend-space scaling
  [3] Rem. 5.1              : Binary Toeplitz 2-universal extractor verification,
                              Strong Leftover Hash Lemma block-source bound, &
                              DRBG_board Generate() call/reseed budget
  [4] Thm. 5.3              : Exact closed-form dual-channel mutual information
                              (q=1..8, 16, 20, 30) & wrap-around distractor decay
  [5] Prop. 5.5             : Multi-session exact 19-term inclusion-exclusion vs.
                              independent-distractor approximation & Hamming-b bounds
  [6] Prop. 2.1             : Active chosen-display query complexity
  [7] Thm. 5.6              : Blind guessing bounds & exact geometric median
  [8] Thm. 5.7              : Frozen-state pre-committed vs. board-adaptive dictionary
                              work factors, exact monochrome-hue (24x at n=30),
                              n=2 M=2 adaptive counterexample, exact alnum-62 greedy-max
                              collision advantage (3.97x at n=30; k=5 term 1.56x),
                              L=1 n=2 wrap-around Var(D)=722/47 total-acceptance break,
                              and adaptive exact-match threshold H_req^adapt(n_max)
  [9] Thm. 5.8, Tabs. 11&13 : Dynamic escalating attack cost, recovery & VAULT typo trace
  [10] Sec. 6.2             : Metadata leakage upper bounds
  [11] Sec. 7.2 & Table 15  : Baochip-1x OWC-derived ceiling (C_OWC=10,000/word),
                              ReRAM data-slot C_data sensitivity analysis, & Class 2 wear

Usage:
  python3 reproduce_1p_star_math.py
"""

from __future__ import annotations

import math
from decimal import Decimal, getcontext
from fractions import Fraction
from itertools import product
from typing import Dict, List, Tuple

S5_COUNTS: Dict[int, int] = {5: 1, 3: 10, 2: 20, 1: 45, 0: 44}
S5_KEYS: Tuple[int, ...] = (5, 3, 2, 1, 0)
SEC_PER_YEAR = 365.25 * 86400.0


def calc_n(n_base: int, n_max: int, f: int, d: int, w_d: int = 1) -> int:
    return min(n_max, n_base + ((2 ** f - 1) if f > 0 else 0) + w_d * d)


def elem_sym_polys(vals: List[float]) -> List[float]:
    m = len(vals)
    e = [0.0] * (m + 1)
    e[0] = 1.0
    for v in vals:
        for j in range(m, 0, -1):
            e[j] += e[j - 1] * v
    return e


def p_k(k: int, a: int, b: int) -> float:
    return ((k / 5.0) ** a) * (((95 - k) / 470.0) ** b)


def p_pair(a: int, b: int) -> float:
    return sum(c * p_k(k, a, b) for k, c in S5_COUNTS.items()) / 120.0


def p_rand(n: int) -> float:
    return p_pair(n, 0)


def exact_thm53_mi_bits(q: int) -> float:
    """
    Exact closed-form dual-channel mutual information I(P_pref; C_{1..q}, y_{1..q})
    under uniform passphrase prior P_pref ~ U(Sigma^q) (L >= q) and pi_user ~ U(S_5):
      I = q*log2(5) - log2(120) + sum_{u=1}^{min(5,q)} [C(5,u)*Surj(q,u)/5^q] * log2((5-u)!).
    """
    extra = 0.0
    for u in range(1, min(5, q) + 1):
        surj = sum(((-1) ** (u - j)) * math.comb(u, j) * (j ** q) for j in range(u + 1))
        prob_u = math.comb(5, u) * surj / (5 ** q)
        extra += prob_u * math.log2(math.factorial(5 - u))
    return q * math.log2(5) - math.log2(120) + extra


def exact_alnum62_adaptive_collision(n: int = 30) -> Tuple[float, float, float]:
    """
    Exact analytical board-adaptive collision advantage over 5^{-n} for
    P_active ~ U(Sigma_62^n) (62 alphanumeric chars in 95-ASCII, 5x19 balanced board)
    under the greedy-max hue strategy y_r = pi*(c*(r)) (uniform tie-breaking).
    Computes E[max_c m_c] exactly via DP over 5 bins of capacity 19 summing to 62,
    returning (E[m_max], exact_all_120_ratio, k5_single_perm_lb_ratio).
    """
    dp: Dict[Tuple[int, int], int] = {(0, 0): 1}
    for _ in range(5):
        ndp: Dict[Tuple[int, int], int] = {}
        for (s, mx), ways in dp.items():
            for m in range(min(19, 62 - s) + 1):
                key = (s + m, max(mx, m))
                ndp[key] = ndp.get(key, 0) + ways * math.comb(19, m)
        dp = ndp
    total_ways = math.comb(95, 62)
    assert sum(ways for (s, _), ways in dp.items() if s == 62) == total_ways
    exp_max = Fraction(sum(mx * ways for (s, mx), ways in dp.items() if s == 62), total_ways)
    exp_other = (62 - exp_max) / 4
    p_exact = sum(
        c * (((k / 5.0) * float(exp_max) / 62.0 + ((5 - k) / 5.0) * float(exp_other) / 62.0) ** n)
        for k, c in S5_COUNTS.items()
    ) / 120.0
    ratio_exact = p_exact / (5.0 ** (-n))
    ratio_k5_lb = (1.0 / 120.0) * ((5.0 * float(exp_max) / 62.0) ** n)
    return float(exp_max), ratio_exact, ratio_k5_lb


def verify_wraparound_total_acceptance_break() -> Dict[str, Fraction]:
    """
    Exact rational proof that modular wrap-around (n > L) breaks Theorem 5.7(4)'s
    uniform 5^{-n} total-acceptance equality even for P ~ U(Sigma^L):
      For L=1, n=2, let D = |{s in Sigma : C_1(s) == C_2(s)}|.
      E[D] = 19, E[D^2] = 19 + 1710*(18/470) + 7220*(19/470) = 17689/47,
      Var(D) = 722/47 > 0.
      Choosing y*=(U,U) if D>19 else (U,D) achieves
      E[max(4D, 95-D)/1900] = 1/25 + E[|D-19|]/760 >= 1/25 + Var(D)/(760*76) = 757/18800 > 1/25.
    """
    e_d = Fraction(19, 1)
    e_d2 = Fraction(19, 1) + Fraction(5 * 19 * 18 * 18, 470) + Fraction(95 * 76 * 19, 470)
    var_d = e_d2 - e_d * e_d
    assert var_d == Fraction(722, 47)
    abs_lb = var_d / 76  # since |D - 19| <= 76
    acc_lb = Fraction(1, 25) + abs_lb / 760
    assert acc_lb == Fraction(757, 18800) and acc_lb > Fraction(1, 25)
    return {"e_d": e_d, "var_d": var_d, "acc_lb": acc_lb}


def exact_fresh_stopping_fixed_n(n: int) -> float:
    q_vals: List[float] = []
    for k, c in S5_COUNTS.items():
        q_vals.extend([1.0 - (k / 5.0) ** n] * c)
    e = elem_sym_polys(q_vals)
    return sum(e[j] / math.comb(120, j) for j in range(120))


def exact_same_board_stopping_fixed_n(n: int) -> float:
    total = 0.0
    for s in range(1, 6):
        surj = sum(((-1) ** (s - j)) * math.comb(s, j) * (j ** n) for j in range(s + 1))
        total += (math.comb(5, s) * surj / (5 ** n)) * (121.0 / (math.factorial(5 - s) + 1.0))
    return total


def exact_pos_unique_prob(c_i: int) -> float:
    """
    Exact probability that ZERO of the 94 distractors co-occur with the true
    character across c_i independent balanced 5x19 boards (19-term inclusion-exclusion):
      P_exact(c_i) = sum_{k=0}^{18} (-1)^k * C(94, k) * (C(18, k) / C(94, k))^{c_i}.
    """
    getcontext().prec = 60
    total = Decimal(0)
    for k in range(19):
        c94k = Decimal(math.comb(94, k))
        c18k = Decimal(math.comb(18, k))
        term = c94k * ((c18k / c94k) ** c_i)
        total += term if (k % 2 == 0) else -term
    return float(total)


def exact_geom_median_attempts(n: int) -> int:
    """
    Exact median number of attempts for Geom(p = 5^{-n}):
      m_med(n) = ceil(ln(1/2) / ln(1 - 5^{-n})).
    Computed with high-precision Decimal arithmetic to avoid float underflow for n=16,20,30.
    """
    getcontext().prec = 80
    p = Decimal(1) / (Decimal(5) ** n)
    ln_half = (Decimal(1) / Decimal(2)).ln()
    ln_1_minus_p = (Decimal(1) - p).ln()
    ratio = ln_half / ln_1_minus_p
    m = int(ratio)
    if Decimal(m) < ratio:
        m += 1
    return m


def exact_dynamic_known_p(n_base: int, n_max: int, f_max_global: int, tau: float) -> Dict[str, object]:
    seq_n = [calc_n(n_base, n_max, min(f_max_global, t - 1), 0) for t in range(1, 121)]
    k_sat = next(i for i, nv in enumerate(seq_n, 1) if nv == n_max)
    m_pre = k_sat - 1
    surv = [0.0] * 121
    surv[0] = 1.0
    total_fall = math.perm(120, m_pre)
    for tup in product(S5_KEYS, repeat=m_pre):
        rem, ways, valid = dict(S5_COUNTS), 1, True
        for k in tup:
            if rem[k] <= 0:
                valid = False
                break
            ways *= rem[k]
            rem[k] -= 1
        if not valid:
            continue
        w_prob, cur = ways / total_fall, 1.0
        for t in range(1, m_pre + 1):
            cur *= 1.0 - (tup[t - 1] / 5.0) ** seq_n[t - 1]
            surv[t] += w_prob * cur
        if cur > 0.0:
            rem_q: List[float] = []
            for k in S5_KEYS:
                rem_q.extend([1.0 - (k / 5.0) ** n_max] * rem[k])
            e, n_rem = elem_sym_polys(rem_q), len(rem_q)
            for j in range(1, n_rem + 1):
                surv[m_pre + j] += w_prob * cur * (e[j] / math.comb(n_rem, j))
    return {
        "k_sat": k_sat,
        "seq_prefix": seq_n[:7],
        "presat_win_blind": 1.0 - math.prod(1.0 - (5.0 ** (-seq_n[i])) for i in range(m_pre)),
        "presat_win_known_p": 1.0 - surv[m_pre],
        "exp_attempts": sum(surv[t] for t in range(120)),
        "exp_boot_s": sum(surv[t - 1] * (tau * seq_n[t - 1]) for t in range(2, 121)),
        "max_boot_s": sum(tau * seq_n[t - 1] for t in range(2, 121)),
    }


def verify_toeplitz_2universal_and_lhl() -> Dict[str, object]:
    """
    1. Exhaustively verifies exact 2-universality of binary Toeplitz hashing
       T_S(x) over F_2 for concrete small dimension (n_in=4, m=3, |S|=6):
       for every nonzero diff d in {1..15}, Pr_S[T_S(d) == 0] == 2^{-m} = 1/8.
    2. Verifies Remark 5.1 production Toeplitz parameters & DRBG_board call budget:
       n_in=1024 raw bits, m=256 output bits -> |S| = 1279 bits (160 B);
       at assumed k_raw = 512 bits (0.5 b/bit), Strong LHL gives delta_seed = 2^{-129}.
       1 Generate() call = 400 B (100 u32 words) per board -> <= 3,000,000 calls per
       10^5 saturated 30-round sessions (>= 2 periodic reseeds at 2^20 calls).
    """
    n_small, m_small = 4, 3
    seed_len_small = n_small + m_small - 1
    total_seeds = 1 << seed_len_small
    for diff in range(1, 1 << n_small):
        zero_hits = 0
        for s in range(total_seeds):
            out = 0
            for row in range(m_small):
                bit = 0
                for col in range(n_small):
                    if (diff >> col) & 1:
                        diag_idx = (row - col) + (n_small - 1)
                        bit ^= (s >> diag_idx) & 1
                out |= (bit << row)
            if out == 0:
                zero_hits += 1
        assert Fraction(zero_hits, total_seeds) == Fraction(1, 1 << m_small)

    n_in, m_out, k_raw = 1024, 256, 512
    seed_bits = n_in + m_out - 1
    seed_bytes = (seed_bits + 7) // 8
    log2_delta = (m_out - k_raw) // 2 - 1
    assert (seed_bits, seed_bytes, log2_delta) == (1279, 160, -129)
    assert k_raw >= m_out + 2 * (-log2_delta) - 2

    # DRBG_board call budget: 1 Generate() call = 400 B (100 u32 words = 94 draws + 6 spares)
    # Exact Lemire rejection prob for draw k in 2..95 is (2^32 mod k) / 2^32 <= (k-1)/2^32 <= 94/2^32.
    # If >6 rejections occur (exhausting the 6 spares), an unbiased refill Generate() call is issued.
    getcontext().prec = 100
    p_exact = [Decimal((2 ** 32) % k) / Decimal(2 ** 32) for k in range(95, 1, -1)]
    prod_no_rej = Decimal(1)
    for p in p_exact:
        prod_no_rej *= (Decimal(1) - p)
    rej_exact_prob = float(Decimal(1) - prod_no_rej)   # exact Pr[>=1 rej] = 1 - prod(1 - p_k)
    rej_union_sum = float(sum(p_exact))                # exact union-bound sum sum(p_k)
    rej_ub = sum(k - 1 for k in range(2, 96)) / (2 ** 32)
    dp = [Decimal(0)] * 7
    dp[0] = Decimal(1)
    for p in p_exact:
        q = Decimal(1) - p
        ndp = [Decimal(0)] * 7
        for r in range(7):
            if dp[r] == 0:
                continue
            p_pow = Decimal(1)
            for m in range(7 - r):
                ndp[r + m] += dp[r] * q * p_pow
                p_pow *= p
        dp = ndp
    refill_exact_prob = Decimal(1) - sum(dp)
    refill_binom_ub = Decimal(math.comb(100, 7)) * ((Decimal(94) / Decimal(2 ** 32)) ** 7)
    calls_100k_sat = 100_000 * 30
    periodic_reseeds_100k = calls_100k_sat // (1 << 20)
    assert rej_exact_prob < rej_union_sum < 5.0e-7 and rej_ub < 1.1e-6
    assert refill_exact_prob < Decimal("2e-48")
    assert refill_binom_ub < Decimal("4e-44")
    assert calls_100k_sat == 3_000_000 and periodic_reseeds_100k == 2
    return {
        "n_in": n_in, "m_out": m_out, "seed_bits": seed_bits, "seed_bytes": seed_bytes,
        "k_raw": k_raw, "log2_delta": log2_delta,
        "rej_exact_prob": rej_exact_prob, "rej_union_sum": rej_union_sum, "rej_ub": rej_ub,
        "refill_exact_prob": refill_exact_prob, "refill_binom_ub": refill_binom_ub,
        "calls_100k_sat": calls_100k_sat, "periodic_reseeds_100k": periodic_reseeds_100k,
    }


def verify_adaptive_counterexamples() -> Dict[str, object]:
    """
    Exact rational verification of both board-adaptive counterexamples to the
    pre-committed bound 2^{-H_inf} * p_rand(n):
      (A) Monochrome-hue (all-Blue) attack on uniform prior P_active ~ U(Sigma^n):
          Pr[Accept | P*=P_active] = 1/5 = 20% (vs. p_rand(30) = 0.8333%, 24.0x).
      (B) Minimal n=2, M=2 disjoint-dictionary counterexample (H_inf = 1 bit):
          Pre-committed exact-match = 1/25 = 0.040000 vs. adaptive = 22973/441800 = 0.051999 (1.300x);
          Pre-committed total = 26509/441800 = 0.060002 vs. adaptive = 3181/44180 = 0.072001 (1.200x).
    """
    ratio_mono_30 = (1.0 / 5.0) / p_rand(30)
    assert round(ratio_mono_30, 1) == 24.0

    p_both = Fraction(1, 5) * Fraction(18 * 18 + 4 * 19 * 19, 94 * 94)
    p_one = 2 * (Fraction(1, 5) - p_both)
    p_neither = 1 - p_both - p_one
    assert p_both + p_one + p_neither == 1

    p_rand_2 = sum(c * (Fraction(k, 5) ** 2) for k, c in S5_COUNTS.items()) / 120
    p_pair_02 = sum(c * (Fraction(95 - k, 470) ** 2) for k, c in S5_COUNTS.items()) / 120

    pre_exact = Fraction(1, 2) * p_rand_2
    pre_total = Fraction(1, 2) * p_rand_2 + Fraction(1, 2) * p_pair_02
    adapt_exact = (p_both + p_one) * Fraction(1, 2) * Fraction(1, 5) + p_neither * Fraction(1, 2) * Fraction(1, 20)
    adapt_total = p_both * Fraction(1, 5) + p_one * Fraction(1, 10) + p_neither * Fraction(1, 20)
    adapt_exact_ub = Fraction(1, 5) * Fraction(1, 2)

    assert pre_exact == Fraction(1, 25)
    assert adapt_exact == Fraction(22973, 441800)
    assert pre_total == Fraction(26509, 441800)
    assert adapt_total == Fraction(3181, 44180)
    assert pre_exact < adapt_exact <= adapt_exact_ub
    assert pre_total < adapt_total
    return {
        "ratio_mono_30": ratio_mono_30,
        "pre_exact": pre_exact,
        "adapt_exact": adapt_exact,
        "pre_total": pre_total,
        "adapt_total": adapt_total,
        "adapt_exact_ub": adapt_exact_ub,
    }


def main() -> None:
    print("=" * 96)
    print("1P* Numerical Reproducibility & Assertion Harness (reproduce_1p_star_math.py v1.0)")
    print("=" * 96)

    # [1] Prop. 3.1 & Table 6: Palette-Size Analysis (incl. explicit M=4 boundary check)
    print("\n[1] Palette-Size Analysis (Prop. 3.1 & Table 6; 95 = r*(q+1) + (M-r)*q)")
    q4, r4 = divmod(95, 4)
    ps_rand_4, ps_fixed_skip_4 = 0.0, 0.0
    p_max_fixed_4 = (q4 + 1) / 95.0
    print(
        f"  M= 4 (95={r4}*{q4+1}+{4-r4}*{q4}): P(4,4)={math.perm(4,4):6,d} ({math.log2(math.perm(4,4)):5.2f} b) | "
        f"RandSkip= 0.00% | FixedMaxSkip= 0.00% (no SKIP class) | FixedMaxMapped={p_max_fixed_4*100:5.2f}% ({q4+1}/95 > 25.00%)"
    )
    assert (q4, r4) == (23, 3) and ps_rand_4 == 0.0 and ps_fixed_skip_4 == 0.0 and p_max_fixed_4 > 0.25
    pal_expected = {
        5:  (120,   6.91, 20.00, 20.00,  0.160,  0.0064),
        6:  (360,   8.49, 33.33, 33.68,  1.235,  0.1372),
        8:  (1680, 10.71, 50.00, 50.53,  6.250,  1.5625),
        12: (11880,13.54, 66.67, 67.37, 19.753,  8.7791),
        16: (43680,15.41, 75.00, 75.79, 31.641, 17.7979),
    }
    for M, (e_perm, e_bits, e_rand_skip, e_fix_skip, e_as4, e_as6) in pal_expected.items():
        q, r = divmod(95, M)
        ps_rand = (M - 4) / M
        max_skip_chars = min(r, M - 4) * (q + 1) + max(0, (M - 4) - r) * q
        ps_fixed_wc = max_skip_chars / 95.0
        p_m4 = math.perm(M, 4)
        print(
            f"  M={M:2d} (95={r}*{q+1}+{M-r}*{q}): P(M,4)={p_m4:6,d} ({math.log2(p_m4):5.2f} b) | "
            f"RandSkip={ps_rand*100:5.2f}% | FixedMaxSkip={ps_fixed_wc*100:5.2f}% ({max_skip_chars}/95) | "
            f"AllSkip(4/6)={(ps_rand**4)*100:6.3f}% / {(ps_rand**6)*100:7.4f}%"
        )
        assert p_m4 == e_perm
        assert round(math.log2(p_m4), 2) == e_bits
        assert round(ps_rand * 100, 2) == e_rand_skip
        assert round(ps_fixed_wc * 100, 2) == e_fix_skip
        if M >= 6 and (95 % M != 0):
            assert ps_fixed_wc > ps_rand
        assert round((ps_rand ** 4) * 100, 3) == e_as4
        assert round((ps_rand ** 6) * 100, 4) == e_as6

    # [2] Prop. 3.2: Balanced r-to-1 Legend-Space Scaling
    print("\n[2] Balanced r-to-1 Legend-Space Scaling (Prop. 3.2)")
    r_expected = {1: (120, 6.91), 2: (113400, 16.79), 3: (168168000, 27.33)}
    for r, (ecnt, ebits) in r_expected.items():
        M = 5 * r
        q, rem = divmod(95, M)
        cnt = math.factorial(M) // (math.factorial(r) ** 5)
        print(f"  r={r} (M={M:2d}, 95={rem}*{q+1}+{M-rem}*{q}): |Pi_r| = {cnt:13,d} ({math.log2(cnt):5.2f} bits)")
        assert cnt == ecnt and round(math.log2(cnt), 2) == ebits

    # [3] Rem. 5.1: Binary Toeplitz 2-Universal Extractor, Strong LHL, & DRBG Budget
    print("\n[3] Binary Toeplitz 2-Universal Extractor, Strong LHL & DRBG Budget (Rem. 5.1)")
    tp = verify_toeplitz_2universal_and_lhl()
    print(
        f"  Exact 2-universality verified on (n=4, m=3) | Production: n_in={tp['n_in']} b -> m={tp['m_out']} b, "
        f"|S|={tp['seed_bits']} b ({tp['seed_bytes']} B), k_raw={tp['k_raw']} b -> delta_seed = 2^{tp['log2_delta']}"
    )
    print(
        f"  DRBG_board budget: 400 B/call (100 u32 words = 94 draws + 6 spares; "
        f"Pr[>=1 rej]={tp['rej_exact_prob']:.6e} exact [union sum {tp['rej_union_sum']:.6e}, generic UB {tp['rej_ub']:.2e}]; "
        f"Pr[refill >=7 rej]={tp['refill_exact_prob']:.2e} exact <= {tp['refill_binom_ub']:.2e} Binom UB)"
    )
    print(
        f"  DRBG_board calls : 10^5 sat. 30-rd sessions = {tp['calls_100k_sat']:,d} calls "
        f"(>={tp['periodic_reseeds_100k']} periodic reseeds @ 2^20; unbiased refill on >6 rejections)"
    )

    # [4] Thm. 5.3: Exact Closed-Form Dual-Channel Mutual Information (Uniform Prior)
    print("\n[4] Exact Dual-Channel Mutual Information & Asymptotic Bounds (Thm. 5.3, unif. prior)")
    thm53_expected = {
        1:  (0.000,  0.00,  0.00),
        2:  (0.722,  0.00,  2.32),
        3:  (1.963,  0.06,  4.64),
        4:  (3.573,  2.38,  6.97),
        5:  (5.438,  4.70,  9.29),
        6:  (7.474,  7.02, 11.61),
        8:  (11.834, 11.67, 16.25),
        16: (30.247, 30.24, 34.83),
        20: (39.532, 39.53, 44.12),
        30: (62.751, 62.75, 67.34),
    }
    for q, (e_mi, e_lb, e_ub) in thm53_expected.items():
        mi = exact_thm53_mi_bits(q)
        lb = max(0.0, q * math.log2(5) - math.log2(120))
        ub = (q - 1) * math.log2(5)
        print(f"  q={q:2d}: Exact I = {mi:6.3f} b | asymp_lb={lb:5.2f} b | (q-1)log2(5)={ub:5.2f} b")
        assert round(mi, 3) == e_mi and round(lb, 2) == e_lb and round(ub, 2) == e_ub
        assert lb - 1e-12 <= mi <= ub + 1e-12
    ef_expected = [(18.00, 2), (3.45, 2), (0.66, 2), (0.13, 2), (0.024, 3), (0.0046, 4)]
    for m, (exp_val, dec) in enumerate(ef_expected, 1):
        ef = 94.0 * ((18.0 / 94.0) ** m)
        print(f"  m={m} wrap queries same pos: E[F_m] = {ef:.4f}")
        assert round(ef, dec) == exp_val

    # [5] Prop. 5.5: Multi-Session Exact Inclusion-Exclusion vs. Indep. Approx. & Hamming-b
    print("\n[5] Multi-Session Exact 19-Term Inclusion-Exclusion vs. Indep. Approx. (Prop. 5.5)")
    for m in [3, 4, 5, 6]:
        p_ex_6 = exact_pos_unique_prob(m) ** 6
        p_in_6 = ((1.0 - (18.0 / 94.0) ** m) ** 94) ** 6
        diff_pp = (p_ex_6 - p_in_6) * 100.0
        print(f"  n_obs=6, m={m} (known pi): exact={p_ex_6*100:6.2f}% | indep_approx={p_in_6*100:6.2f}% | diff={diff_pp:+.3f} pp")
    assert round((exact_pos_unique_prob(3) ** 6) * 100, 2) == 1.56
    assert round((exact_pos_unique_prob(4) ** 6) * 100, 2) == 46.44
    assert round((exact_pos_unique_prob(5) ** 6) * 100, 2) == 86.45
    assert round((exact_pos_unique_prob(6) ** 6) * 100, 2) == 97.26
    assert round((((1.0 - (18.0 / 94.0) ** 3) ** 94) ** 6) * 100, 2) == 1.88
    assert round((((1.0 - (18.0 / 94.0) ** 4) ** 94) ** 6) * 100, 2) == 46.82
    p_mix_02_ex = (exact_pos_unique_prob(6) ** 3) * 100
    p_mix_35_ex = (exact_pos_unique_prob(2) ** 3) * 100
    p_mix_35_in = (((1.0 - (18.0 / 94.0) ** 2) ** 94) ** 3) * 100
    print(f"  Mixed [6,6,6,2,2,2]: pos0..2 exact={p_mix_02_ex:.2f}% | pos3..5 exact={p_mix_35_ex:.4f}% (indep={p_mix_35_in:.4f}%)")
    assert round(p_mix_02_ex, 1) == 98.6
    for b, m, e_lb, e_ub in [(1, 2, 0.03667, 0.03914), (6, 2, 2.43e-9, 4.95e-7)]:
        a = 6 - b
        lb = (18.0 / 94.0) ** (m * b)
        ub = min(1.0, sum(c * ((k / 5.0) ** (m * a)) * (((95 - k) / 470.0) ** (m * b)) for k, c in S5_COUNTS.items()))
        print(f"  Offline Hamming-{b} (n_obs=6, m={m}): [{lb:.6e}, {ub:.6e}]")
        assert abs(lb - e_lb) / e_lb < 0.01 and abs(ub - e_ub) / e_ub < 0.01

    # [6] Prop. 2.1: Active Chosen-Display Query Complexity
    print("\n[6] Active Chosen-Display Query Complexity (Prop. 2.1)")
    q5, q2, b4 = math.ceil(math.log(95, 5)), math.ceil(math.log2(95)), 4 * math.log2(5)
    print(f"  Balanced 5-way adaptive (known pi): ceil(log_5(95)) = {q5}; 4-rd SSH = {b4:.2f} b | 2-hue binary: {q2}")
    assert q5 == 3 and q2 == 7 and round(b4, 2) == 9.29

    # [7] Thm. 5.6: Blind Guessing Bounds & Exact Geometric Median
    print("\n[7] Blind Guessing Exact Geometric Median (Thm. 5.6)")
    for n in [4, 6, 16, 20, 30]:
        m_ex = exact_geom_median_attempts(n)
        approx = math.log(2) * (5 ** n)
        print(f"  n={n:2d}: m_med_exact = {m_ex:,d} (vs (ln 2)*5^n = {approx:.4e})")
    assert exact_geom_median_attempts(4) == 433
    assert exact_geom_median_attempts(6) == 10831

    # [8] Thm. 5.7: Pre-Committed vs. Board-Adaptive Dictionary Work Factor & Required H_req
    print("\n[8] Frozen-State Dictionary Bounds: Pre-Committed vs. Board-Adaptive (Thm. 5.7)")
    ce = verify_adaptive_counterexamples()
    print(
        f"  Monochrome-hue counterexample (n=30): Pr[Acc|P*=P_act]=20.00% vs. p_rand(30)={p_rand(30)*100:.4f}% ({ce['ratio_mono_30']:.2f}x)"
    )
    print(
        f"  Minimal n=2, M=2 counterexample     : pre_exact={float(ce['pre_exact']):.6f} vs. "
        f"adapt_exact={float(ce['adapt_exact']):.6f} ({float(ce['adapt_exact']/ce['pre_exact']):.3f}x; "
        f"UB={float(ce['adapt_exact_ub']):.6f}) | pre_total={float(ce['pre_total']):.6f} vs. "
        f"adapt_total={float(ce['adapt_total']):.6f} ({float(ce['adapt_total']/ce['pre_total']):.3f}x)"
    )
    exp_m62, r62_ex_30, r62_k5_30 = exact_alnum62_adaptive_collision(30)
    _, r62_ex_16, _ = exact_alnum62_adaptive_collision(16)
    _, r62_ex_20, _ = exact_alnum62_adaptive_collision(20)
    print(
        f"  Alnum-62 greedy-max adaptive coll.  : E[m_max]={exp_m62:.4f} | "
        f"exact ratio over 5^-n: {r62_ex_16:.2f}x (n=16), {r62_ex_20:.2f}x (n=20), "
        f"{r62_ex_30:.2f}x (n=30; k=5 term alone {r62_k5_30:.2f}x)"
    )
    assert round(r62_ex_16, 2) == 1.39 and round(r62_ex_20, 2) == 1.72
    assert round(r62_ex_30, 2) == 3.97 and round(r62_k5_30, 2) == 1.56
    wr = verify_wraparound_total_acceptance_break()
    print(
        f"  Wrap-around L=1, n=2 (unif. P) break: E[D]={wr['e_d']}, Var(D)={wr['var_d']} -> "
        f"Pr[Accept] >= {wr['acc_lb']} ({float(wr['acc_lb']):.6f}) > 1/25 (0.040000)"
    )

    thm57_exp = {
        4:  (2.400, 35.02, 38.76, 62.15, 36.61,  3.91,  6.97),
        6:  (1.293, 50.68, 51.80, 33.59, 25.44,  7.66, 11.61),
        16: (0.8357,60.44, 60.44, 19.22, 19.19, 30.25, 34.83),
        20: (0.8336,60.49, 60.49, 19.16, 19.15, 39.53, 44.12),
        30: (0.8333,60.50, 60.50, 19.15, 19.15, 62.75, 67.34),
    }
    for n, (e_pr, e_tfr, e_tsa, e_fpfr, e_fpsa, e_hpre, e_hadapt) in thm57_exp.items():
        pr = p_rand(n)
        t_fr = exact_fresh_stopping_fixed_n(n)
        t_sa = exact_same_board_stopping_fixed_n(n)
        fp_fr = 1.0 - math.prod((1.0 - p_k(k, n - 1, 1)) ** c for k, c in S5_COUNTS.items())
        fp_sa = (18.0 / 94.0) + (76.0 / 94.0) * ((3.0 / 5.0) ** (n - 1))
        h_pre = n * math.log2(5) + math.log2(pr)
        h_adapt = (n - 1) * math.log2(5)
        alpha = 1.0 / 62.0
        p_ind = (1.0 / 120.0) * (
            44 * ((95.0 / 470.0) ** n)
            + sum(S5_COUNTS[k] * (alpha * (k / 5.0) + (1.0 - alpha) * ((95 - k) / 470.0)) ** n for k in (1, 2, 3, 5))
        )
        ratio = p_ind / (5 ** (-n))
        print(
            f"  n={n:2d}: p_rand={pr*100:6.4f}% | T_fr={t_fr:5.2f} | T_sa={t_sa:5.2f} | "
            f"FP_fr/sa={fp_fr*100:5.2f}%/{fp_sa*100:5.2f}% | H_pre={h_pre:5.2f}b | "
            f"H_adapt={h_adapt:5.2f}b | r_ind_pre={ratio:.2f}x"
        )
        assert abs(pr * 100 - e_pr) < 0.002
        assert round(t_fr, 2) == e_tfr and round(t_sa, 2) == e_tsa
        assert round(fp_fr * 100, 2) == e_fpfr and round(fp_sa * 100, 2) == e_fpsa
        assert round(h_pre, 2) == e_hpre
        assert round(h_adapt, 2) == e_hadapt
        if n == 16:
            assert round(ratio, 2) == 1.10
        if n == 30:
            assert round(ratio, 2) == 1.21

    # [9] Thm. 5.8, Table 11 & Table 13: Dynamic Escalation, Recovery & VAULT Typo Trace
    print("\n[9] Dynamic Escalating Cost, Recovery & Worked VAULT Typo Trace (Thm. 5.8, Tabs. 11 & 13)")
    dyn_exp = {
        "SSH":   (4, 16, 2.0,   0.193, 5.94, 58.86,  0.50,  1.04, 69,  2.3, 72.4, 85.1),
        "ADMIN": (6, 20, 30.0,  0.008, 4.13, 60.01,  9.58, 19.57, 85, 42.5, 66.8, 81.8),
        "VAULT": (6, 30, 120.0, 0.008, 4.96, 60.01, 56.74,116.67,101,202.0,54.5, 74.0),
    }
    for name, (nb, nm, tau, e_bl, e_kp, e_ea, e_eb_hr, e_mb_hr, e_rec_rds, e_cyc_m, e_p98, e_p99) in dyn_exp.items():
        r = exact_dynamic_known_p(nb, nm, 5, tau)
        exp_y = (5 ** nm) * (tau * nm) / SEC_PER_YEAR
        m_med = exact_geom_median_attempts(nm)
        med_y = m_med * (tau * nm) / SEC_PER_YEAR
        f, d, rec = 5, 6, []
        while f > 0 or d > 0:
            rec.append(calc_n(nb, nm, f, d, 1))
            f, d = max(0, f - 1), max(0, d - 1)
        cyc_m = sum(tau * v for v in rec) / 60.0
        p98, p99 = (0.98 ** nm) * 100, (0.99 ** nm) * 100
        print(
            f"  {name:5s}: blind={exp_y:.2e}/{med_y:.2e}y | pre={r['presat_win_blind']*100:.3f}%/{r['presat_win_known_p']*100:.2f}% | "
            f"E[att]={r['exp_attempts']:.2f} | E[boot]={r['exp_boot_s']/3600:.2f}h (max {r['max_boot_s']/3600:.2f}h) | "
            f"rec={sum(rec)} rds ({cyc_m:.1f}m) | p^n={p98:.1f}/{p99:.1f}%"
        )
        assert round(r["presat_win_blind"] * 100, 3) == e_bl
        assert round(r["presat_win_known_p"] * 100, 2) == e_kp
        assert round(r["exp_attempts"], 2) == e_ea
        assert round(r["exp_boot_s"] / 3600.0, 2) == e_eb_hr
        assert round(r["max_boot_s"] / 3600.0, 2) == e_mb_hr
        assert sum(rec) == e_rec_rds and round(cyc_m, 1) == e_cyc_m
        assert round(p98, 1) == e_p98 and round(p99, 1) == e_p99

    v_n1 = calc_n(6, 30, 1, 0)
    v_n2 = calc_n(6, 30, 2, 0)
    v_d_abort = sum(calc_n(6, 30, 0, d) * 120.0 / 60.0 for d in range(1, 7))
    print(f"  VAULT typo trace: 1st slip -> f=1, n={v_n1}, boot={v_n1*2}m | 2nd slip -> f=2, n={v_n2}, boot={v_n2*2}m | 6 aborts -> {v_d_abort:.1f}m")
    assert (v_n1, v_n1 * 2, v_n2, v_n2 * 2, v_d_abort) == (7, 14, 9, 18, 114.0)

    # [10] Sec. 6.2: Metadata Leakage Upper Bounds
    print("\n[10] Metadata Leakage Upper Bounds (Sec. 6.2)")
    meta_exp = {"SSH": (4, 16, 13, 3.70), "ADMIN": (6, 20, 15, 3.91), "VAULT": (6, 30, 22, 4.46)}
    for name, (nb, nm, e_cnt, e_bits) in meta_exp.items():
        vals = sorted({calc_n(nb, nm, f, d, 1) for f in range(6) for d in range(7)})
        print(f"  {name:5s}: {len(vals)} distinct n values -> H(n) <= {math.log2(len(vals)):.2f} b")
        assert len(vals) == e_cnt and round(math.log2(len(vals)), 2) == e_bits
    assert round(math.log2(126), 2) == 6.98
    print(f"  Full (f, d, tier): 126 tuples -> <= {math.log2(126):.2f} b")

    # [11] Sec. 7.2 & Table 15: OWC Upper Bound (C_OWC=10,000), C_data Sensitivity, & Class 2 Wear
    print("\n[11] Baochip-1x OWC Upper Bound (C_OWC=10,000/word), C_data Sensitivity & Cl.2 Wear (Table 15)")
    owc_exp = [
        (1, 1, 10000, 3333, 0.9),
        (16, 1, 160000, 53333, 14.6),
        (32, 1, 320000, 106666, 29.2),
        (64, 1, 640000, 213333, 58.4),
        (1, 256, 2560000, 853333, 233.6),
        (16, 16, 2560000, 853333, 233.6),
    ]
    for K, E, e_tot, e_cl, e_yrs in owc_exp:
        tot = K * 10_000 * E
        cl = tot // 3
        yrs = cl / (10.0 * 365.25)
        print(f"  K={K:2d} ({K*32:4d} B), E={E:3d}: {tot:9,d} OWC ceiling | ~{cl:7,d} Cl.1 (~{yrs:5.1f} y@10/d)")
        assert tot == e_tot and cl == e_cl and round(yrs, 1) == e_yrs

    n_owc_k32 = 320_000
    cdata_exp = [
        (1_000,   320, 10240,  2.9),
        (10_000,   32,  1024, 29.2),
        (100_000,   4,   128, 29.2),
    ]
    for c_data, e_smin, e_bytes, e_yrs_s32 in cdata_exp:
        s_min = max(4, math.ceil(n_owc_k32 / c_data))
        yrs_s32 = (min(n_owc_k32, 32 * c_data) // 3) / (10.0 * 365.25)
        print(
            f"  C_data={c_data:7,d}/slot: S_min={s_min:3d} slots ({s_min*32:5,d} B) to match OWC bound | "
            f"S=32 yields {yrs_s32:4.1f} y"
        )
        assert s_min == e_smin and s_min * 32 == e_bytes and round(yrs_s32, 1) == e_yrs_s32

    yrs_cl1 = n_owc_k32 / (10.0 * 3.0 * 365.25)
    yrs_cl1_cl2 = n_owc_k32 / (10.0 * 3.0 * 365.25 + 10.0 * 4.0)
    pct_delta = (yrs_cl1 - yrs_cl1_cl2) / yrs_cl1 * 100.0
    print(f"  Class 2 wear (+10 swaps/yr @ 4 ticks): {yrs_cl1:.2f} y -> {yrs_cl1_cl2:.2f} y (-{pct_delta:.2f}%)")
    assert round(yrs_cl1, 2) == 29.20 and round(yrs_cl1_cl2, 2) == 29.10 and round(pct_delta, 2) == 0.36

    # Strict < 10,000 conservatism check (C_OWC_strict = 9,999 vs provisional modeling cap 10,000)
    n_owc_strict = 32 * 9_999
    yrs_strict = (n_owc_strict // 3) / (10.0 * 365.25)
    pct_strict = (n_owc_k32 - n_owc_strict) / n_owc_k32 * 100.0
    print(f"  Strict <10k cap (9,999/word, K=32): {n_owc_strict:,d} commits ({yrs_strict:.2f} y vs {yrs_cl1:.2f} y; -{pct_strict:.2f}%)")
    assert n_owc_strict == 319_968 and round(yrs_strict, 2) == 29.20 and round(pct_strict, 2) == 0.01

    print("\n" + "=" * 96)
    print("ALL NUMERICAL REPRODUCTION & COVERED MANUSCRIPT TABLE ASSERTIONS PASSED.")
    print("=" * 96)


if __name__ == "__main__":
    main()
