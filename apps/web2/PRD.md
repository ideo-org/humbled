# Product Requirements Document (PRD): Humbled Web UI v2 (SvelteKit + Svelte 5)

- **Document Version:** 1.0.0
- **Status:** Draft / Ready for Implementation
- **Target Application:** `apps/web2` (SvelteKit 3.2 + Svelte 5.57 + Tailwind CSS 4)
- **Backend Target:** Humbled Hosted Signer Service (HMBL v1 Protocol / Loopback REST Relay)

---

## 1. Executive Summary

Humbled is a hardware-enforced SSH authentication system operating under the principle *"Your laptop can ask. The chip decides."* During SSH authentication, the host system cannot access the private key; instead, an on-chip or microkernel signing service requires an interactive user authorization challenge before producing an Ed25519 signature.

`apps/web2` represents the next-generation web client for Humbled. Built on **SvelteKit** and **Svelte 5 Runes**, it elevates the original vanilla proof-of-concept into a high-performance, keyboard-first, accessible, and reactive authorization interface and identity dashboard.

---

## 2. Goals & Non-Goals

### 2.1 Goals
1. **Ultra-Low-Latency Challenge Gating:** Render the 4-bucket visual challenge instantaneously with sub-millisecond reactive state transitions using Svelte 5 runes (`$state`, `$derived`, `$effect`).
2. **Keyboard-First & Accessible (a11y):** Enable zero-mouse terminal workflow via directional arrow keys (`↑`, `↓`, `←`, `→`), `Space`/`Enter` to confirm, `Esc` to cancel, and `S` to skip.
3. **Dual-Mode Operation:**
   - **Ephemeral Mode:** Focused single-screen challenge authorization view when launched by `ssh` via `/?session=<id>`.
   - **System Dashboard Mode:** Overview of active Ed25519 public key, SHA256 fingerprint, microkernel health, active sessions, and signing event history when accessed directly (`/`).
4. **Developer Simulation Sandbox:** Built-in interactive mock mode (`/sandbox`) allowing UI development and end-to-end testing without running the Xous microkernel or OpenSSH stack.
5. **Static Bundle Target:** Fully compatible with `@sveltejs/adapter-static` for zero-node deployment (can be served directly by `humbled-agent` in Rust or `server.py` in Python).

### 2.2 Non-Goals
- Key generation or private key handling on the client (all cryptographic secrets remain exclusively inside the signer microkernel).
- Multi-user authentication / cloud user management (Humbled is strictly a local host-to-hardware boundary on loopback).
- Replacing the low-level SSH agent named pipe protocol (`\\.\pipe\humbled-ssh-agent`).

---

## 3. Architecture & System Context

```
+-------------------------------------------------------------------------+
|                              HOST SYSTEM                                |
|                                                                         |
|  +--------------------+        OpenSSH Agent Protocol                   |
|  | Windows OpenSSH    | <----------------------------------+            |
|  | (ssh.exe / ssh-add)|   (\\.\pipe\humbled-ssh-agent)      |            |
|  +--------------------+                                     |            |
|                                                             v            |
|  +--------------------+        HTTP / Static Delivery     +-----------+  |
|  | Svelte 5 Web UI    | <-------------------------------> |   Agent / |  |
|  | (apps/web2 @:44556)|    (adapter-static SPA bundle)    |   Relay   |  |
|  +--------------------+                                   +-----------+  |
|             |                                                   |        |
|             | REST / JSON Loopback API                          | TCP    |
|             v                                                   v        |
|  +--------------------------------------------------------------------+  |
|  |            HMBL v1 Relay Gateway (Loopback 127.0.0.1:44555)         |  |
|  +--------------------------------------------------------------------+  |
|                                 | Loopback TCP (127.0.0.1:44555)         |
+---------------------------------|---------------------------------------+
                                  v
+-------------------------------------------------------------------------+
|                       XOUS HOSTED MICROKERNEL                           |
|                                                                         |
|  +----------------------+                     +----------------------+  |
|  | Visual State Machine | <-----------------> | humbled-signer       |  |
|  | (4 Color Buckets)    |                     | (Ed25519 Secret Key) |  |
|  +----------------------+                     +----------------------+  |
+-------------------------------------------------------------------------+
```

---

## 4. User Experience & Core Workflows

