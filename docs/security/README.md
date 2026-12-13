# Humbled Security Advisories & CVE Registry

This directory tracks actionable security advisories (`HMB-SA-*`) and CVE assignments for **Humbled**, complementing the point-in-time engineering audit reports in [`docs/audit/`](../audit/README.md).

---

## Active & Recent Advisories (v2)

| Advisory ID | CVE | Severity | Component | Summary | Status |
|---|---|---|---|---|---|
| **[HMB-SA-2026-001](HMB-SA-2026-001.md)** | *Pending / Internal* | **High** | `services/signer` (`BeginSigningRequest`, `BeginAdminSession`, `CancelRequest`) | Challenge-request lockout bypass & `Begin -> GetChallenge -> Cancel` grid-harvesting bursts (`HMB-v2-001`) | **Patched** |
| **[HMB-SA-2026-002](HMB-SA-2026-002.md)** | *Pending / Internal* | **Medium** | `services/signer` (`get_session_status`, `begin_signing_request`) | `get_session_status` timeout penalty bypass (`HMB-v2-006`) & Round-1 grid regeneration across failed/timed-out retries (`HMB-v2-007`) | **Open (Tracked in [`ROADMAP.md`](../../ROADMAP.md))** |
| **[HMB-SA-2026-003](HMB-SA-2026-003.md)** | *Hardware Boundary* | **High (Physical)** | Baochip `Slot 3` (`dev.key`) + `HB03` (`slot 199`) | Physical evil-maid firmware replacement on unrevoked devchips | **Mitigated in Production (OTP `Slot 3` Revocation)** |
| **[HMB-SA-2026-004](HMB-SA-2026-004.md)** | *Pending / Internal* | **High** | `services/signer` & `humbled-enclave` | Host-side throttling & 1P* round escalation bypass via custom `humbled-signer` / direct USB-HID | **Open** |

---

## Historical Findings (`v1` & `v2` Audits)

For earlier findings (`HMB-2026-001` through `HMB-2026-030` and `v2-001`–`v2-004`), see [`docs/audit/README.md`](../audit/README.md).
