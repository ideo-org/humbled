<script lang="ts">
	import { glow } from '#lib/actions/glow.js';
	import Icon from '#lib/components/Icon.svelte';
	import { APP_URL, GITHUB_REPO_URL } from '#lib/data/landing.js';
</script>

<section id="enterprise" class="w-full bg-carbon-card/25 py-space-xl lg:py-20 border-b border-hairline-border">
	<div class="max-w-7xl mx-auto px-margin lg:px-8 flex flex-col gap-10">
		<!-- Section Header -->
		<div class="flex flex-col md:flex-row md:items-end justify-between gap-4">
			<div class="space-y-2 max-w-3xl">
				<span class="font-mono text-mono-sm text-silicon-teal font-semibold uppercase tracking-wider">
					06 · FIRST-OF-ITS-KIND OPEN SILICON ADVANTAGE
				</span>
				<h2 class="font-headline-lg text-[28px] leading-[34px] lg:text-headline-lg text-light-ink font-bold tracking-tight">
					Other Tokens Lock Policy. We Open the Enclave.
				</h2>
				<p class="font-body-md text-body-md text-slate-body">
					Dev chips retain reprogrammable Boot Slot 3 by design so hardware never turns into locked e-waste, while production deployments revoke Slot 3 in OTP eFuses.
				</p>
			</div>
		</div>

		<!-- Closed vs Humbled + Baochip Comparison -->
		<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
			<div class="bg-carbon-card border border-hairline-border rounded-lg p-5 flex flex-col gap-2">
				<span class="font-mono text-mono-sm text-slate-muted uppercase font-semibold">
					CLOSED SECURITY TOKENS
				</span>
				<p class="font-body-md text-body-md text-slate-body">
					Opaque binary firmware you have to take on faith, fixed lockouts, vendor-only policy rules, and dead hardware turned into e-waste.
				</p>
			</div>
			<div class="bg-silicon-teal-tint border border-silicon-teal rounded-lg p-5 flex flex-col gap-2">
				<span class="font-mono text-mono-sm text-silicon-teal uppercase font-bold">
					HUMBLED + BAOCHIP-1X
				</span>
				<p class="font-body-md text-body-md text-light-ink">
					Open RTL + Xous OS + reprogrammable Slot 3 + GPLv3 —
					<strong class="text-silicon-teal">“We sell the hardware. You own the stack.”</strong>
				</p>
			</div>
		</div>

		<!-- 3 Enterprise Capability Cards -->
		<div class="grid grid-cols-1 md:grid-cols-3 gap-4 items-stretch">
			<article use:glow class="glow-card bg-carbon-card border border-hairline-border rounded-lg p-5 flex flex-col gap-2">
				<span class="font-mono text-[10px] text-silicon-teal uppercase font-semibold">CUSTOM SILICON POLICY</span>
				<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">
					Custom On-Chip Anti-Bruteforce Logic
				</h3>
				<p class="font-body-sm text-body-sm text-slate-body">
					Compile org-specific rules directly inside silicon—such as blacklisting public keys after repeated failed requests.
				</p>
			</article>
			<article use:glow class="glow-card bg-carbon-card border border-hairline-border rounded-lg p-5 flex flex-col gap-2">
				<span class="font-mono text-[10px] text-signal-gold uppercase font-semibold">TREASURY &amp; INFRASTRUCTURE</span>
				<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">
					Safeguard Infra, Customer Data &amp; Treasury
				</h3>
				<p class="font-body-sm text-body-sm text-slate-body">
					Hardware-enforced velocity caps, burst limits, and tamper zeroization protect high-value SSH bastions and signing keys.
				</p>
			</article>
			<article use:glow class="glow-card bg-carbon-card border border-hairline-border rounded-lg p-5 flex flex-col gap-2">
				<span class="font-mono text-[10px] text-alert-orange uppercase font-semibold">EXTENSIBLE ROADMAP</span>
				<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">
					Roadmap: Passkeys &amp; FIDO2
				</h3>
				<p class="font-body-sm text-body-sm text-slate-body">
					Extending the exact same HMBL-HID + RRAM Keystore enclave to WebAuthn Passkeys and FIDO2 workflows.
				</p>
			</article>
		</div>

		<!-- Open-Source Repo Card + Try in 30 Seconds Cards -->
		<div id="open-source" class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-stretch">
			<!-- Left 6 Cols: GitHub Repo Terminal -->
			<div
				use:glow
				class="lg:col-span-6 glow-card p-5 rounded-lg bg-carbon-card border border-hairline-border flex flex-col justify-between gap-4"
			>
				<div>
					<div class="flex flex-wrap items-center justify-between gap-2 pb-3 border-b border-hairline-border">
						<div class="flex items-center gap-2">
							<Icon name="terminal" class="w-5 h-5 text-silicon-teal" />
							<a
								class="font-mono text-mono-lg text-light-ink font-bold hover:text-silicon-teal transition-colors"
								href={GITHUB_REPO_URL}
								rel="noopener noreferrer"
								target="_blank"
							>
								ideo-org/humbled
							</a>
						</div>
						<a
							class="inline-flex items-center gap-1.5 px-3 py-1 rounded-xs bg-carbon-elevated border border-hairline-border text-light-ink hover:border-silicon-teal/50 hover:text-silicon-teal font-mono text-[11px] transition-colors"
							href={GITHUB_REPO_URL}
							rel="noopener noreferrer"
							target="_blank"
						>
							<span>Fork &amp; Build</span>
							<Icon name="open_in_new" class="w-3.5 h-3.5" />
						</a>
					</div>

					<p class="font-body-sm text-body-sm text-slate-body my-3">
						Full Rust workspace, Xous <code class="font-mono text-silicon-teal">humbled-enclave</code>, ESP32 BLE bridge, WebAssembly enclave, and <code class="font-mono text-signal-gold">dabao-emu</code> CI blueprint under <strong class="text-silicon-teal">GPLv3</strong>.
					</p>

					<div class="p-3.5 rounded-sm bg-obsidian-canvas border border-hairline-border font-mono text-[12px] space-y-1.5 overflow-x-auto">
						<div class="text-slate-body whitespace-nowrap">$ git clone https://github.com/ideo-org/humbled.git</div>
						<div class="text-slate-body whitespace-nowrap">$ cd humbled &amp;&amp; just ci</div>
						<div class="text-silicon-teal whitespace-nowrap">[PASS] cargo test --workspace: 161 passed, 0 failed</div>
						<div class="text-slate-body whitespace-nowrap">$ just bao-build &amp;&amp; just bao-deploy</div>
						<div class="text-signal-gold whitespace-nowrap">[STATUS] Standalone Xous enclave active — HB03 + HID ready</div>
					</div>
				</div>

				<div class="flex flex-wrap items-center justify-between gap-2 font-mono text-[11px] text-slate-muted pt-1">
					<span class="text-silicon-teal font-semibold">GPL-3.0 — Free as in Freedom</span>
					<span>Workspace v1.2.0 / v2 Enclave</span>
				</div>
			</div>

			<!-- Right 6 Cols: Try It in 30 Seconds Stack -->
			<div class="lg:col-span-6 flex flex-col justify-between gap-3">
				<a
					href={APP_URL}
					target="_blank"
					rel="noopener noreferrer"
					class="bg-carbon-card border border-hairline-border hover:border-silicon-teal rounded-lg p-4 flex items-center justify-between gap-4 transition-colors group"
				>
					<div class="space-y-1">
						<span class="font-mono text-[11px] text-silicon-teal font-semibold">01 · INSTANT (NO BOARD NEEDED)</span>
						<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">Browser Rust WASM Sandbox</h3>
						<p class="font-body-sm text-body-sm text-slate-body">
							Test full onboarding, CVD palette auditing &amp; 1P* in 30 seconds at app.humbled.ideomind.org.
						</p>
					</div>
					<span class="font-mono text-mono-sm text-silicon-teal shrink-0 group-hover:translate-x-0.5 transition-transform">
						Launch →
					</span>
				</a>

				<a
					href={APP_URL}
					target="_blank"
					rel="noopener noreferrer"
					class="bg-carbon-card border border-hairline-border hover:border-silicon-teal rounded-lg p-4 flex items-center justify-between gap-4 transition-colors group"
				>
					<div class="space-y-1">
						<span class="font-mono text-[11px] text-signal-gold font-semibold">02 · USB-C DIRECT</span>
						<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">Chrome WebHID Direct</h3>
						<p class="font-body-sm text-body-sm text-slate-body">
							Pair physical Dabao <code class="font-mono text-light-ink">0x1D50:0x6197</code> straight in Chromium—zero local daemon needed for onboarding.
						</p>
					</div>
					<span class="font-mono text-mono-sm text-signal-gold shrink-0 group-hover:translate-x-0.5 transition-transform">
						Connect →
					</span>
				</a>

				<a
					href={APP_URL}
					target="_blank"
					rel="noopener noreferrer"
					class="bg-carbon-card border border-hairline-border hover:border-alert-orange rounded-lg p-4 flex items-center justify-between gap-4 transition-colors group"
				>
					<div class="space-y-1">
						<span class="font-mono text-[11px] text-alert-orange font-semibold">03 · UNTETHERED WIRELESS</span>
						<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">Wireless Web Bluetooth</h3>
						<p class="font-body-sm text-body-sm text-slate-body">
							Connect untethered over BLE GATT to <code class="font-mono text-light-ink">Humbled-ESP32-BLE</code> or local BLE Sim.
						</p>
					</div>
					<span class="font-mono text-mono-sm text-alert-orange shrink-0 group-hover:translate-x-0.5 transition-transform">
						Pair BLE →
					</span>
				</a>
			</div>
		</div>

		<!-- Compact Developer Strip -->
		<div class="bg-carbon-card border border-hairline-border rounded-lg px-4 py-3 flex flex-wrap items-center justify-between gap-3">
			<div class="flex flex-wrap items-center gap-2 font-mono text-[11px] text-slate-body">
				<span class="bg-obsidian-canvas border border-hairline-border px-2.5 py-1 rounded-xs">HMBL-HID v1</span>
				<span class="bg-obsidian-canvas border border-hairline-border px-2.5 py-1 rounded-xs">HMBLB001 RRAM Store</span>
				<span class="bg-obsidian-canvas border border-hairline-border px-2.5 py-1 rounded-xs">dabao-emu TCP CI Bridge</span>
				<a href="/llms.txt" target="_blank" rel="noopener noreferrer" class="bg-obsidian-canvas border border-hairline-border hover:border-silicon-teal/50 px-2.5 py-1 rounded-xs text-silicon-teal">
					/llms.txt for AI agents
				</a>
			</div>
			<code class="font-mono text-[12px] text-silicon-teal">just bao-build · just bao-deploy</code>
		</div>
	</div>
</section>
