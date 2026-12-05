# Reference Implementation & Provenance Notes (PRD v0.2)

- **Date:** 2026-11-21
- **Author:** Hiro & Humbled Core Team
- **Milestone:** Phase A — Baseline & Source Inspection

---

## 1. Upstream & Reference Repositories

In accordance with PRD v0.2 Section 7 ("Reference implementation strategy"), the development team inspected the following upstream repositories:

| Repository | Pinned Commit | Role & Provenance |
|---|---|---|
| `ideo-mind/1p-wallet.streamlit` | `9e0a6165ef1a0239c8ab34636848cfb1e098a06a` | Minimalist single-round visual challenge flow, direction codes (`U`, `D`, `L`, `R`, `S`), and state handling. |
| `ideo-mind/moneypot.evm` | `2279ca8394c16e5b16d6d83e1a3ddc36b6396d8f` | Modern browser visual authentication display (`AuthenticationDisplay.tsx`), color cards/orbs, responsive UI patterns. |
| `ideo-mind/auth.money` | `757d4da44ecd30d085c22e5451ce7ecd07b3f515` | Backend challenge generator and solution verifier (`src/utils/crypto.ts`), entropy mixing, and credential isolation. |

---

## 2. Reusable Components & Architectural Adaptations

### 2.1 The 1P Visual Protocol Core
The 1P (One-Password / One-Prompt) protocol operates on an asymmetric visual challenge:
1. **User Credentials:**
   - Secret character $c \in \Sigma$ (e.g. `'K'`).
   - Private color-to-direction legend $L: \text{Color} \to \{\text{Up}, \text{Down}, \text{Left}, \text{Right}, \text{Skip}\}$.
2. **Challenge Generation (Simulator / Backend Owned):**
   - The backend creates an alphabet grid containing $N$ characters (including the secret character $c$).
   - Characters are partitioned into 4 distinct color buckets: `Red`, `Green`, `Blue`, `Yellow`.
   - The secret character $c$ is assigned a color $C(c)$ in the challenge grid.
   - The backend computes the expected answer $A = L(C(c))$.
   - **Crucial Boundary:** The backend returns *only* the character sets and their color groupings to the UI server and browser. The expected answer $A$ and secret character $c$ **never leave backend process memory**.
3. **Response Submission & Verification:**
   - The user identifies their secret character on screen, observes its assigned color, and enters the direction mapped by their personal legend.
   - The user submits direction $D \in \{ \text{U}, \text{D}, \text{L}, \text{R}, \text{S} \}$.
   - The backend checks $D == A$.
   - **Single-Use Authorization:** A successful match authorizes exactly one pending signing operation for that exact payload digest. The authorization is atomically consumed upon signature generation.

---

## 3. Rust Native Implementation

Rather than running heavy Node/Python runtimes inside the microkernel/simulator environment, the 1P challenge generation and verification logic is natively ported to safe, no-std-ready Rust inside `crates/protocol` and `services/signer`:
- Deterministic CSPRNG shuffling using `rand_core` / `rand::Rng`.
- Constant-time string and direction comparison.
- Atomic state machine transitions (`Pending` $\to$ `Challenging` $\to$ `Authorized` $\to$ `Signing` $\to$ `Completed`).
- Zero dependencies on external web services or blockchain runtimes.
