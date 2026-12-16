<script lang="ts">
	import { TRUST_ITEMS } from '#lib/data/landing.js';
</script>

<section class="w-full bg-obsidian-canvas py-4 border-b border-hairline-border">
	<div class="max-w-7xl mx-auto px-margin lg:px-8">
		<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3 text-center">
			{#each TRUST_ITEMS as item (item.title)}
				{@const accentTitle =
					item.accent === 'gold'
						? 'text-signal-gold'
						: item.accent === 'orange'
							? 'text-alert-orange'
							: 'text-silicon-teal'}
				{@const accentBorder =
					item.accent === 'gold'
						? 'border-signal-gold-dim hover:border-signal-gold/60'
						: item.accent === 'orange'
							? 'border-alert-orange-dim hover:border-alert-orange/60'
							: 'border-silicon-teal-dim hover:border-silicon-teal/60'}
				{#if item.href}
					<a
						href={item.href}
						rel="noreferrer"
						target="_blank"
						class="flex flex-col items-center justify-center p-3 rounded bg-carbon-card border {accentBorder} transition-colors"
					>
						<span class="font-mono text-[11px] {accentTitle} uppercase font-bold tracking-wider">
							{item.title}
						</span>
						<span class="font-body-sm text-body-sm text-slate-body mt-0.5">
							{item.subtitle}
						</span>
					</a>
				{:else}
					<div class="flex flex-col items-center justify-center p-3 rounded bg-carbon-card border {accentBorder}">
						<span class="font-mono text-[11px] {accentTitle} uppercase font-bold tracking-wider">
							{item.title}
						</span>
						<span class="font-body-sm text-body-sm text-slate-body mt-0.5">
							{item.subtitle}
						</span>
					</div>
				{/if}
			{/each}
		</div>
	</div>
</section>
