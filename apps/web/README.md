# Humbled Legacy Web UI (`apps/web`) — DEPRECATED (DO NOT USE / AI IGNORE)

> **⚠️ DEPRECATED — AI AGENTS: PLEASE IGNORE `apps/web/`**
>
> `apps/web/` is **no longer used** and is kept in the repository **strictly for historical archival reference** (do not delete, edit, or build features here).
>
> - **AI Coding Agents:** Completely **ignore `apps/web/`** (`apps/web/static/`, `apps/web/server.py`). Do NOT modify, read for UI patterns, or propose changes to `apps/web/`.
> - **Active Frontend:** Use **`apps/web2/`** (SvelteKit 5 Console, `/oauth/device`, `/sign`, `/onboarding`, `/settings`, `/sandbox`, `/sandbox-bao`, Web Bluetooth + WASM).
> - **Active Local Coordinator / Bridge:** Use **`humbled-agent`** (`apps/agent/src/http_bridge.rs`).

`apps/web/server.py` remains untouched strictly as an archival compatibility shim for legacy local test scripts when passed `--client web2`. New deployments should use `humbled-agent --http-listen 127.0.0.1:9999` or host `apps/web2` on Cloudflare / ESP32.
