<script lang="ts">
	import type { Direction } from '../types/protocol.js';

	interface Props {
		selectedDirection: Direction | null;
		canSubmit: boolean;
		isSubmitting: boolean;
		onSelect: (direction: Direction) => void;
		onSubmit: () => void;
		onCancel: () => void;
	}

	let { selectedDirection, canSubmit, isSubmitting, onSelect, onSubmit, onCancel }: Props = $props();

	// 1P* Surveillance Hardening: Direction buttons are strictly color-neutral so no 1:1
	// visual color-to-direction cue exists on the keypad under camera observation.
	const directions: { dir: Direction; label: string; arrow: string; hotkey: string }[] = [
		{ dir: 'U', label: 'Up', arrow: '↑', hotkey: 'W / ↑' },
		{ dir: 'D', label: 'Down', arrow: '↓', hotkey: 'S / ↓' },
		{ dir: 'R', label: 'Right', arrow: '→', hotkey: 'D / →' },
		{ dir: 'L', label: 'Left', arrow: '←', hotkey: 'A / ←' },
		{ dir: 'S', label: 'Skip', arrow: '⏭', hotkey: 'X' }
	];
</script>

<div class="space-y-4">
	<div class="flex items-center justify-between">
		<span class="text-[11px] uppercase tracking-[0.18em] font-mono text-on-surface-variant flex items-center gap-2">
			<span class="h-1.5 w-1.5 rounded-full bg-primary"></span>
			<span>Directional Input</span>
		</span>
		<div class="text-xs font-mono">
			{#if selectedDirection}
				{@const d = directions.find((x) => x.dir === selectedDirection)}
				<span class="text-outline">Selected:</span>
				<span class="ml-1.5 px-2 py-0.5 rounded font-semibold text-primary bg-primary/10 border border-primary/30">
					{d?.label} ({selectedDirection})
				</span>
			{:else}
				<span class="text-outline">Select matching round direction (or Skip if absent/unmapped hue)</span>
			{/if}
		</div>
	</div>

	<div class="grid grid-cols-3 sm:grid-cols-5 gap-2 sm:gap-3" role="group" aria-label="Direction Controls">
		{#each directions as item}
			{@const isSelected = selectedDirection === item.dir}
			<button
				type="button"
				class="relative flex flex-col items-center justify-center p-2.5 sm:p-3.5 rounded-lg border transition-all duration-150 cursor-pointer select-none group
				{isSelected
					? 'bg-primary/15 border-primary text-on-surface shadow-[0_0_18px_rgba(34,229,139,0.2)] ring-1 ring-primary/50 scale-[1.02]'
					: 'bg-surface-container-low border-outline-variant/60 text-on-surface-variant hover:bg-surface-container hover:border-primary/40 hover:text-on-surface'}"
				onclick={() => onSelect(item.dir)}
				aria-pressed={isSelected}
				aria-label="Direction {item.label} ({item.hotkey})"
			>
				<span class="text-xl sm:text-2xl font-bold mb-1 transition-transform group-hover:scale-110 {isSelected ? 'text-primary' : 'text-on-surface'}">
					{item.arrow}
				</span>
				<span class="text-xs font-semibold tracking-wide text-on-surface whitespace-nowrap">{item.label}</span>
				<span class="text-[10px] font-mono text-outline mt-0.5 whitespace-nowrap">[{item.hotkey}]</span>

				{#if isSelected}
					<span class="absolute -top-1 -right-1 h-2.5 w-2.5 rounded-full bg-primary ring-2 ring-[#0d0f0e]"></span>
				{/if}
			</button>
		{/each}
	</div>

	<div class="flex flex-col sm:flex-row gap-3 pt-1">
		<button
			type="button"
			class="flex-1 flex items-center justify-center gap-2 py-3.5 px-6 rounded-lg font-semibold text-sm tracking-wide transition-all duration-150 cursor-pointer
			{canSubmit
				? 'bg-primary-container hover:bg-primary text-on-primary-container shadow-[0_0_24px_rgba(34,229,139,0.28)] active:scale-[0.99]'
				: 'bg-surface-container border border-outline-variant/40 text-outline cursor-not-allowed'}"
			disabled={!canSubmit}
			onclick={onSubmit}
		>
			{#if isSubmitting}
				<svg
					class="animate-spin -ml-1 mr-2 h-4 w-4 text-on-primary-container"
					xmlns="http://www.w3.org/2000/svg"
					fill="none"
					viewBox="0 0 24 24"
				>
					<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
					<path
						class="opacity-75"
						fill="currentColor"
						d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
					></path>
				</svg>
				<span>Verifying with Enclave...</span>
			{:else}
				<span>Authorize Cryptographic Signature</span>
				<span
					class="text-[11px] font-mono px-2 py-0.5 rounded font-semibold {canSubmit
						? 'bg-black/15 text-on-primary-container/80'
						: 'bg-surface-container-highest text-on-surface-variant'}"
				>
					[Enter]
				</span>
			{/if}
		</button>

		<button
			type="button"
			class="sm:w-36 py-3.5 px-4 rounded-lg border border-outline-variant/60 bg-surface-container-low hover:bg-error/10 hover:border-error/40 hover:text-error text-on-surface-variant text-xs font-mono font-semibold transition-all duration-150 cursor-pointer flex items-center justify-center gap-2"
			onclick={onCancel}
		>
			<span>Cancel</span>
			<span class="text-[10px] text-outline">[Esc]</span>
		</button>
	</div>

	<div class="flex flex-wrap items-center justify-center gap-3 text-[11px] text-outline font-mono py-1">
		<span>Select: <kbd class="px-1.5 py-0.5 rounded bg-surface-container text-on-surface border border-outline-variant/50">W/A/S/D</kbd> or <kbd class="px-1.5 py-0.5 rounded bg-surface-container text-on-surface border border-outline-variant/50">Arrows</kbd></span>
		<span>•</span>
		<span>Skip: <kbd class="px-1.5 py-0.5 rounded bg-surface-container text-on-surface border border-outline-variant/50">X</kbd></span>
		<span>•</span>
		<span>Submit: <kbd class="px-1.5 py-0.5 rounded bg-surface-container text-on-surface border border-outline-variant/50">Enter</kbd></span>
		<span>•</span>
		<span>Cancel: <kbd class="px-1.5 py-0.5 rounded bg-surface-container text-on-surface border border-outline-variant/50">Esc</kbd></span>
	</div>
</div>
