# Security Policy

## Supported Versions

| Version | Status | Notes |
|---|---|---|
| **v2.x (`humbled-enclave` + `HMBL-HID` + `HB03`)** | **Supported** | Active security fixes and silicon bring-up |
| **v1.x (`dabao-console` / pre-v2)** | **End of Life** | Superseded by v2 standalone `humbled-enclave` |

---

## Reporting a Vulnerability

Please report suspected vulnerabilities responsibly by opening a private **GitHub Security Advisory** (`Security` -> `Advisories` -> `Report a vulnerability`) or contacting the maintainers directly before public disclosure.

Include:
- Affected component (`humbled-enclave`, `services/signer`, `crates/protocol`, `apps/agent`, `apps/web2`, or `firmware/esp32-ble-bridge`)
- Commit SHA or release tag
- Minimal reproduction steps and security impact

---

## Security Advisories, CVEs & Audits

- **Security Advisories & CVE Registry:** [`docs/security/README.md`](docs/security/README.md)
- **Public Audit Registry (`v1/` & `v2/`):** [`docs/audit/README.md`](docs/audit/README.md)
- **Security Threat Model:** [`docs/humbled/threat-model.md`](docs/humbled/threat-model.md)
- **Security Roadmap:** [`ROADMAP.md`](ROADMAP.md)