### 4.1 Ephemeral SSH Authorization Workflow
1. User runs `ssh user@remote-host` in terminal.
2. `humbled-agent` receives an OpenSSH sign request and initializes an authorization session in the microkernel.
3. A browser tab opens automatically at `http://127.0.0.1:44556/?session=sess_abc123`.
4. The user sees:
   - Active session ID & SHA256 digest of the challenge payload.
   - Dynamic 60-second authorization countdown.
   - Four high-contrast color buckets containing randomized character sets.
5. The user identifies their predetermined private character, hits the corresponding arrow key on their keyboard, and presses `Enter`.
6. State immediately transitions to **Authorized**; the signer emits the Ed25519 signature; SSH login succeeds in terminal.

### 4.2 Dashboard & Status Inspection Workflow
1. User navigates to `http://127.0.0.1:44556/`.
2. The UI queries `/api/info` to retrieve the current public key, comment, and SHA256 fingerprint.
3. Displays microkernel connection status (online/offline latency indicator).
4. Provides quick-copy button for OpenSSH `authorized_keys` line.

---

## 5. Functional Requirements (FR)

### FR-1: Svelte 5 Runes Reactive State Architecture
- State management must utilize modern Svelte 5 runes (`$state`, `$derived`, `$effect`):
  - `session`: Stores `id`, `payloadDigest`, `expiresAt`, `status`, `round`.
  - `challenge`: Stores the 4 color buckets (`red`, `green`, `blue`, `yellow`) and available directions.
  - `selectedDirection`: Stores user choice (`'U' | 'D' | 'L' | 'R' | 'S' | null`).
  - `countdown`: Derived reactive remaining seconds computed via `$derived`.
  - `canSubmit`: `$derived(selectedDirection !== null && session.status === 'Challenging')`.

### FR-2: Keyboard Navigation & Hotkeys
- Global window keydown listener active during `Challenging` state:
  - Arrow Up (`↑`) or `w` / `W` $\rightarrow$ Select Up (`U`)
  - Arrow Down (`↓`) or `s` / `W` $\rightarrow$ Select Down (`D`)
  - Arrow Left (`←`) or `a` / `A` $\rightarrow$ Select Left (`L`)
  - Arrow Right (`→`) or `d` / `D` $\rightarrow$ Select Right (`R`)
  - `x` or `X` $\rightarrow$ Select Skip (`S`)
  - `Enter` or `Space` $\rightarrow$ Submit authorized response (if selection made)
  - `Escape` $\rightarrow$ Trigger cancel session confirmation modal

### FR-3: Visual Challenge Card & Color Buckets
- 4 color cards styled with Tailwind CSS v4:
  - **Red** (`border-red-500/40`, `bg-red-950/20`, text accents)
  - **Green** (`border-emerald-500/40`, `bg-emerald-950/20`, text accents)
  - **Blue** (`border-cyan-500/40`, `bg-cyan-950/20`, text accents)
  - **Yellow** (`border-amber-500/40`, `bg-amber-950/20`, text accents)
- Character badges must be rendered in clear monospace typography (`font-mono`) with high legibility.
- Selection indicator on directional buttons with spring or smooth ease transitions.

### FR-4: Countdown Timer & Expiration Handling
- Smooth countdown timer with progressive visual urgency:
  - 60s – 30s: Normal cyan/slate neutral state.
  - 29s – 10s: Amber caution glow.
  - 9s – 0s: Red alert pulse animation.
- Upon timer hitting `0`, client immediately queries `/api/status` and transitions UI to `Expired` state, locking all input controls.

### FR-5: Terminal Status Screens
- Clean transition screens for all session terminal states:
  - `Authorized`: Green confirmation banner with animated checkmark and copy: *"Cryptographic signature released to terminal."*
  - `Failed`: Red alert screen displaying *"Incorrect direction submitted. Microkernel refused signing authorization."*
  - `Expired`: Slate/red timeout notice with instructions to re-run SSH command.
  - `Cancelled`: Muted notification confirming the operation was aborted.

### FR-6: Offline Development Sandbox (`/sandbox`)
- A dedicated route `src/routes/sandbox/+page.svelte` that mocks the signer API:
  - Generates synthetic 64-character challenges with arbitrary secret characters.
  - Provides controls to simulate latency, timeout expiration, wrong-answer failure, and successful authorization.
  - Enables rapid UI and Playwright testing without backend daemons.

---

## 6. Technical Stack & Implementation Details

