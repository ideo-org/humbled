# Humbled Landing Page (`apps/landing`)

Static-first SvelteKit 5 + Tailwind CSS v4 landing page for **Humbled** (`https://humbled.ideomind.org`).

## Development

```bash
bun install
bun run gen     # Generate Cloudflare Worker types (worker-configuration.d.ts)
bun run dev     # Start local Vite dev server
bun run check   # Verify Wrangler types, svelte-kit sync, and svelte-check
bun run build   # Build production bundle (.svelte-kit/cloudflare)
```

## Updating Copy & Claims

- All landing-page sections, compatibility statuses (`Supported`, `In progress`, `Planned`), pricing tiers, and FAQs live in `src/lib/data/landing.ts`.
- Legal & trust routes:
  - `/privacy` (`src/routes/privacy/+page.svelte`)
  - `/security` (`src/routes/security/+page.svelte`)
  - `404` / error page (`src/routes/+error.svelte`)
- Fonts (`@fontsource/geist`, `@fontsource/jetbrains-mono`) and inline SVG icons (`src/lib/components/Icon.svelte`) are self-hosted—no external font/icon CDNs are used.

## Google Form Integration (`config/form.json`)

The Request Access section uses **Option A** (embedded Google Form `<iframe>` + `"Open form in a new tab"` fallback link with prefilled URL parameters).

To connect or update the Google Form:
1. Open your Google Form's **published responder link** (`/viewform`, never commit the `/edit` link or Sheet URL).
2. Extract each question's `entry.XXXXXXXXX` ID using Google Forms' **"Get pre-filled link"** menu.
3. Update `config/form.json`:
   - Set `"configured": true`
   - Set `"publicUrl"` and `"embedUrl"` (`?embedded=true`)
   - Populate `"entryIds"` (`fullName`, `workEmail`, ..., `source`, `consent`)
4. Rebuild (`bun run build`) and redeploy.

## Deployment (Cloudflare)

1. Point the `humbled.ideomind.org` CNAME record at your Cloudflare Pages/Workers custom domain and enable HTTPS.
2. Security headers and CSP (`frame-src https://docs.google.com`) are configured in `static/_headers`.
3. Merging to `main` with changes in `apps/landing/**` triggers `.github/workflows/landing-deploy.yml` (requires `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` repository secrets).
4. Manual deploy from `apps/landing`:

```bash
bun run build
bunx wrangler deploy
```
