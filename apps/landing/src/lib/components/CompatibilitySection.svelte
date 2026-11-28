<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import { COMPATIBILITY_ROWS } from '#lib/data/landing.js';
</script>

<section class="w-full bg-surface-container-lowest py-space-xl lg:py-24 border-b border-outline-variant/30">
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop">
		<div class="max-w-3xl mb-space-xl">
			<div class="font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-2">
				SYSTEM SUPPORT
			</div>
			<h2 class="font-headline-lg text-headline-lg text-on-surface font-semibold tracking-tight">
				Drop-in operating system &amp; tooling support.
			</h2>
			<p class="font-body-lg text-body-lg text-on-surface-variant mt-2">
				Status labels reflect verified CI support in the repository alongside active hardware
				bring-up and planned integrations.
			</p>
		</div>

		<div class="overflow-x-auto">
			<div
				class="w-full bg-surface-container-low rounded-xl overflow-hidden min-w-[640px] border border-outline-variant/50"
			>
				<div
					class="grid grid-cols-12 bg-surface-container px-space-md py-space-sm text-on-surface-variant font-mono-sm text-mono-sm font-semibold uppercase border-b border-outline-variant/40"
				>
					<div class="col-span-4">Environment / Platform</div>
					<div class="col-span-5">Mechanism</div>
					<div class="col-span-3 text-right">Status</div>
				</div>

				{#each COMPATIBILITY_ROWS as row, index (row.platform)}
					<div
						class="grid grid-cols-12 px-space-md py-space-md items-center hover:bg-surface-container transition-colors {index <
						COMPATIBILITY_ROWS.length - 1
							? 'border-b border-outline-variant/30'
							: ''}"
					>
						<div class="col-span-4 flex items-center gap-space-sm">
							<Icon
								name={row.icon}
								class="w-5 h-5 shrink-0 {row.iconTone === 'primary' ? 'text-primary' : 'text-outline'}"
							/>
							<div>
								<span class="font-headline-sm text-body-md text-on-surface font-medium block">
									{row.platform}
								</span>
								<span class="font-body-sm text-body-sm text-on-surface-variant">
									{row.sublabel}
								</span>
							</div>
						</div>

						<div class="col-span-5 font-mono-sm text-mono-sm text-secondary pr-3">
							{row.mechanism}
						</div>

						<div class="col-span-3 text-right">
							{#if row.status === 'Supported'}
								<span
									class="inline-flex items-center gap-1.5 px-2 py-0.5 rounded bg-surface-container text-primary font-mono-sm text-mono-sm border border-primary/20"
								>
									<span class="w-1.5 h-1.5 rounded-full bg-primary-container"></span>
									{row.status}
								</span>
							{:else if row.status === 'In progress'}
								<span
									class="inline-flex items-center gap-1.5 px-2 py-0.5 rounded bg-surface-container text-secondary font-mono-sm text-mono-sm border border-outline-variant/40"
								>
									<span class="w-1.5 h-1.5 rounded-full bg-secondary-container"></span>
									{row.status}
								</span>
							{:else}
								<span
									class="inline-flex items-center gap-1.5 px-2 py-0.5 rounded bg-surface-container text-outline font-mono-sm text-mono-sm border border-outline-variant/20"
								>
									{row.status}
								</span>
							{/if}
						</div>
					</div>
				{/each}
			</div>
		</div>
	</div>
</section>
