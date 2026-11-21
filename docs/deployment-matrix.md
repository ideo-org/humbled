# Humbled Deployment Matrix (v0.3)

**Version:** 0.3.0  
**Matrix Scope:** All supported clients, hosting targets, and authoritative execution backends.

---

## 1. Client & Target Matrix

| Deployment Profile | Client | Static Hosting Target | Authoritative Backend | Status |
|---|---|---|---|---|
| **A: VM-Hosted v0.2 Baseline** | `apps/web` (Vanilla) | VM Python Server (`:44556`) | Hosted Signer (Xous/Dabao) | Supported (Baseline) |
| **B: VM-Hosted v0.3 SvelteKit** | `apps/web2` (SvelteKit) | VM Python Server (`:44556`) | Hosted Signer (Xous/Dabao) | Supported (v0.3) |
| **C: Simulated ESP32 Bridge** | `apps/web2` (SvelteKit) | Simulated ESP32 (`:8080`) | Hosted Signer (Xous/Dabao) | Supported (v0.3) |
| **D: Physical ESP32 Hardware** | `apps/web2` (SvelteKit) | ESP32-WROOM-32 (SPIFFS Flash) | Physical Dabao Hardware | Hardware Ready |

---

## 2. Invariant Security Properties Across All Profiles

Every supported profile preserves all fundamental Humbled security properties:
1. **Zero Key Export:** The Ed25519 private key never touches the host disk, memory, or network.
2. **Single-Authority Signing:** The backend microkernel is the sole entity that generates challenges, validates answers, and emits signatures.
3. **Single-Use Authorization:** Consuming an authorized session produces exactly one signature. Replay attempts are rejected.
4. **No Fallback:** Neither the agent nor any bridge falls back to local signing if the backend is unreachable or verification fails.
5. **Bounded Transports:** Payloads are capped at 64 KB across all transports.
