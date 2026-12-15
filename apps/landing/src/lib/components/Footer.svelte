<script lang="ts">
	import logo from '#lib/assets/humbled-logo.png';
	import { APP_URL, GITHUB_REPO_URL, SECURITY_EMAIL } from '#lib/data/landing.js';
</script>

<footer class="w-full bg-surface-container-lowest border-t border-outline-variant/40">
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop py-space-xl">
		<div
			class="p-space-md rounded bg-surface-container-low border border-outline-variant/40 mb-space-lg flex flex-col md:flex-row md:items-center justify-between gap-space-md"
		>
			<div class="flex items-center gap-space-sm">
				<span class="w-2 h-2 rounded-full bg-primary shrink-0"></span>
				<span class="font-mono-sm text-mono-sm text-on-surface font-medium uppercase tracking-wider">
					Baochip-1x Silicon + Wireless BLE
				</span>
				<span class="text-on-surface-variant font-mono-sm text-mono-sm">
					— Native OpenSSH IPC, HMBL-HID USB-C, Chrome WebHID / Web Bluetooth, and WASM enclave at
					<a href={APP_URL} target="_blank" rel="noopener noreferrer" class="text-primary hover:underline">app.humbled.ideomind.org</a>.
				</span>
			</div>
			<div class="font-mono-sm text-mono-sm text-on-surface-variant shrink-0">
				SILICON://BAOCHIP-1X-DABAO
			</div>
		</div>

		<div class="flex flex-col md:flex-row items-start md:items-center justify-between gap-space-lg mb-space-xl">
			<div class="space-y-space-xs">
				<div class="flex items-center gap-space-sm">
					<a href="/" aria-label="Humbled landing page" class="hover:opacity-90 transition-opacity">
						<img src={logo} alt="Humbled" class="h-6 w-auto object-contain brightness-0 invert" />
					</a>
					<span class="font-mono-sm text-mono-sm text-primary">v2 Enclave</span>
				</div>
				<p class="font-body-sm text-body-sm text-on-surface-variant">
					Open-source hardware-enforced OpenSSH authentication.
				</p>
			</div>

			<nav class="flex flex-wrap items-center gap-space-md font-mono-sm text-mono-sm" aria-label="Footer">
				<a
					class="text-primary font-semibold hover:underline"
					href={APP_URL}
					rel="noopener noreferrer"
					target="_blank"
				>
					Web App (app.humbled.ideomind.org)
				</a>
				<a class="text-on-surface-variant hover:text-primary transition-colors" href="/#gallery">
					Gallery
				</a>
				<a class="text-on-surface-variant hover:text-primary transition-colors" href="/#request-access">
					Early Access
				</a>
				<a class="text-on-surface-variant hover:text-primary transition-colors" href="/privacy">
					Privacy
				</a>
				<a class="text-on-surface-variant hover:text-primary transition-colors" href="/security">
					Security
				</a>
				<a
					class="text-on-surface-variant hover:text-primary transition-colors"
					href={GITHUB_REPO_URL}
					rel="noopener noreferrer"
					target="_blank"
				>
					GitHub
				</a>
				<a
					class="text-on-surface-variant hover:text-primary transition-colors"
					href="{GITHUB_REPO_URL}/blob/main/LICENSE"
					rel="noopener noreferrer"
					target="_blank"
				>
					Licence (GPL-3.0)
				</a>
				<a
					class="text-on-surface-variant hover:text-primary transition-colors"
					href="mailto:{SECURITY_EMAIL}"
				>
					{SECURITY_EMAIL}
				</a>
			</nav>
		</div>

		<div
			class="flex flex-col md:flex-row items-start md:items-center justify-between gap-space-sm text-on-surface-variant font-mono-sm text-mono-sm border-t border-outline-variant/30 pt-4"
		>
			<p>© 2026 Humbled / Ideomind. Your laptop can ask. The chip decides.</p>
			<p class="text-outline font-label-caps text-label-caps tracking-widest uppercase">
				PHYSICAL BAOCHIP-1X SUPPORTED · GPL-3.0 OPEN SOURCE
			</p>
		</div>
	</div>
</footer>
