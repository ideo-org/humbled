<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import { DIE_BLOCKS, type DieBlockId } from '#lib/data/landing.js';

	let activeBlockId = $state<DieBlockId>('rv32');
	let activeBlock = $derived(
		DIE_BLOCKS.find((block) => block.id === activeBlockId) ?? DIE_BLOCKS[0]
	);
</script>

<section id="silicon-spec" class="w-full bg-surface py-space-xl lg:py-24 border-b border-outline-variant/30">
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop">
		<div class="max-w-3xl mb-space-xl">
			<div
				class="inline-flex items-center gap-space-xs font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-2"
			>
				<Icon name="developer_board" class="w-4 h-4" />
				<span>SILICON ARCHITECTURE · BAOCHIP-1X / DABAO</span>
			</div>
			<h2 class="font-headline-lg text-headline-lg text-on-surface font-semibold tracking-tight">
				Interactive Baochip-1x &amp; Dabao enclave architecture.
			</h2>
			<p class="font-body-lg text-body-lg text-on-surface-variant mt-2">
				Built on Crossbar’s open Baochip-1x / Dabao silicon running standalone Xous OS
				(<code class="font-mono-sm text-primary">humbled-enclave</code>), with hosted
				<code class="font-mono-sm text-primary">dabao-emu</code> &amp; BIO-sim twins for zero-hardware development.
			</p>
		</div>

		<!-- Interactive Die Blocks -->
		<div class="grid grid-cols-1 lg:grid-cols-12 gap-space-md">
			<!-- Block Selection Matrix (Left 7 Cols) -->
			<div
				class="lg:col-span-7 bg-surface-container-lowest p-space-md rounded-xl border border-outline-variant/60 die-pattern"
			>
				<div
					class="text-on-surface-variant font-mono-sm text-mono-sm mb-3 flex flex-wrap items-center justify-between gap-2 border-b border-outline-variant/40 pb-2"
				>
					<span>SUBSYSTEM TOPOLOGY // TAP TO INSPECT</span>
					<span class="text-primary font-mono-sm">
						ACTIVE REGION: <span class="text-on-surface font-bold">{activeBlock.name}</span>
					</span>
				</div>

				<div class="grid grid-cols-2 sm:grid-cols-3 gap-space-sm">
					{#each DIE_BLOCKS as block (block.id)}
						{@const isSelected = block.id === activeBlock.id}
						<button
							type="button"
							onclick={() => (activeBlockId = block.id)}
							aria-pressed={isSelected}
							class="p-space-md rounded border text-left transition-all cursor-pointer {isSelected
								? 'border-primary bg-surface-container shadow-[0_0_16px_rgba(34,229,139,0.12)]'
								: 'border-outline-variant/50 bg-surface-container-low hover:border-primary'}"
						>
							<span class="text-primary font-mono-sm text-[10px] block uppercase font-bold">
								{block.gridTag}
							</span>
							<div class="font-headline-sm text-body-md text-on-surface font-semibold mt-1">
								{block.shortName}
							</div>
							<p class="text-[11px] text-on-surface-variant mt-1">{block.summary}</p>
						</button>
					{/each}
				</div>
			</div>

			<!-- Block Detail Pane (Right 5 Cols) -->
			<div
				class="lg:col-span-5 bg-surface-container-low p-space-md rounded-xl border border-outline-variant/60 flex flex-col justify-between"
			>
				<div>
					<div
						class="flex flex-wrap items-center justify-between gap-2 pb-space-xs border-b border-outline-variant/40 mb-space-md"
					>
						<span class="font-mono-sm text-mono-sm text-primary uppercase">{activeBlock.tag}</span>
						<span class="font-mono-sm text-[11px] text-outline">{activeBlock.status}</span>
					</div>

					<h3 class="font-headline-sm text-headline-sm text-on-surface font-bold mb-space-xs">
						{activeBlock.title}
					</h3>
					<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed mb-space-md">
						{activeBlock.description}
					</p>

					<div class="space-y-space-xs font-mono-sm text-mono-sm">
						{#each activeBlock.specs as spec (spec.label)}
							<div
								class="p-2 rounded bg-surface-container-lowest border border-outline-variant/40 flex justify-between gap-2"
							>
								<span class="text-outline shrink-0">{spec.label}</span>
								<span class="text-right {spec.highlight ? 'text-primary font-bold' : 'text-on-surface'}">
									{spec.value}
								</span>
							</div>
						{/each}
					</div>
				</div>

				<div
					class="mt-space-md pt-space-xs border-t border-outline-variant/40 flex items-center justify-between text-mono-sm text-outline"
				>
					<span>Enclave: Xous Baochip-1x + dabao-emu</span>
					<span class="text-primary">Silicon Status: Supported</span>
				</div>
			</div>
		</div>
	</div>
</section>
