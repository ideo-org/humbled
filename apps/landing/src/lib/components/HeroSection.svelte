<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import { APP_URL, GITHUB_REPO_URL } from '#lib/data/landing.js';
</script>

<section
	id="top"
	class="relative w-full overflow-hidden bg-surface-container-lowest py-space-xl lg:py-24 border-b border-outline-variant/30"
>
	<!-- Subtle static radial backdrop (no WebGL / CPU animation loop) -->
	<div
		aria-hidden="true"
		class="absolute -top-48 left-1/2 -translate-x-1/2 w-[900px] h-[440px] bg-primary/8 blur-[140px] rounded-full pointer-events-none"
	></div>

	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop relative z-10">
		<div class="grid grid-cols-1 lg:grid-cols-12 gap-space-lg lg:gap-gutter-desktop items-center">
			<!-- Left Column: Product Overview & Primary Actions -->
			<div class="lg:col-span-6 flex flex-col items-start">
				<div
					class="inline-flex flex-wrap items-center gap-2 px-3 py-1 rounded-full border border-primary/35 bg-surface-container-low text-primary text-label-caps font-label-caps uppercase tracking-wider mb-space-md"
				>
					<span class="w-1.5 h-1.5 rounded-full bg-primary-container"></span>
					<span>BAOCHIP-1X / DABAO SUPPORTED</span>
					<span class="text-outline-variant">·</span>
					<span>USB-HID + BLE</span>
				</div>

				<h1
					class="font-headline-xl text-[34px] leading-[42px] sm:text-headline-xl text-on-surface tracking-tight mb-space-md font-semibold"
				>
					Your SSH keys <br />
					<span
						class="text-transparent bg-clip-text bg-gradient-to-r from-primary via-primary-container to-emerald-300"
					>
						never leave the enclave.
					</span>
				</h1>

				<p class="font-body-lg text-body-lg text-on-surface-variant max-w-xl mb-space-lg leading-relaxed">
					Humbled is an open-source hardware SSH signer for stock OpenSSH running on
					<strong class="text-on-surface font-medium">Baochip-1x / Dabao Xous silicon</strong>.
					Authorize logins over USB-C <strong class="text-on-surface font-medium">WebHID</strong>
					or wireless <strong class="text-primary font-mono-sm">Web Bluetooth</strong> at
					<a
						href={APP_URL}
						target="_blank"
						rel="noopener noreferrer"
						class="text-primary underline decoration-primary/40 hover:decoration-primary font-mono-sm"
					>
						app.humbled.ideomind.org
					</a>
					with rotated <strong class="text-on-surface font-medium">1P* + TOTP</strong> consent and
					<strong class="text-on-surface font-medium">HB03</strong> auto-unseal across reboots.
				</p>

				<!-- CTA Cluster -->
				<div class="flex flex-wrap items-center gap-3 w-full sm:w-auto mb-space-lg">
					<a
						class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-5 py-2.5 rounded-lg bg-primary-container text-on-primary-container font-headline-sm text-body-md font-semibold transition-colors hover:bg-primary shadow-[0_0_24px_rgba(34,229,139,0.28)] whitespace-nowrap"
						href={APP_URL}
						target="_blank"
						rel="noopener noreferrer"
					>
						<span>Open Web App</span>
						<Icon name="open_in_new" class="w-4 h-4" />
					</a>

					<a
						class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg border border-primary/45 bg-primary/10 hover:bg-primary/20 text-primary font-headline-sm text-body-md font-semibold transition-colors whitespace-nowrap"
						href="#request-access"
					>
						<Icon name="bolt" class="w-4 h-4" />
						<span>Request Early Access</span>
					</a>

					<a
						class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high hover:border-primary/40 text-on-surface font-headline-sm text-body-md font-medium transition-colors whitespace-nowrap"
						href={GITHUB_REPO_URL}
						rel="noopener noreferrer"
						target="_blank"
					>
						<Icon name="code" class="w-[18px] h-[18px] text-primary" />
						<span>GitHub</span>
						<span
							class="font-mono-sm text-mono-sm text-primary ml-0.5 px-1.5 py-0.5 rounded bg-surface-container-lowest border border-primary/25"
						>
							GPLv3
						</span>
					</a>
				</div>

				<!-- Core Hardware Specs -->
				<div
					class="grid grid-cols-3 gap-3 w-full max-w-lg text-on-surface-variant font-mono-sm text-mono-sm border-t border-outline-variant/40 pt-4"
				>
					<div>
						<div class="text-primary font-semibold">USB-HID &amp; BLE</div>
						<div class="text-[11px] text-outline">0x1D50:0x6197 + ESP32</div>
					</div>
					<div>
						<div class="text-primary font-semibold">HB03 KEK Vault</div>
						<div class="text-[11px] text-outline">Zero Passphrase Re-entry</div>
					</div>
					<div>
						<div class="text-primary font-semibold">Stock OpenSSH</div>
						<div class="text-[11px] text-outline">Socket &amp; Named Pipe</div>
					</div>
				</div>
			</div>

			<!-- Right Column: Real Physical Product Photograph (LCP Candidate) -->
			<div class="lg:col-span-6 w-full">
				<figure
					class="rounded-2xl bg-surface-container-low border border-outline-variant/70 shadow-2xl overflow-hidden m-0"
				>
					<div
						class="flex items-center justify-between gap-2 px-4 py-2.5 border-b border-outline-variant/50 bg-surface-container font-mono-sm text-[11px]"
					>
						<span class="text-on-surface font-semibold truncate">
							BAOCHIP-1X DABAO + ESP32-WROOM-32 BLE BRIDGE
						</span>
						<span
							class="px-2 py-0.5 rounded bg-primary/15 border border-primary/35 text-primary font-semibold shrink-0"
						>
							REAL HARDWARE
						</span>
					</div>

					<div class="relative bg-black aspect-[4/3] w-full overflow-hidden">
						<img
							src="/hardware/humbled-unit-powered.jpg"
							alt="Powered Humbled hardware security module: Crossbar Baochip-1x Dabao enclave stacked with an ESP32-WROOM-32 BLE bridge"
							width="1280"
							height="960"
							fetchpriority="high"
							loading="eager"
							class="w-full h-full object-cover"
						/>
					</div>

					<figcaption
						class="px-4 py-3 bg-surface-container-low border-t border-outline-variant/50 flex flex-wrap items-center justify-between gap-3"
					>
						<div class="font-mono-sm text-[11px] text-on-surface-variant">
							Standalone <span class="text-on-surface font-medium">humbled-enclave</span> ·
							<span class="text-primary">HMBL-HID</span> + <span class="text-primary">HB03 RRAM</span>
						</div>
						<a
							href="#gallery"
							class="inline-flex items-center gap-1 font-mono-sm text-[11px] font-semibold text-primary hover:underline shrink-0"
						>
							<span>Explore Gallery &amp; E2E Videos</span>
							<Icon name="chevron_right" class="w-3.5 h-3.5" />
						</a>
					</figcaption>
				</figure>
			</div>
		</div>
	</div>
</section>
