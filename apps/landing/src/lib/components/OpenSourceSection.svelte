<script lang="ts">
	import { glow } from '#lib/actions/glow.js';
	import Icon from '#lib/components/Icon.svelte';
	import { GITHUB_REPO_URL } from '#lib/data/landing.js';
</script>

<section id="open-source" class="w-full bg-surface py-space-xl lg:py-24 border-b border-outline-variant/30">
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop">
		<div class="grid grid-cols-1 lg:grid-cols-12 gap-space-lg lg:gap-gutter-desktop items-center">
			<div class="lg:col-span-6">
				<div class="font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-2">
					OPEN SILICON • OPEN FIRMWARE
				</div>
				<h2
					class="font-headline-lg text-headline-lg text-on-surface font-semibold tracking-tight mb-space-md"
				>
					We sell the chip. You own the stack.
				</h2>
				<p class="font-body-lg text-body-lg text-on-surface-variant mb-space-sm">
					Like Linux for the kernel. Like Dabao's crossbar for the silicon.
					Humbled publishes <strong class="text-on-surface">everything</strong> under
					<strong class="text-primary">GPLv3</strong> — Rust workspace, OpenSSH agent,
					enclave signer, ESP32 bridge firmware, and test suites — so you can inspect,
					audit, fork, and build custom firmware for your own chips.
				</p>
				<p class="font-body-md text-body-md text-on-surface-variant mb-space-lg">
					Dev chips keep <strong class="text-on-surface">Slot 3 reprogrammable</strong> by
					design. Your purchased silicon is never waste — re-flash, re-provision, and
					re-purpose as your needs evolve, while production units lock Slot 3 via OTP fuses.
					Anyone deploying Humbled can fork this repo, build custom firmware images, adapt
					1P* policies, and flash their own boards — with every improvement open to the community.
				</p>

				<div class="flex flex-wrap gap-space-md text-on-surface font-mono-sm text-mono-sm">
					<div class="flex items-center gap-2">
						<Icon name="verified" class="w-[18px] h-[18px] text-primary" />
						<span>161 Rust Tests Passing</span>
					</div>
					<div class="flex items-center gap-2">
						<Icon name="verified" class="w-[18px] h-[18px] text-primary" />
						<span>Public Security Audits</span>
					</div>
					<div class="flex items-center gap-2">
						<Icon name="verified" class="w-[18px] h-[18px] text-primary" />
						<span>Baochip-1x + ESP32 Open Stack</span>
					</div>
				</div>
			</div>

			<!-- GitHub Repo Terminal Card -->
			<div class="lg:col-span-6">
				<div
					use:glow
					class="glow-card p-space-lg rounded-xl bg-surface-container-low border border-outline-variant/60 shadow-xl"
				>
					<div
						class="flex flex-wrap items-center justify-between gap-2 pb-space-md border-b border-outline-variant/40"
					>
						<div class="flex items-center gap-space-sm">
							<Icon name="terminal" class="w-6 h-6 text-primary" />
							<a
								class="font-mono-lg text-mono-lg text-on-surface font-bold hover:text-primary transition-colors"
								href={GITHUB_REPO_URL}
								rel="noopener noreferrer"
								target="_blank"
							>
								ideo-org/humbled
							</a>
						</div>
						<a
							class="inline-flex items-center gap-1.5 px-space-sm py-1 rounded bg-surface-container border border-outline-variant/40 text-on-surface hover:text-primary font-mono-sm text-mono-sm transition-colors"
							href={GITHUB_REPO_URL}
							rel="noopener noreferrer"
							target="_blank"
						>
							<span>Fork & Build</span>
							<Icon name="open_in_new" class="w-3.5 h-3.5" />
						</a>
					</div>

					<p class="font-body-sm text-body-sm text-on-surface-variant my-space-md">
						Hardware-enforced SSH authentication targeting Baochip-1x / Dabao silicon.
						Open-source Rust agent, signer enclave, ESP32 SPIFFS bridge, and CI E2E suite.
						<strong class="text-primary">Fork it, build your firmware, ship it.</strong>
					</p>

					<div
						class="p-space-md rounded bg-surface-container-lowest border border-outline-variant/40 font-mono-sm text-mono-sm space-y-2 mb-space-md overflow-x-auto"
					>
						<div class="text-on-surface-variant whitespace-nowrap">
							$ git clone https://github.com/ideo-org/humbled.git
						</div>
						<div class="text-on-surface-variant whitespace-nowrap">
							$ cd humbled && just ci
						</div>
						<div class="text-primary whitespace-nowrap">
							[PASS] cargo test --workspace: 161 passed, 0 failed
						</div>
						<div class="text-on-surface-variant whitespace-nowrap">
							$ just bao-build &amp;&amp; just bao-deploy
						</div>
						<div class="text-secondary whitespace-nowrap">
							[STATUS] Standalone Xous enclave active — HB03 KEK + USB-HID ready
						</div>
					</div>

					<div
						class="flex flex-wrap items-center justify-between gap-2 text-on-surface-variant font-mono-sm text-mono-sm pt-space-xs"
					>
						<span class="text-primary font-semibold">GPL-3.0 — Free as in Freedom</span>
						<span>Workspace v1.2.0 / v2 Enclave</span>
					</div>
				</div>
			</div>
		</div>
	</div>
</section>
