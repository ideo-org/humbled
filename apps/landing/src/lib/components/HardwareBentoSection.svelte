<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
</script>

<section id="silicon" class="w-full bg-obsidian-canvas py-space-xl lg:py-20 border-b border-hairline-border">
	<div class="max-w-7xl mx-auto px-margin lg:px-8 flex flex-col gap-8">
		<div class="flex flex-col md:flex-row md:items-end justify-between gap-4">
			<div class="space-y-2 max-w-3xl">
				<span class="font-mono text-mono-sm text-silicon-teal font-semibold uppercase tracking-wider">
					03 · PHYSICAL HARDWARE PROOF
				</span>
				<h2 class="font-headline-lg text-[28px] leading-[34px] lg:text-headline-lg text-light-ink font-bold tracking-tight">
					Built on Real Silicon — Not 3D Renders
				</h2>
				<p class="font-body-md text-body-md text-slate-body">
					Piggyback-stacked Crossbar Baochip-1x Dabao (bunnie v3e · CERN OHL-W-2.0) + ESP32-WROOM-32 running completely untethered off a wall USB charger with live status LEDs and dual tactile pushbuttons.
				</p>
			</div>
			<a
				href="#gallery"
				class="inline-flex items-center gap-1.5 font-mono text-mono-sm text-silicon-teal hover:underline shrink-0"
			>
				<span>Open Full 18-Item E2E Media Gallery</span>
				<Icon name="chevron_right" class="w-4 h-4" />
			</a>
		</div>

		<!-- Asymmetric 6-Tile Studio Spec Sheet Bento Grid -->
		<div class="grid grid-cols-1 md:grid-cols-3 gap-4">
			<!-- Tile 1: Tall Left 2-Row Span (Assembly Video Loop) -->
			<div class="md:row-span-2 relative bg-carbon-card border border-hairline-border rounded-lg overflow-hidden flex flex-col justify-between min-h-[380px] group">
				<span class="pointer-events-none absolute top-2.5 left-2.5 z-20 w-3 h-3 border-t border-l border-silicon-teal/70" aria-hidden="true"></span>
				<span class="pointer-events-none absolute top-2.5 right-2.5 z-20 w-3 h-3 border-t border-r border-silicon-teal/70" aria-hidden="true"></span>

				<div class="relative flex-1 bg-black overflow-hidden">
					<video
						class="w-full h-full object-cover"
						autoplay
						loop
						muted
						playsinline
						poster="/hardware/humbled-stack-angle-2.jpg"
					>
						<source src="/videos/humbled-hardware-assembly.mp4" type="video/mp4" />
					</video>
					<div class="absolute top-3 left-3 right-3 flex items-center justify-between pointer-events-none">
						<span class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs bg-obsidian-canvas/85 border border-silicon-teal-dim font-mono text-[10px] text-silicon-teal font-semibold">
							<Icon name="videocam" class="w-3 h-3" />
							<span>ASSEMBLY LOOP</span>
						</span>
						<span class="px-2 py-0.5 rounded-xs bg-obsidian-canvas/85 border border-hairline-border font-mono text-[10px] text-slate-body">
							44s
						</span>
					</div>
				</div>

				<div class="bg-obsidian-canvas px-4 py-3 border-t border-hairline-border flex items-center justify-between gap-2">
					<span class="font-mono text-[12px] text-light-ink font-medium">01 · Piggyback Stack Assembly</span>
					<span class="font-mono text-[10px] text-silicon-teal">UNEDITED</span>
				</div>
			</div>

			<!-- Tile 2: Dabao Backplate -->
			<div class="relative bg-carbon-card border border-hairline-border rounded-lg overflow-hidden flex flex-col justify-between group">
				<span class="pointer-events-none absolute top-2 left-2 z-20 w-2.5 h-2.5 border-t border-l border-slate-muted/70" aria-hidden="true"></span>
				<span class="pointer-events-none absolute top-2 right-2 z-20 w-2.5 h-2.5 border-t border-r border-slate-muted/70" aria-hidden="true"></span>
				<div class="relative aspect-[4/3] bg-black overflow-hidden">
					<img
						src="/hardware/dabao-devcon-back.jpg"
						alt="Crossbar Baochip-1x Dabao bunnie v3e CERN OHL-W-2.0 rear silkscreen mounted on ESP32 headers"
						loading="lazy"
						class="w-full h-full object-cover transition-transform duration-300 group-hover:scale-[1.03]"
					/>
					<span class="absolute top-2.5 right-2.5 px-2 py-0.5 rounded-xs bg-obsidian-canvas/85 border border-hairline-border font-mono text-[10px] text-signal-gold">
						CERN OHL-W-2.0
					</span>
				</div>
				<div class="bg-obsidian-canvas px-4 py-2.5 border-t border-hairline-border flex items-center justify-between">
					<span class="font-mono text-[12px] text-light-ink">02 · Open-Hardware Dabao v3e</span>
					<span class="font-mono text-[10px] text-slate-muted">MACRO</span>
				</div>
			</div>

			<!-- Tile 3: Live Free-Air Glowing LEDs (NEW photo!) -->
			<div class="relative bg-carbon-card border border-hairline-border rounded-lg overflow-hidden flex flex-col justify-between group">
				<span class="pointer-events-none absolute top-2 left-2 z-20 w-2.5 h-2.5 border-t border-l border-slate-muted/70" aria-hidden="true"></span>
				<span class="pointer-events-none absolute top-2 right-2 z-20 w-2.5 h-2.5 border-t border-r border-slate-muted/70" aria-hidden="true"></span>
				<div class="relative aspect-[4/3] bg-black overflow-hidden">
					<img
						src="/hardware/humbled-stack-angle-2.jpg"
						alt="Baochip-1x Dabao and ESP32 running live in free air with glowing green, blue, and red status LEDs"
						loading="lazy"
						class="w-full h-full object-cover transition-transform duration-300 group-hover:scale-[1.03]"
					/>
					<span class="absolute top-2.5 right-2.5 px-2 py-0.5 rounded-xs bg-obsidian-canvas/85 border border-silicon-teal-dim font-mono text-[10px] text-silicon-teal">
						LIVE LEDs
					</span>
				</div>
				<div class="bg-obsidian-canvas px-4 py-2.5 border-t border-hairline-border flex items-center justify-between">
					<span class="font-mono text-[12px] text-light-ink">03 · Free-Air Dual-SoC Stack</span>
					<span class="font-mono text-[10px] text-slate-muted">PB13/14</span>
				</div>
			</div>

			<!-- Tile 4: Custom Perfboard Top-Down (NEW photo!) -->
			<div class="relative bg-carbon-card border border-hairline-border rounded-lg overflow-hidden flex flex-col justify-between group">
				<span class="pointer-events-none absolute top-2 left-2 z-20 w-2.5 h-2.5 border-t border-l border-slate-muted/70" aria-hidden="true"></span>
				<span class="pointer-events-none absolute top-2 right-2 z-20 w-2.5 h-2.5 border-t border-r border-slate-muted/70" aria-hidden="true"></span>
				<div class="relative aspect-[4/3] bg-black overflow-hidden">
					<img
						src="/hardware/humbled-perfboard-proto-alt.jpg"
						alt="Top-down macro of custom perfboard carrier with dual tactile pushbuttons and stacked Baochip plus ESP32"
						loading="lazy"
						class="w-full h-full object-cover transition-transform duration-300 group-hover:scale-[1.03]"
					/>
					<span class="absolute top-2.5 right-2.5 px-2 py-0.5 rounded-xs bg-obsidian-canvas/85 border border-hairline-border font-mono text-[10px] text-slate-body">
						TACTILE GPIO
					</span>
				</div>
				<div class="bg-obsidian-canvas px-4 py-2.5 border-t border-hairline-border flex items-center justify-between">
					<span class="font-mono text-[12px] text-light-ink">04 · Perfboard + Dual Switches</span>
					<span class="font-mono text-[10px] text-slate-muted">TOP-DOWN</span>
				</div>
			</div>

			<!-- Tile 5: Untethered Wall-Powered BLE -->
			<div class="relative bg-carbon-card border border-hairline-border rounded-lg overflow-hidden flex flex-col justify-between group">
				<span class="pointer-events-none absolute top-2 left-2 z-20 w-2.5 h-2.5 border-t border-l border-slate-muted/70" aria-hidden="true"></span>
				<span class="pointer-events-none absolute top-2 right-2 z-20 w-2.5 h-2.5 border-t border-r border-slate-muted/70" aria-hidden="true"></span>
				<div class="relative aspect-[4/3] bg-black overflow-hidden">
					<img
						src="/hardware/humbled-wall-powered-ble.jpg"
						alt="Humbled Dual-SoC unit powered by wall USB adapter running untethered Web Bluetooth signing"
						loading="lazy"
						class="w-full h-full object-cover transition-transform duration-300 group-hover:scale-[1.03]"
					/>
					<span class="absolute top-2.5 right-2.5 px-2 py-0.5 rounded-xs bg-alert-orange-tint/90 border border-alert-orange-dim font-mono text-[10px] text-alert-orange">
						ZERO USB CABLE
					</span>
				</div>
				<div class="bg-obsidian-canvas px-4 py-2.5 border-t border-hairline-border flex items-center justify-between">
					<span class="font-mono text-[12px] text-light-ink">05 · Wall-Powered BLE Radio</span>
					<span class="font-mono text-[10px] text-slate-muted">HB03 BOOT</span>
				</div>
			</div>

			<!-- Tile 6: Full-Width Bottom Bring-Up Strip -->
			<div class="md:col-span-3 grid grid-cols-1 md:grid-cols-12 bg-carbon-card border border-hairline-border rounded-lg overflow-hidden">
				<div class="md:col-span-5 relative aspect-[16/9] md:aspect-auto bg-black overflow-hidden min-h-[180px]">
					<video
						class="w-full h-full object-cover"
						autoplay
						loop
						muted
						playsinline
						poster="/hardware/humbled-stack-profile.jpg"
					>
						<source src="/videos/humbled-hardware-timelapse.mp4" type="video/mp4" />
					</video>
					<span class="absolute top-2.5 left-2.5 px-2 py-0.5 rounded-xs bg-obsidian-canvas/85 border border-silicon-teal-dim font-mono text-[10px] text-silicon-teal">
						TIMELAPSE LOOP
					</span>
				</div>
				<div class="md:col-span-7 p-5 flex flex-col justify-between gap-3 bg-obsidian-canvas/70">
					<div class="space-y-2">
						<div class="flex items-center justify-between gap-2">
							<span class="font-mono text-[11px] text-signal-gold font-semibold uppercase">
								06 · LIVE BENCH TELEMETRY BRING-UP
							</span>
							<span class="font-mono text-[11px] text-slate-muted">3.3V UART2 · 1,000,000 BAUD</span>
						</div>
						<p class="font-body-md text-body-md text-slate-body">
							Powered off wall USB with zero cable to the workstation, the ESP32 GATT bridge forwards opaque HMBL frames to Baochip-1x over UART2 (`PB13`/`PB14`)—returning live enclave pings, ring-oscillator TRNG health, and the RRAM-sealed Ed25519 public key.
						</p>
					</div>
					<div class="bg-silicon-teal-tint border border-silicon-teal-dim rounded-sm px-3 py-2 font-mono text-[11px] sm:text-[12px] text-silicon-teal overflow-x-auto whitespace-nowrap">
						VERIFIED OVER BLE GATT ↔ UART2: Ping (dabao_online: true) · GetDabaoTelemetry (TRNG) · GetPublicKey (RRAM-sealed)
					</div>
				</div>
			</div>
		</div>
	</div>
</section>
