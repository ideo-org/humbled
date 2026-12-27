<script lang="ts">
	import HumbledLogo from '#lib/components/HumbledLogo.svelte';
	import {
		APP_URL,
		GITHUB_REPO_URL,
		PAPER_DOI_URL,
		PAPER_PDF_PATH,
		SECURITY_EMAIL
	} from '#lib/data/landing.js';
</script>

<footer class="w-full bg-obsidian-canvas border-t border-hairline-border">
	<div class="max-w-7xl mx-auto px-margin lg:px-8 py-space-xl">
		<div
			class="p-4 rounded-lg bg-carbon-card border border-hairline-border mb-8 flex flex-col md:flex-row md:items-center justify-between gap-4"
		>
			<div class="flex flex-wrap items-center gap-2">
				<span class="w-2 h-2 rounded-full bg-silicon-teal shrink-0"></span>
				<span class="font-mono text-mono-sm text-light-ink font-semibold uppercase tracking-wider">
					Baochip-1x Silicon + Dual-SoC Wireless BLE
				</span>
				<span class="text-slate-body font-mono text-mono-sm">
					— Native OpenSSH IPC, HMBL-HID USB-C, Chrome WebHID / Web Bluetooth &amp; WASM enclave at
					<a href={APP_URL} target="_blank" rel="noopener noreferrer" class="text-silicon-teal hover:underline">app.humbled.ideomind.org</a>.
				</span>
			</div>
			<div class="font-mono text-mono-sm text-signal-gold shrink-0">
				SILICON://BAOCHIP-1X-DABAO
			</div>
		</div>

		<div class="flex flex-col md:flex-row items-start md:items-center justify-between gap-6 mb-8">
			<div class="space-y-1.5">
				<div class="flex items-center gap-3">
					<a href="/" aria-label="Humbled landing page" class="hover:opacity-90 transition-opacity">
						<HumbledLogo class="h-6 w-auto text-light-ink" />
					</a>
					<span class="font-mono text-[11px] px-2 py-0.5 rounded-xs bg-silicon-teal-tint border border-silicon-teal-dim text-silicon-teal font-semibold">
						v2 Enclave
					</span>
				</div>
				<p class="font-body-sm text-body-sm text-slate-muted">
					Humbled × Baochip · Open-source hardware-enforced OpenSSH authentication.
				</p>
			</div>

			<nav class="flex flex-wrap items-center gap-4 font-mono text-mono-sm" aria-label="Footer">
				<a
					class="text-silicon-teal font-semibold hover:underline"
					href={APP_URL}
					rel="noopener noreferrer"
					target="_blank"
				>
					app.humbled.ideomind.org
				</a>
				<a class="text-slate-body hover:text-light-ink transition-colors" href="/#demo">
					9m Demo
				</a>
				<a class="text-slate-body hover:text-light-ink transition-colors" href="/#gallery">
					Gallery
				</a>
				<a class="text-slate-body hover:text-light-ink transition-colors" href="/#audits">
					Security Audits
				</a>
				<a class="text-slate-body hover:text-light-ink transition-colors" href={PAPER_PDF_PATH} target="_blank" rel="noopener noreferrer">
					1P* Paper (PDF)
				</a>
				<a class="text-slate-body hover:text-light-ink transition-colors" href={PAPER_DOI_URL} target="_blank" rel="noopener noreferrer">
					Zenodo DOI
				</a>
				<a class="text-slate-body hover:text-light-ink transition-colors" href="/llms.txt" target="_blank" rel="noopener noreferrer">
					/llms.txt
				</a>
				<a class="text-slate-body hover:text-light-ink transition-colors" href="/privacy">
					Privacy
				</a>
				<a class="text-slate-body hover:text-light-ink transition-colors" href="/security">
					Security
				</a>
				<a
					class="text-slate-body hover:text-light-ink transition-colors"
					href={GITHUB_REPO_URL}
					rel="noopener noreferrer"
					target="_blank"
				>
					GitHub (GPLv3)
				</a>
				<a
					class="text-slate-body hover:text-light-ink transition-colors"
					href="mailto:{SECURITY_EMAIL}"
				>
					{SECURITY_EMAIL}
				</a>
			</nav>
		</div>

		<div
			class="flex flex-col md:flex-row items-start md:items-center justify-between gap-2 text-slate-muted font-mono text-mono-sm border-t border-hairline-border pt-4"
		>
			<p>© 2026 Humbled / Ideomind. Your laptop can ask. The chip decides.</p>
			<p class="text-slate-muted font-label-caps text-label-caps tracking-widest uppercase">
				PHYSICAL BAOCHIP-1X SUPPORTED · GPL-3.0 OPEN SOURCE
			</p>
		</div>
	</div>
</footer>
