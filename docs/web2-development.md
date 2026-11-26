# Humbled Web2 Client Development & Architecture (v0.3)

**Application:** `apps/web2`  
**Framework:** SvelteKit 5 + `@sveltejs/adapter-static`  
**Purpose:** Responsive, static single-page interface for visual challenge authorization.

---

## 1. Overview & Principles

`apps/web2` is Humbled's second official client interface:
- **Zero Server Runtime Dependency:** Pre-rendered to 100% static HTML, JavaScript, and CSS. Runs identically when served by Node, Bun, Python loopback, or an ESP32 microcontroller with 1.5MB SPIFFS flash.
- **Responsive Design:** Optimized for both desktop displays and narrow mobile viewports ($320\text{px}+$) in portrait and landscape orientations.
- **Physical & Visual D-Pad:** Large touch/click buttons for Up, Down, Left, Right, and Skip, with keyboard arrow-key navigation.
- **Strict Separation of Authority:** Does NOT perform challenge verification, store private keys, or maintain signing authority. All verification is handled by the backend microkernel.

---

## 2. Directory Structure

```
apps/web2/
├── package.json               # SvelteKit + adapter-static configuration
├── svelte.config.js           # Static adapter prerender setup
├── vite.config.ts             # Vite build pipeline
├── src/
│   ├── app.html               # Minimal HTML5 shell
│   ├── routes/
│   │   ├── +layout.svelte     # Application layout, branding, and status footer
│   │   ├── +page.svelte       # Active authorization session view
│   │   └── sandbox/
│   │       └── +page.svelte   # Developer sandbox (offline mock challenge generator)
│   └── lib/
│       ├── types/
│       │   └── protocol.ts    # Unified contract types
│       ├── stores/
│       │   ├── api.ts         # REST API fetch client & mock generator
│       │   └── challenge.svelte.ts # Svelte 5 reactive challenge state
│       └── components/
│           ├── ChallengeGrid.svelte  # Scrambled letter/color group display
│           ├── DirectionPad.svelte   # Up/Down/Left/Right/Skip controls
│           ├── StatusBanner.svelte   # Lifecycle state badge
│           ├── SessionCard.svelte    # Session digest, fingerprint, and timer
│           └── KeyInfoModal.svelte   # Public key inspector modal
└── build/                     # Production static build output (~230 KB total)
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
