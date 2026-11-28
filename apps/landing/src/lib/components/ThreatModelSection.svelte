<script lang="ts">
	import { glow } from '#lib/actions/glow.js';
	import Icon from '#lib/components/Icon.svelte';
	import { THREAT_CARDS } from '#lib/data/landing.js';
</script>

<section id="problem" class="w-full bg-surface py-space-xl lg:py-24 border-b border-outline-variant/30">
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop">
		<div class="max-w-3xl mb-space-xl">
			<div
				class="inline-flex items-center gap-space-xs font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-2"
			>
				<Icon name="warning" class="w-4 h-4" />
				<span>THREAT MODEL // HOST COMPROMISE</span>
			</div>
			<h2 class="font-headline-lg text-headline-lg text-on-surface font-semibold tracking-tight">
				The fundamental flaw in software SSH keys.
			</h2>
			<p class="font-body-lg text-body-lg text-on-surface-variant mt-2">
				Laptops are noisy, untrusted hosts. Operating system kernels, third-party package managers,
				and developer shims make file-based keys vulnerable to passive exfiltration.
			</p>
		</div>

		<div class="grid grid-cols-1 md:grid-cols-3 gap-space-md lg:gap-gutter-desktop">
			{#each THREAT_CARDS as card (card.indexLabel)}
				<div
					use:glow
					class="glow-card p-space-lg rounded-xl bg-surface-container-lowest border border-outline-variant/60 flex flex-col justify-between hover:border-primary/40 group"
				>
					<div>
						<div
							class="w-10 h-10 rounded bg-surface-container flex items-center justify-center text-error mb-space-md group-hover:scale-105 transition-transform border border-error/20"
						>
							<Icon name={card.icon} class="w-[22px] h-[22px]" />
						</div>
						<div class="font-mono-sm text-mono-sm text-outline uppercase tracking-wider mb-1">
							{card.indexLabel}
						</div>
						<h3 class="font-headline-sm text-headline-sm text-on-surface font-medium mb-space-xs">
							{card.title}
						</h3>
						<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
							{card.descriptionBeforeCode}{#if card.codeToken}<code
									class="font-mono-sm text-mono-sm {card.codeAccentClass} bg-surface-container px-1 py-0.5 rounded"
									>{card.codeToken}</code
								>{/if}{card.descriptionAfterCode}
						</p>
					</div>

					<div
						class="mt-space-lg pt-space-sm border-t border-outline-variant/40 font-mono-sm text-mono-sm text-primary flex items-center gap-2"
					>
						<Icon name="verified" class="w-4 h-4 shrink-0" />
						<span>{card.mitigation}</span>
					</div>
				</div>
			{/each}
		</div>
	</div>
</section>
