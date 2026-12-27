<script lang="ts">
	import AppIcon from '#lib/components/AppIcon.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import WindowFrame from '#lib/components/WindowFrame.svelte';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
</script>

<svelte:head>
	<title>Humbled — Mission.app (The Silicon Boundary)</title>
</svelte:head>

<WindowFrame title="Mission.app" subtitle="Episode I* · The Silicon Boundary" badge="MANIFESTO">
	<div class="w-full space-y-6">
		<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-outline-variant/40 pb-5">
			<div class="flex items-start gap-3.5">
				<AppIcon kind="mission" size="lg" active={true} />
				<div class="space-y-1">
					<span class="text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
						Episode I* · Why Humbled Exists
					</span>
					<h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-on-surface">
						Your laptop can ask. The chip decides.
					</h2>
					<p class="text-xs sm:text-sm text-on-surface-variant max-w-2xl">
						Moving SSH private keys off compromised workstations into open Baochip-1x Dabao silicon with zero-knowledge 1P* authentication.
					</p>
				</div>
			</div>

			<button
				type="button"
				onclick={() => desktopStore.openStory()}
				class="px-4 py-2.5 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold inline-flex items-center gap-2 cursor-pointer transition-colors whitespace-nowrap self-start sm:self-auto shrink-0"
			>
				<span>▶ Launch Star-Crawl Intro</span>
			</button>
		</div>

		<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
			<article class="rounded-2xl border border-outline-variant/60 bg-surface-container-lowest p-5 space-y-2.5">
				<div class="text-[11px] font-mono uppercase tracking-wider text-[#fcd34d]">
					01 • The Workstation Weakest Link
				</div>
				<h3 class="text-base font-bold text-on-surface">
					Stealing a key from a laptop must stop being enough.
				</h3>
				<p class="text-xs text-on-surface-variant leading-relaxed">
					High-profile breaches like CoinDCX (July 2025, ~$44M) and workstation supply-chain attacks proved the same lesson: developer laptops are compromised by poisoned dependencies, malicious repos, and fake interviews. Any SSH private key stored on disk can be silently exfiltrated or forged.
				</p>
			</article>

			<article class="rounded-2xl border border-primary/40 bg-surface-container-lowest p-5 space-y-2.5">
				<div class="text-[11px] font-mono uppercase tracking-wider text-primary">
					02 • Physical Baochip-1x Silicon Boundary
				</div>
				<h3 class="text-base font-bold text-on-surface">
					Non-exportable Ed25519 + 1P* Anti-CCTV Protocol
				</h3>
				<p class="text-xs text-on-surface-variant leading-relaxed">
					Born from Hiro's 2025 1P whitepaper and hardened into 1P*, every challenge shuffles character placement across 12 hues against an enclave-sealed user legend, renders behind a color-neutral keypad so shoulder-surfers learn nothing, and enforces monotonic silicon replay counters (OWC).
				</p>
			</article>
		</div>

		<div class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 flex flex-wrap items-center justify-between gap-4">
			<div class="space-y-1">
				<div class="text-xs font-bold text-on-surface flex items-center gap-2">
					<Icon name="verified" class="w-4 h-4 text-primary" />
					<span>Try Humbled Live (No Hardware Required)</span>
				</div>
				<p class="text-xs text-on-surface-variant">
					Boot the real Rust enclave in WebAssembly inside <strong class="text-on-surface font-mono">Sandbox.app</strong>, or read the published 1P &amp; 1P* research papers.
				</p>
			</div>

			<div class="flex flex-wrap items-center gap-2.5 font-mono text-xs">
				<a
					href="/sandbox"
					class="px-3.5 py-2 rounded-lg bg-primary/15 border border-primary/45 text-primary hover:bg-primary/25 transition-colors whitespace-nowrap"
				>
					Open Sandbox.app →
				</a>
				<a
					href="/settings/about#whitepapers"
					class="px-3.5 py-2 rounded-lg border border-outline-variant/70 bg-surface-container hover:border-primary/50 text-on-surface transition-colors whitespace-nowrap"
				>
					1P &amp; 1P* Research Papers →
				</a>
			</div>
		</div>
	</div>
</WindowFrame>
