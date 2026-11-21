# Humbled v0.3.0 Release Notes

**Tag:** `v0.3-poc`  
**Date:** 2026-11-21  
**Tagline:** *Your laptop can ask. The chip decides.*

---

## 1. Executive Summary

Humbled v0.3 introduces multi-client support, a formalized application contract, and simulated embedded hosting without compromising on core security invariants:
- **Zero Regressions:** The existing v0.2 application (`apps/web`) remains fully supported and all v0.2 acceptance tests continue to pass.
- **SvelteKit Static Client (`apps/web2`):** Completed as an officially supported static client with zero server runtime dependencies.
- **Shared Client Contract:** Documented in `docs/client-contract.md` and packaged in `packages/client/` (`@humbled/client`).
- **Simulated ESP32 Hosting:** Serves static client assets from a 1.5MB SPIFFS flash budget and bridges visual authorization requests to the authoritative backend.
- **End-to-End Live OpenSSH Verification:** Verified across loopback and simulated embedded bridge targets.

---

## 2. Key Deliverables & Changes

1. **`apps/web2` (SvelteKit Static Client):**
   - Built with `@sveltejs/adapter-static` for 100% serverless delivery.
   - Bundle size: $\sim 230$ KB uncompressed ($\sim 60$ KB gzip), consuming only 14.6% of the 1.5MB SPIFFS partition budget.
   - Responsive design supporting viewports from 320px mobile to high-resolution desktop.
   - Developer sandbox at `/sandbox` for offline testing.

2. **Unified Client Contract (`docs/client-contract.md` & `packages/client/`):**
   - Versioned protocol framing (Magic `HMBL`, version `1`, 64KB max payload).
   - Typed TypeScript contract package with runtime validation.
   - Acceptance test suite in `tests/client-contract/test_contract.py`.

3. **Simulated ESP32 Device & Web Bridge (`sim/esp32/` & `firmware/esp32-web-bridge/`):**
   - Packaging pipeline in `tools/package-esp32-assets/package.py`.
   - Desktop embedded simulator in `sim/esp32/runner.py`.
   - C/ESP-IDF firmware source code in `firmware/esp32-web-bridge/main/main.c`.
   - Wokwi configuration in `sim/esp32/configuration/`.

4. **Master Verification Suite (`tools/windows/test-v03.ps1`):**
   - Orchestrates v0.2 regressions, contract tests, web2 live SSH tests, and ESP32 bridge live SSH tests.
