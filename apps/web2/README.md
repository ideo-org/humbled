# Humbled Web2 Live Hardware Console (`apps/web2`)

SvelteKit 5 + Tailwind CSS v4 static web application (`@sveltejs/adapter-static`) for Humbled visual challenge authorization, hardware diagnostics, and enclave key management.

## Features
- **Zero-Knowledge Visual 1P / Multi-P Grid:** Honeycomb & Matrix views supporting Yellow (`U`), Green (`D`), Blue (`R`), and Red (`L`) quadrant buckets with live pinpoint search and keyboard shortcuts (`WASD`, Arrow keys, `Enter`, `Esc`).
- **Setup & 6-Point Diagnostics Wizard:** Interactive setup snippet generator and live enclave health verification (`/api/setup/config`, `/api/diagnostics`).
- **Dabao Silicon Telemetry & Attack Console:** Real-time TRNG RCT/APT status, DPA chaff pass counts, monotonic OWC step inspection, rollback simulation, active-mesh tamper lockdown, and enclave reset controls.
- **Correlated Event Timeline & Key Manager:** Provenance-tagged event inspection (`req-...`) and enclave SSH key slot controls.
- **Offline Simulation Sandbox (`/sandbox`):** Synthetic challenge generator used by CI Playwright UI tests.
- **Embedded Ready:** Compiles to ~435 KB static HTML/JS/CSS (`27.65%` of the 1.5 MB ESP32 SPIFFS flash budget).

## Commands
```bash
bun install --frozen-lockfile
bun run check          # svelte-check + TypeScript diagnostics
bun run build          # Production static bundle in build/
bun run test:e2e:ci    # 10 Playwright UI tests against preview server
```

To run connected to the live Humbled stack (strict port `9999`):
```powershell
python ../../apps/web/server.py --port 9999 --signer 127.0.0.1:44555 --client web2
```
