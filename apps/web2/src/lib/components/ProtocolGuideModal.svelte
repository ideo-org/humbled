<script lang="ts">
	import { goto } from '$app/navigation';
	import { fade, fly } from 'svelte/transition';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import AppIcon from './AppIcon.svelte';
	import Icon from './Icon.svelte';

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape' && desktopStore.guideOpen) {
			desktopStore.closeGuide();
		}
	}

	async function tryWasmLab() {
		desktopStore.closeGuide();
		await deviceStore.connectWasm();
		goto('/sandbox');
	}

	function startOnboarding() {
		desktopStore.closeGuide();
		goto('/onboarding');
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if desktopStore.guideOpen}
	<div
		transition:fade={{ duration: 140 }}
		class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/75 backdrop-blur-md"
		role="dialog"
		aria-modal="true"
		aria-label="1P* Protocol Quick-Look Guide"
	>
		<button
			type="button"
			aria-label="Close guide backdrop"
			class="fixed inset-0 cursor-default"
			onclick={() => desktopStore.closeGuide()}
		></button>

		<div
			in:fly={{ y: 12, duration: 200 }}
			class="relative z-10 w-full max-w-2xl rounded-2xl border border-outline-variant/80 bg-surface-container-low shadow-2xl overflow-hidden"
		>
			<!-- macOS Quick-Look Header -->
			<div class="bg-surface-container-lowest border-b border-outline-variant/60 px-4 py-2.5 flex items-center justify-between">
				<div class="flex items-center gap-2">
					<button
						type="button"
						onclick={() => desktopStore.closeGuide()}
						aria-label="Close guide"
						class="w-3 h-3 rounded-full bg-[#ff5f57] hover:brightness-110 cursor-pointer border border-black/20"
					></button>
					<span class="w-3 h-3 rounded-full bg-[#febc2e]/40 border border-black/15"></span>
					<span class="w-3 h-3 rounded-full bg-[#28c840]/40 border border-black/15"></span>
				</div>
				<span class="text-xs font-semibold text-on-surface">Quick Look — What is Humbled &amp; 1P*?</span>
				<span class="text-[10px] font-mono text-primary uppercase tracking-wider">1P* Protocol</span>
			</div>

			<div class="p-6 space-y-5 max-h-[82vh] overflow-y-auto">
				<div class="flex items-start gap-4">
					<AppIcon kind="overview" size="lg" active />
					<div class="space-y-1">
						<h2 class="text-lg font-bold text-on-surface tracking-tight">
							Your laptop can ask. The chip decides.
						</h2>
						<p class="text-xs sm:text-sm text-on-surface-variant leading-relaxed">
							Humbled keeps your SSH private key inside isolated <strong class="text-on-surface">Baochip Dabao</strong> silicon. This browser app never holds keys or reusable tokens — it only renders the <strong class="text-primary font-mono">1P*</strong> challenge and relays hardware signatures.
						</p>
					</div>
				</div>

				<!-- 3-Step Visual Explainer -->
				<div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
					<div class="p-4 rounded-xl bg-surface-container border border-outline-variant/60 space-y-2">
						<div class="flex items-center justify-between">
							<span class="text-[10px] font-mono uppercase tracking-wider text-primary">01 · TRNG Legend</span>
							<span class="text-xs font-mono text-on-surface-variant">◆ ▲ ● ■</span>
						</div>
						<h3 class="text-xs font-bold text-on-surface">Buckets Scramble Every Round</h3>
						<p class="text-[11px] text-on-surface-variant leading-relaxed">
							Each round maps 4 colorblind-safe shapes &amp; character buckets to <span class="font-mono text-on-surface">U / D / L / R</span> using hardware TRNG.
						</p>
					</div>

					<div class="p-4 rounded-xl bg-surface-container border border-outline-variant/60 space-y-2">
						<div class="flex items-center justify-between">
							<span class="text-[10px] font-mono uppercase tracking-wider text-primary">02 · Anti-CCTV</span>
							<Icon name="lock" class="w-3.5 h-3.5 text-primary" />
						</div>
						<h3 class="text-xs font-bold text-on-surface">Color-Neutral Keypad</h3>
						<p class="text-[11px] text-on-surface-variant leading-relaxed">
							You tap <span class="font-mono text-on-surface">W A S D</span> or <span class="font-mono text-on-surface">Skip [X]</span> on a monochrome pad. Even a camera watching your screen &amp; fingers learns zero secrets.
						</p>
					</div>

					<div class="p-4 rounded-xl bg-surface-container border border-outline-variant/60 space-y-2">
						<div class="flex items-center justify-between">
							<span class="text-[10px] font-mono uppercase tracking-wider text-primary">03 · 1P* Upgrade</span>
							<Icon name="verified" class="w-3.5 h-3.5 text-primary" />
						</div>
						<h3 class="text-xs font-bold text-on-surface">Cyclic + Decoy Rounds</h3>
						<p class="text-[11px] text-on-surface-variant leading-relaxed">
							1P* upgrades classic 1P with UTF-8/Emoji secrets, decoy <span class="font-mono text-on-surface">Skip</span> rounds to hide length, and 60s single-use nonces.
						</p>
					</div>
				</div>

				<!-- No-Hardware Try It Banner -->
				<div class="p-4 rounded-xl bg-primary/10 border border-primary/35 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
					<div class="space-y-0.5">
						<div class="text-xs font-bold text-on-surface">No hardware chip on your desk right now?</div>
						<div class="text-[11px] text-on-surface-variant">
							Boot the real Rust enclave compiled to WebAssembly directly in your browser.
						</div>
					</div>
					<div class="flex items-center gap-2 shrink-0">
						<button
							type="button"
							onclick={tryWasmLab}
							class="px-3.5 py-2 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold cursor-pointer transition-colors"
						>
							Launch WASM Lab →
						</button>
						<button
							type="button"
							onclick={startOnboarding}
							class="px-3 py-2 rounded-lg border border-outline-variant bg-surface-container hover:bg-surface-container-high text-on-surface font-mono text-xs cursor-pointer transition-colors"
						>
							Try Onboarding
						</button>
					</div>
				</div>
			</div>
		</div>
	</div>
{/if}
