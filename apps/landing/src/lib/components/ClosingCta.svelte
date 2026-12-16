<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import { APP_URL, GITHUB_REPO_URL } from '#lib/data/landing.js';
</script>

<section
	class="w-full die-starfield bg-obsidian-canvas py-space-xl lg:py-24 relative overflow-hidden border-t border-hairline-border"
>
	<div class="max-w-5xl mx-auto px-margin lg:px-8 relative z-10 text-center flex flex-col items-center gap-6">
		<div class="inline-flex items-center gap-3 px-4 py-2 rounded-full border border-hairline-border bg-carbon-card/90">
			<img src="/bao-logo.svg" alt="Baochip" class="h-5 w-auto" />
			<span class="font-mono text-[11px] text-slate-muted uppercase tracking-wider">
				POWERED BY CROSSBAR BAOCHIP-1X SILICON
			</span>
		</div>

		<h2
			class="font-headline-xl text-[30px] leading-[36px] sm:text-[44px] sm:leading-[50px] text-light-ink font-bold tracking-tight max-w-3xl"
		>
			You Can’t Build This on an Ordinary Microcontroller.
		</h2>

		<div class="flex flex-wrap items-center justify-center gap-2.5">
			<span class="bg-carbon-card border border-silicon-teal-dim px-3 py-1.5 rounded-sm font-mono text-mono-sm text-silicon-teal">
				MMU + Xous Isolation
			</span>
			<span class="bg-carbon-card border border-hairline-border px-3 py-1.5 rounded-sm font-mono text-mono-sm text-light-ink">
				On-Chip SRAM + RRAM (No External Bus)
			</span>
			<span class="bg-carbon-card border border-hairline-border px-3 py-1.5 rounded-sm font-mono text-mono-sm text-light-ink">
				Hardware TRNG + 4 BIO Cores
			</span>
			<span class="bg-carbon-card border border-signal-gold-dim px-3 py-1.5 rounded-sm font-mono text-mono-sm text-signal-gold">
				Open RTL to the Die (No NDA)
			</span>
		</div>

		<p class="font-mono text-mono-md text-signal-gold bg-signal-gold-tint border border-signal-gold-dim px-4 py-2 rounded-sm">
			Next Stop: Putting 1P* straight onto Crossbar Ostros E-Ink glass.
		</p>

		<div class="flex flex-wrap items-center justify-center gap-3 w-full sm:w-auto pt-1">
			<a
				class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-6 py-3 rounded-sm bg-silicon-teal text-on-primary hover:opacity-90 font-sans text-body-md font-semibold transition-opacity shadow-[0_0_24px_rgba(45,212,191,0.28)]"
				href={APP_URL}
				target="_blank"
				rel="noopener noreferrer"
			>
				<span>Launch Web App</span>
				<Icon name="open_in_new" class="w-4 h-4" />
			</a>
			<a
				class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-6 py-3 rounded-sm border border-signal-gold-dim bg-signal-gold-tint hover:bg-signal-gold/15 text-signal-gold font-sans text-body-md font-semibold transition-colors"
				href="#request-access"
			>
				<Icon name="bolt" class="w-4 h-4" />
				<span>Request Early Access</span>
			</a>
			<a
				class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-6 py-3 rounded-sm border border-hairline-border bg-carbon-card hover:bg-carbon-elevated text-light-ink font-sans text-body-md font-medium transition-colors"
				href={GITHUB_REPO_URL}
				rel="noopener noreferrer"
				target="_blank"
			>
				<Icon name="code" class="w-4 h-4 text-silicon-teal" />
				<span>Star on GitHub</span>
			</a>
		</div>
	</div>
</section>
