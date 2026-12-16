<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
</script>

<section id="architecture" class="w-full bg-obsidian-canvas py-space-xl lg:py-20 border-b border-hairline-border">
	<div class="max-w-7xl mx-auto px-margin lg:px-8 flex flex-col gap-8">
		<div class="flex flex-col md:flex-row md:items-end justify-between gap-4">
			<div class="space-y-2 max-w-3xl">
				<span class="font-mono text-mono-sm text-silicon-teal font-semibold uppercase tracking-wider">
					02 · DUAL-SOC SPLIT-TRUST ARCHITECTURE
				</span>
				<h2 class="font-headline-lg text-[28px] leading-[34px] lg:text-headline-lg text-light-ink font-bold tracking-tight">
					Untrusted Radio. Trusted Silicon.
				</h2>
				<p class="font-body-md text-body-md text-slate-body">
					Wireless stacks have huge attack surfaces. Humbled isolates Bluetooth on a completely untrusted ESP32 co-processor bridged over 3.3V UART2—your Baochip-1x enclave never exposes private keys, counters, or signing logic to the radio.
				</p>
			</div>
			<span class="font-mono text-[11px] px-3 py-1.5 rounded-xs bg-signal-gold-tint border border-signal-gold-dim text-signal-gold shrink-0">
				INTER-SOC BOUNDARY // ZERO SHARED SECRETS
			</span>
		</div>

		<!-- Blueprint Dual-SoC Split Diagram -->
		<div class="blueprint-grid bg-carbon-card/60 border border-hairline-border rounded-lg p-5 lg:p-8">
			<div class="grid grid-cols-1 lg:grid-cols-11 gap-5 items-stretch">
				<!-- Left: Trusted Primary Security SoC (Silicon Teal) -->
				<div class="lg:col-span-5 bg-obsidian-canvas border-2 border-silicon-teal rounded-lg p-5 flex flex-col justify-between gap-5 shadow-[0_0_28px_rgba(45,212,191,0.08)]">
					<div class="flex flex-col gap-4">
						<div class="flex items-center justify-between gap-2 border-b border-hairline-border pb-3">
							<div class="flex items-center gap-2">
								<Icon name="verified_user" class="w-4 h-4 text-silicon-teal" />
								<span class="font-mono text-mono-sm text-silicon-teal font-bold">PRIMARY SECURITY SoC</span>
							</div>
							<span class="font-mono text-mono-sm text-light-ink font-semibold">Baochip-1x / Dabao</span>
						</div>

						<div class="space-y-2.5">
							<div class="bg-carbon-card border border-hairline-border rounded-sm p-3">
								<p class="font-mono text-mono-sm text-light-ink font-semibold">humbled-enclave</p>
								<p class="font-body-sm text-body-sm text-slate-muted">
									Standalone swapless Xous OS process · ~1.20 MB apps.uf2
								</p>
							</div>
							<div class="bg-carbon-card border border-hairline-border rounded-sm p-3">
								<p class="font-mono text-mono-sm text-light-ink font-semibold">RRAM Keystore + HB03 KEK</p>
								<p class="font-body-sm text-body-sm text-slate-muted">
									Slot 199 Hardware KEK auto-unseals encrypted Ed25519 + 1P* state on boot
								</p>
							</div>
							<div class="bg-carbon-card border border-hairline-border rounded-sm p-3">
								<p class="font-mono text-mono-sm text-light-ink font-semibold">Hardware Ring-Oscillator TRNG</p>
								<p class="font-body-sm text-body-sm text-slate-muted">
									NIST SP 800-90B RCT=8 / APT=32 continuous health checks + DPA chaff
								</p>
							</div>
						</div>
					</div>

					<div class="bg-silicon-teal-tint border border-silicon-teal-dim rounded-sm px-3 py-2 font-mono text-[12px] text-silicon-teal">
						PATH A · USB-C Direct (64B HMBL-HID · 0x1D50:0x6197)
					</div>
				</div>

				<!-- Center: Inter-SoC UART2 Bus -->
				<div class="lg:col-span-1 flex lg:flex-col items-center justify-center gap-2.5 py-2 text-center">
					<div class="font-mono text-[11px] text-signal-gold bg-signal-gold-tint border border-signal-gold-dim px-2.5 py-1 rounded-xs whitespace-nowrap">
						PB14 → D2
					</div>
					<div class="font-mono text-[11px] text-slate-body whitespace-nowrap">
						PB13 ← D4
					</div>
					<div class="font-mono text-[11px] text-slate-muted whitespace-nowrap">
						GND · 3.3V
					</div>
					<div class="lg:border-t border-hairline-border lg:pt-2 font-mono text-[11px] text-light-ink leading-tight">
						UART2<br />
						<span class="text-silicon-teal">1 Mbps</span>
					</div>
				</div>

				<!-- Right: Untrusted Wireless Radio SoC (Alert Orange) -->
				<div class="lg:col-span-5 bg-obsidian-canvas border-2 border-alert-orange rounded-lg p-5 flex flex-col justify-between gap-5 shadow-[0_0_28px_rgba(232,93,42,0.08)]">
					<div class="flex flex-col gap-4">
						<div class="flex items-center justify-between gap-2 border-b border-hairline-border pb-3">
							<div class="flex items-center gap-2">
								<Icon name="bluetooth" class="w-4 h-4 text-alert-orange" />
								<span class="font-mono text-mono-sm text-alert-orange font-bold">WIRELESS RADIO SoC</span>
							</div>
							<span class="font-mono text-mono-sm text-light-ink font-semibold">ESP32-WROOM-32</span>
						</div>

						<div class="bg-carbon-card border border-hairline-border rounded-sm p-3">
							<p class="font-mono text-mono-sm text-light-ink font-semibold">BLE GATT Bridge Service</p>
							<p class="font-mono text-[12px] text-slate-muted">
								Humbled-ESP32-BLE · HMBL v1 chunked framing
							</p>
						</div>

						<div class="border border-dashed border-alert-orange rounded-sm p-3.5 bg-alert-orange-tint/60 space-y-2">
							<p class="font-mono text-mono-sm text-alert-orange font-bold">ZERO-TRUST RADIO BOUNDARY</p>
							<ul class="font-body-sm text-body-sm text-slate-body space-y-1">
								<li>• Cannot read sealed Ed25519 keys or 1P* secret</li>
								<li>• Cannot forge signatures or inject payloads</li>
								<li>• Cannot bypass monotonic OWC counters or lockouts</li>
							</ul>
						</div>
					</div>

					<div class="bg-alert-orange-tint border border-alert-orange-dim rounded-sm px-3 py-2 font-mono text-[12px] text-alert-orange">
						PATH B · Untethered Web Bluetooth (app.humbled.ideomind.org)
					</div>
				</div>
			</div>
		</div>
	</div>
</section>
