# Humbled Legacy Web UI (`apps/web`) — Deprecated

> **Deprecation Notice:** The legacy vanilla HTML/JS interface in `apps/web/static/` is deprecated in favor of `apps/web2/` (SvelteKit 5 MPA with `/oauth/device` single-use 6-digit device authorization, `/settings`, and `/sandbox`).
>
> `apps/web/server.py` remains temporarily as a local HTTP-to-HMBL compatibility coordinator for existing CI scripts and defaults to serving `apps/web2/build`. New deployments should use `humbled-agent --http-listen 127.0.0.1:9999` or host `apps/web2` on Cloudflare / ESP32.
