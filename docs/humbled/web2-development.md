# Humbled Web2 Enterprise MPA Architecture

**Application:** `apps/web2`  
**Framework:** SvelteKit 5 + `@sveltejs/adapter-static` & `@sveltejs/adapter-cloudflare`  
**Purpose:** Multi-page interface for `1P*` onboarding, WebHID / Web Bluetooth / USB-C / Simulator device pairing, single-use device authorization, activity monitoring, key configuration, and WASM sandbox evaluation.

---

## 1. Overview & Routes

`apps/web2` serves cleanly from `humbled-agent --http-listen` (`127.0.0.1:44556` / `44557` / `9999`), `apps/web/server.py`, or Cloudflare Pages (`https://app.humbled.ideomind.org`):
- `/` — Enterprise overview, enclave key status, brute-force alerts, and quick session launcher.
- `/onboarding` — 4-step `1P*` provisioning wizard (4-color VIBGYOR/CVD-safe selection, manual `U`/`D`/`L`/`R` mapping, `1–64` char passphrase + live brute-force resistance preview, whole-password crack test, and write-once `CompleteOnboarding` RRAM sealing).
- `/oauth/device` (`/auth/device` alias) — Clean 6-digit OAuth-style device confirmation (`Connect & Authorize` claims single-use PIN atomically via `POST /api/device/claim` in Dabao OWC memory).
- `/sign` — Browser-mediated Web Bluetooth (`BLE GATT`) & WebHID signing view (`/sign#req=...&tok=...`).
- `/activity` — Live `1P*` attempt, failure escalation, and lockout monitor (`GetActivityStats`).
- `/usb` (`/settings/usb` alias) — Direct USB-C HID / CDC-ACM workflow and USB-only security policy toggle.
- `/esp32` (`/settings/esp32` alias) — ESP32 BLE bridge management (`Humbled-ESP32-BLE` & `BLE Sim` on `localhost:8080`).
- `/settings` (`/configuration` alias) — Relay URL, transport mode policy (`both` / `usb` / `esp32`), on-chip SSH Key Manager, TOTP/1P* policy, and OpenSSH diagnostics.
- `/sandbox` (`/playground` alias) & `/sandbox-bao` — Offline WASM / simulator `1P*` workbench, exponential brute-force resistance visualization, glitch sensors, fault-injection attack console, and correlated event log.
- `/terminal`, `/about`, `/mission`, `/github` — Interactive terminal walkthrough and product documentation views.

---

## 2. Directory Structure

```text
apps/web2/
├── package.json
├── vite.config.ts             # Dual Cloudflare + static adapter
├── static/
│   └── llms.txt               # Agent install & v2 onboarding guide
├── src/
│   ├── routes/
│   │   ├── +layout.svelte     # Enterprise Obsidian shell & MPA navigation
│   │   ├── +page.svelte       # Overview & quick launcher
│   │   ├── onboarding/        # 4-step 1P* provisioning & RRAM sealing
│   │   ├── oauth/device/      # Single-use 6-digit PIN click-to-claim flow
│   │   ├── sign/              # Web Bluetooth / direct hardware signing
│   │   ├── activity/          # Attempt & escalation activity monitor
│   │   ├── usb/               # Direct USB HID / serial host hub
│   │   ├── esp32/             # ESP32 BLE bridge configuration
│   │   ├── settings/          # Relay endpoint, transport policy, keys & wizard
│   │   └── sandbox/           # WASM / simulator workbench & attack console
│   └── lib/
│       ├── hid/transport.ts   # Chrome WebHID HMBL-HID v1 transport (0x1D50:0x6197)
│       ├── ble/transport.ts   # Web Bluetooth GATT & BLE Sim (localhost:8080)
│       ├── wasm/              # Compiled crates/wasm-enclave bundle (`just wasm`)
│       ├── types/protocol.ts  # Unified contract & transport types
│       ├── stores/
│       │   ├── api.ts         # REST / WebHID / BLE / WASM transport router
│       │   ├── device.svelte.ts # dApp-style device connection modal state
│       │   ├── palette.svelte.ts # 16-hue VIBGYOR + Black/White & CVD-safe palette
│       │   ├── relay.svelte.ts
│       │   └── challenge.svelte.ts
│       └── components/        # ConnectDeviceModal, ChallengeGrid, SandboxWorkbench, etc.
└── build/                     # Production static bundle (`just web-build`)
```

---

## 3. Local Development & Build Commands

### Install Dependencies
```powershell
cd apps/web2
bun install
```

### Run Dev Server (with HMR)
```powershell
bun run dev --port 5173
```

### Build Static Production Bundle
```powershell
bun run build
```
Output is emitted to `apps/web2/build/`.

### Host with Python Static Server (VM Mode)
```powershell
python apps/web/server.py --client web2 --port 9999 --signer 127.0.0.1:44555
```

---

## 4. Developer Sandbox Mode

For testing UI interactions without running the SSH daemon or signer microkernel:
- Navigate to `http://127.0.0.1:9999/sandbox` (or run `bun run preview --port 4173`).
- The sandbox generates synthetic visual challenges locally using `generateMockChallenge()`, allowing testing of direction pad responses, timeouts, and responsive viewport layouts.
