# Humbled Web2 Enterprise MPA Architecture

**Application:** `apps/web2`  
**Framework:** SvelteKit 5 + `@sveltejs/adapter-static` & `@sveltejs/adapter-cloudflare`  
**Purpose:** Multi-page enterprise interface for single-use device PIN authorization, direct USB & ESP32 transport management, key configuration, and sandbox evaluation.

---

## 1. Overview & Routes

`apps/web2` serves cleanly from `humbled-agent --http-listen`, the ESP32 SPIFFS flash partition (`<= 1.5 MB`), `apps/web/server.py`, or Cloudflare Pages:
- `/` — Enterprise overview, enclave key status, and quick PIN launcher.
- `/oauth/device` (`/auth/device` alias) — Clean 6-digit OAuth-style device confirmation (`Connect & Authorize` burns single-use PIN atomically via `POST /api/device/claim` in Dabao OWC memory).
- `/usb` — Direct USB-C CDC-ACM hardware workflow (`/dev/cu.usbmodem*` on macOS, `/dev/ttyACM*` on Linux, zero ESP32 LCD required) and USB-only security policy toggle.
- `/esp32` — ESP32 SPIFFS & wireless bridge management (automatically locked out when `USB Direct Only` mode is active).
- `/settings` (`/configuration` alias) — Relay URL, transport mode policy (`both` / `usb` / `esp32`), on-chip SSH Key Manager, TOTP policy, and OpenSSH diagnostics wizard.
- `/sandbox` (`/playground` alias) — Offline challenge simulator, glitch sensors, fault-injection attack console, and correlated event log.

---

## 2. Directory Structure

```text
apps/web2/
├── package.json
├── vite.config.ts             # Dual Cloudflare + static adapter
├── src/
│   ├── routes/
│   │   ├── +layout.svelte     # Enterprise Obsidian shell & MPA navigation
│   │   ├── +page.svelte       # Overview & quick PIN launcher
│   │   ├── oauth/device/      # Single-use 6-digit PIN click-to-claim flow
│   │   ├── usb/               # Direct USB Serial host hub (Mac/Linux USB-C)
│   │   ├── esp32/             # ESP32 SPIFFS bridge configuration
│   │   ├── settings/          # Relay endpoint, transport policy, keys & wizard
│   │   └── sandbox/           # Simulator, glitch sensors & attack console
│   └── lib/
│       ├── types/protocol.ts  # Unified contract & transport types
│       ├── stores/
│       │   ├── api.ts         # REST client & standalone evaluation store
│       │   ├── relay.svelte.ts# Dynamic relay URL & transport mode store
│       │   └── challenge.svelte.ts
│       └── components/
└── build/                     # Production static bundle (~790 KB total, < 1.5 MB SPIFFS)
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
