<script lang="ts">
	import { glow } from '#lib/actions/glow.js';
	import Icon from '#lib/components/Icon.svelte';
	import { PRICING_TIERS } from '#lib/data/landing.js';

	interface Props {
		onSelectTier?: (tierHint: string) => void;
	}

	let { onSelectTier }: Props = $props();
</script>

<section id="pricing" class="w-full bg-surface py-space-xl lg:py-24 border-b border-outline-variant/30">
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop">
		<div class="max-w-3xl mb-space-xl">
			<div class="font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-2">
				ACCESS &amp; ALLOCATION
			</div>
			<h2 class="font-headline-lg text-headline-lg text-on-surface font-semibold tracking-tight">
				Reserve your pilot evaluation batch.
			</h2>
			<p class="font-body-lg text-body-lg text-on-surface-variant mt-2">
				Humbled is an open-source prototype in active hardware validation. Early-access pilot
				allocations are limited and prioritized for engineering teams and contributors.
			</p>
		</div>

		<div class="grid grid-cols-1 md:grid-cols-3 gap-space-md lg:gap-gutter-desktop">
			{#each PRICING_TIERS as tier (tier.id)}
				<div
					use:glow
					class="glow-card p-space-lg rounded-xl flex flex-col justify-between transition-all relative {tier.featured
						? 'bg-surface-container border-2 border-primary/50 shadow-[0_0_30px_rgba(34,229,139,0.12)]'
						: 'bg-surface-container-lowest border border-outline-variant/60 hover:border-primary/40'}"
				>
					{#if tier.featured}
						<div
							class="absolute -top-3 right-6 px-2.5 py-0.5 rounded bg-primary-container text-on-primary-container font-mono-sm text-[10px] font-bold uppercase tracking-wider"
						>
							RECOMMENDED
						</div>
					{/if}

					<div>
						<div class="flex justify-between items-center mb-space-sm">
							<span
								class="font-mono-sm text-mono-sm uppercase tracking-wider {tier.id === 'enterprise'
									? 'text-outline'
									: 'text-primary'}"
							>
								{tier.tierLabel}
							</span>
							<span
								class="px-2 py-0.5 rounded font-mono-sm text-[10px] {tier.featured
									? 'bg-surface-container-high text-primary'
									: tier.id === 'enterprise'
										? 'bg-surface-container text-outline'
										: 'bg-surface-container border border-outline-variant/30 text-primary'}"
							>
								{tier.badge}
							</span>
						</div>

						<div class="font-headline-lg text-headline-lg text-on-surface font-bold tracking-tight mb-1">
							{tier.price}
							<span class="font-body-sm text-body-sm text-on-surface-variant font-normal">
								{tier.unit}
							</span>
						</div>

						<p class="font-body-sm text-body-sm text-on-surface-variant mb-space-lg">
							{tier.description}
						</p>

						<ul class="space-y-space-sm font-body-sm text-body-sm text-on-surface mb-space-lg">
							{#each tier.features as item (item)}
								<li class="flex items-center gap-2">
									<Icon name="check" class="w-[18px] h-[18px] text-primary shrink-0" />
									<span>{item}</span>
								</li>
							{/each}
						</ul>
					</div>

					<a
						href="#request-access"
						onclick={() => onSelectTier?.(tier.tierHint)}
						class="w-full inline-flex items-center justify-center py-2.5 rounded font-headline-sm text-body-md transition-all {tier.featured
							? 'bg-primary-container text-on-primary-container hover:bg-primary font-semibold shadow-[0_0_16px_rgba(34,229,139,0.3)]'
							: 'bg-surface-container hover:bg-primary-container hover:text-on-primary-container text-on-surface font-medium border border-outline-variant/40'}"
					>
						{tier.ctaLabel}
					</a>
				</div>
			{/each}
		</div>
	</div>
</section>