| Layer | Technology | Details |
| :--- | :--- | :--- |
| **Framework** | SvelteKit 3.2 + Svelte 5 | Svelte 5 runes (`$state`, `$derived`, `$props`) |
| **Build Tooling** | Vite 8 + TypeScript 6 | Strict type-checking with `svelte-check` |
| **Styling** | Tailwind CSS v4 (`@tailwindcss/vite`) | Dark terminal aesthetic, CSS variables |
| **Deployment Adapter**| `@sveltejs/adapter-static` | Single Page Application (SPA) fallback to `index.html` |
| **End-to-End Testing**| Playwright Test | Automated keyboard navigation and challenge validation |

---

## 7. Proposed File Structure (`apps/web2`)

```
apps/web2/
├── src/
│   ├── lib/
│   │   ├── components/
│   │   │   ├── ChallengeGrid.svelte    # 4-bucket color display
│   │   │   ├── DirectionPad.svelte     # Interactive & hotkey-bound D-pad
│   │   │   ├── SessionCard.svelte      # Session ID, Digest & countdown timer
│   │   │   ├── StatusBanner.svelte     # Authorized / Failed / Expired states
│   │   │   └── KeyInfoModal.svelte     # Public key & fingerprint inspector
│   │   ├── stores/
│   │   │   ├── challenge.svelte.ts     # Svelte 5 reactive challenge state
│   │   │   └── api.ts                  # Fetch client for /api endpoints
│   │   ├── types/
│   │   │   └── protocol.ts             # TypeScript interfaces for HMBL API
│   │   └── index.ts
│   ├── routes/
│   │   ├── +layout.svelte              # Main shell (dark theme, header, logo)
│   │   ├── +page.svelte                # Auto-detects ?session= or shows dashboard
│   │   └── sandbox/
│   │       └── +page.svelte            # Developer mock sandbox
│   ├── app.d.ts
│   └── app.html
├── static/
│   └── favicon.svg
├── tests/
│   └── e2e/
│       ├── challenge.spec.ts           # Playwright challenge submission tests
│       └── keyboard.spec.ts            # Hotkey navigation validation
├── package.json
├── svelte.config.js
├── tailwind.config.js (or CSS import)
├── tsconfig.json
└── vite.config.ts
```

---

## 8. API Contract (Backend Interoperability)

The SvelteKit application interfaces with the loopback relay (`server.py` or `humbled-agent`) via the following JSON endpoints:

### 1. `GET /api/challenge?session={sessionId}`
* **Response:**
  ```json
  {
    "ok": true,
    "data": {
      "session_id": "sess_12345",
      "round": 1,
      "buckets": {
        "red": ["A", "B", "C", "D"],
        "green": ["E", "F", "G", "H"],
        "blue": ["I", "J", "K", "L"],
        "yellow": ["M", "N", "O", "P"]
      },
      "expires_in_secs": 60,
      "payload_digest": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    }
  }
  ```

### 2. `POST /api/response`
* **Body:**
  ```json
  {
    "session_id": "sess_12345",
    "round": 1,
    "response": "U"
  }
  ```
* **Response:** `{"ok": true, "data": {"status": "Authorized"}}`

### 3. `POST /api/cancel`
* **Body:** `{"session_id": "sess_12345"}`
* **Response:** `{"ok": true}`

### 4. `GET /api/info`
* **Response:**
  ```json
  {
    "ok": true,
    "version": {"protocol": 1, "implementation": "humbled-signer 0.2.0"},
    "public_key": {
      "algorithm": "ssh-ed25519",
      "authorized_keys_line": "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5... humbled-hosted@xous",
      "fingerprint": "SHA256:d8N7x...="
    }
  }
  ```

---

## 9. Verification & Acceptance Criteria

1. **Build Success:** Running `npm run build` in `apps/web2` must produce a static build in `build/` with zero TypeScript or Svelte diagnostics errors.
2. **Keyboard Operation:** An authorization flow must be completable entirely using `ArrowRight` + `Enter` without touching the mouse.
3. **Reactive Timer:** The countdown must accurately tick down every second and immediately invalidate the challenge at 0s.
4. **Offline Sandbox:** Navigating to `/sandbox` must permit manual verification of all state transitions (Pass, Fail, Expire, Cancel).
5. **E2E Test Suite:** Playwright tests (`npm run test`) must pass across Chromium and Firefox engines.
