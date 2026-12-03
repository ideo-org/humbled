<script lang="ts">
	import { glow } from '#lib/actions/glow.js';
	import Icon from '#lib/components/Icon.svelte';
	import { APP_URL, PRICING_TIERS } from '#lib/data/landing.js';

	interface Props {
		onSelectTier?: (tierHint: string) => void;
	}

	let { onSelectTier }: Props = $props();
</script>

<section id="pricing" class="w-full bg-surface py-space-xl lg:py-24 border-b border-outline-variant/30 relative">
	<div id="enterprise" class="max-w-7xl mx-auto px-margin lg:px-margin-desktop">
		<div class="flex flex-col lg:flex-row lg:items-end justify-between gap-6 mb-space-xl">
			<div class="max-w-3xl">
				<div
					class="inline-flex items-center gap-2 px-3 py-1 rounded-full border border-primary/40 bg-primary/10 font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-3"
				>
					<span class="w-1.5 h-1.5 rounded-full bg-primary animate-pulse"></span>
					<span>ENTERPRISES &amp; PILOT TEAMS</span>
				</div>
				<h2 class="font-headline-lg text-headline-lg text-on-surface font-semibold tracking-tight">
					Deploy Humbled across your engineering organization.
				</h2>
				<p class="font-body-lg text-body-lg text-on-surface-variant mt-2">
					Evaluate our GPLv3 Rust stack &amp; browser WASM sandbox at
					<a
						href={APP_URL}
						target="_blank"
						rel="noopener noreferrer"
						class="text-primary underline decoration-primary/40 hover:decoration-primary font-mono-sm"
					>
						app.humbled.ideomind.org
					</a>, or partner with us for volume Baochip-1x / Dabao silicon and custom enterprise firmware.
				</p>
			</div>

			<a
				href="#request-access"
				onclick={() => onSelectTier?.('Enterprise / Contact Sales')}
				class="inline-flex items-center justify-center gap-2 px-5 py-2.5 rounded-lg border border-primary/50 bg-primary/15 hover:bg-primary/25 text-primary font-mono-sm text-mono-md font-semibold transition-all shrink-0 shadow-[0_0_20px_rgba(34,229,139,0.16)]"
			>
				<Icon name="verified_user" class="w-4 h-4" />
				<span>Talk to Enterprise Sales →</span>
			</a>
		</div>

		<div class="grid grid-cols-1 md:grid-cols-3 gap-space-md lg:gap-gutter-desktop">
			{#each PRICING_TIERS as tier (tier.id)}
				{@const isEnterprise = tier.id === 'enterprise'}
				<div
					use:glow
					class="glow-card p-space-lg rounded-xl flex flex-col justify-between transition-all relative {tier.featured
						? 'bg-surface-container border-2 border-primary/55 shadow-[0_0_30px_rgba(34,229,139,0.14)]'
						: isEnterprise
							? 'bg-surface-container-low border-2 border-primary/45 shadow-[0_0_26px_rgba(34,229,139,0.1)] hover:border-primary'
							: 'bg-surface-container-lowest border border-outline-variant/60 hover:border-primary/40'}"
				>
					{#if tier.featured}
						<div
							class="absolute -top-3 right-6 px-2.5 py-0.5 rounded bg-primary-container text-on-primary-container font-mono-sm text-[10px] font-bold uppercase tracking-wider"
						>
							RECOMMENDED
						</div>
					{:else if isEnterprise}
						<div
							class="absolute -top-3 right-6 px-2.5 py-0.5 rounded bg-surface-container-highest text-primary border border-primary/50 font-mono-sm text-[10px] font-bold uppercase tracking-wider"
						>
							ENTERPRISE READY
						</div>
					{/if}

					<div>
						<div class="flex justify-between items-center mb-space-sm">
							<span class="font-mono-sm text-mono-sm uppercase tracking-wider font-semibold text-primary">
								{tier.tierLabel}
							</span>
							<span
								class="px-2 py-0.5 rounded font-mono-sm text-[10px] font-semibold {tier.featured || isEnterprise
									? 'bg-primary/15 text-primary border border-primary/35'
									: 'bg-surface-container border border-outline-variant/40 text-primary'}"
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
						class="w-full inline-flex items-center justify-center py-2.5 rounded-lg font-headline-sm text-body-md transition-all {tier.featured
							? 'bg-primary-container text-on-primary-container hover:bg-primary font-semibold shadow-[0_0_16px_rgba(34,229,139,0.3)]'
							: isEnterprise
								? 'bg-primary/15 hover:bg-primary-container text-primary hover:text-on-primary-container font-semibold border border-primary/50'
								: 'bg-surface-container hover:bg-primary-container hover:text-on-primary-container text-on-surface font-medium border border-outline-variant/40'}"
					>
						{tier.ctaLabel}
					</a>
				</div>
			{/each}
		</div>
	</div>
</section>
