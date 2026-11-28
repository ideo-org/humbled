<script lang="ts">
	import { TRUST_ITEMS } from '#lib/data/landing.js';
</script>

<section class="w-full bg-surface-container-lowest py-space-md border-b border-outline-variant/30">
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop">
		<div class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-4 gap-space-md text-center">
			{#each TRUST_ITEMS as item (item.title)}
				{#if item.href}
					<a
						href={item.href}
						rel="noreferrer"
						target="_blank"
						class="flex flex-col items-center justify-center p-3 rounded bg-surface-container-low border border-outline-variant/40 hover:border-primary/40 transition-colors"
					>
						<span class="font-mono-sm text-mono-sm text-primary uppercase font-bold tracking-wider">
							{item.title}
						</span>
						<span class="font-body-sm text-body-sm text-on-surface-variant mt-0.5">
							{item.subtitle}
						</span>
					</a>
				{:else}
					<div
						class="flex flex-col items-center justify-center p-3 rounded bg-surface-container-low border border-outline-variant/40"
					>
						<span class="font-mono-sm text-mono-sm text-primary uppercase font-bold tracking-wider">
							{item.title}
						</span>
						<span class="font-body-sm text-body-sm text-on-surface-variant mt-0.5">
							{item.subtitle}
						</span>
					</div>
				{/if}
			{/each}
		</div>
	</div>
</section>
