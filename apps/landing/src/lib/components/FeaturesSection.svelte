<script lang="ts">
	import { glow } from '#lib/actions/glow.js';
	import Icon from '#lib/components/Icon.svelte';
	import { FEATURES } from '#lib/data/landing.js';
</script>

<section id="features" class="w-full bg-surface py-space-xl lg:py-24 border-b border-outline-variant/30">
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop">
		<div class="max-w-3xl mb-space-xl">
			<div class="font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-2">
				ARCHITECTURE CAPABILITIES
			</div>
			<h2 class="font-headline-lg text-headline-lg text-on-surface font-semibold tracking-tight">
				Engineered for zero host key exposure.
			</h2>
			<p class="font-body-lg text-body-lg text-on-surface-variant mt-2">
				Built in open-source Rust and SvelteKit without proprietary firmware wrappers or opaque
				key-export paths.
			</p>
		</div>

		<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-space-md lg:gap-gutter-desktop">
			{#each FEATURES as feature (feature.title)}
				<div
					use:glow
					class="glow-card p-space-lg rounded-xl bg-surface-container-lowest border border-outline-variant/60 hover:border-primary/40 transition-all flex flex-col justify-between"
				>
					<div>
						<div
							class="w-10 h-10 rounded bg-surface-container flex items-center justify-center text-primary mb-space-md border border-primary/20"
						>
							<Icon name={feature.icon} class="w-5 h-5" />
						</div>
						<h3 class="font-headline-sm text-headline-sm text-on-surface font-medium mb-space-xs">
							{feature.title}
						</h3>
						<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
							{feature.description}
						</p>
					</div>

					<div
						class="mt-space-md font-mono-sm text-mono-sm text-outline border-t border-outline-variant/30 pt-2"
					>
						{feature.footer}
					</div>
				</div>
			{/each}
		</div>
	</div>
</section>
