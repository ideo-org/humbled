<script lang="ts">
	import logo from '#lib/assets/humbled-logo.png';
	import { GITHUB_REPO_URL, SECURITY_EMAIL } from '#lib/data/landing.js';
</script>

<footer class="w-full bg-surface-container-lowest border-t border-outline-variant/40">
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop py-space-xl">
		<div
			class="p-space-md rounded bg-surface-container-low border border-outline-variant/40 mb-space-lg flex flex-col md:flex-row md:items-center justify-between gap-space-md"
		>
			<div class="flex items-center gap-space-sm">
				<span class="w-2 h-2 rounded-full bg-primary shrink-0"></span>
				<span class="font-mono-sm text-mono-sm text-on-surface font-medium uppercase tracking-wider">
					Prototype Stage
				</span>
				<span class="text-on-surface-variant font-mono-sm text-mono-sm">
					— Simulator-tested software stack (v0.7.0); physical Baochip-1x hardware validation in
					progress.
				</span>
			</div>
			<div class="font-mono-sm text-mono-sm text-on-surface-variant shrink-0">
				TARGET://BAOCHIP-1X-DABAO
			</div>
		</div>

		<div class="flex flex-col md:flex-row items-start md:items-center justify-between gap-space-lg mb-space-xl">
			<div class="space-y-space-xs">
				<div class="flex items-center gap-space-sm">
					<img src={logo} alt="Humbled" class="h-6 w-auto object-contain brightness-0 invert" />
					<span class="font-mono-sm text-mono-sm text-on-surface-variant">v0.7.0</span>
				</div>
				<p class="font-body-sm text-body-sm text-on-surface-variant">
					Open-source enclave-enforced OpenSSH authentication.
				</p>
			</div>

			<nav class="flex flex-wrap items-center gap-space-md font-mono-sm text-mono-sm" aria-label="Footer">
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
					href="{GITHUB_REPO_URL}/blob/main/Cargo.toml"
					rel="noopener noreferrer"
					target="_blank"
				>
					Licence (Apache-2.0)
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
			<p>© 2026 Humbled / Ideomind. Keys never leave the enclave.</p>
			<p class="text-outline font-label-caps text-label-caps tracking-widest uppercase">
				SIMULATOR-TESTED // PHYSICAL HARDWARE VALIDATION IN PROGRESS
			</p>
		</div>
	</div>
</footer>
