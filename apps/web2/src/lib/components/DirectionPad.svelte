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

	const directions: { dir: Direction; label: string; arrow: string; hotkey: string; bucket: string; color: string }[] = [
		{ dir: 'U', label: 'Up', arrow: '↑', hotkey: 'W / ↑', bucket: 'Champagne (Yellow)', color: 'text-amber-400' },
		{ dir: 'D', label: 'Down', arrow: '↓', hotkey: 'S / ↓', bucket: 'Emerald (Green)', color: 'text-emerald-400' },
		{ dir: 'R', label: 'Right', arrow: '→', hotkey: 'D / →', bucket: 'Cobalt (Blue)', color: 'text-sky-400' },
		{ dir: 'L', label: 'Left', arrow: '←', hotkey: 'A / ←', bucket: 'Crimson (Red)', color: 'text-red-400' },
		{ dir: 'S', label: 'Skip', arrow: '⏭', hotkey: 'X', bucket: 'Bypass', color: 'text-zinc-400' }
	];
</script>

<div class="space-y-4">
	<!-- Control Header -->
	<div class="flex items-center justify-between">
		<span class="text-[11px] uppercase tracking-[0.2em] font-mono text-zinc-400 flex items-center gap-2">
			<span class="h-1.5 w-1.5 rounded-full bg-white/40"></span>
			<span>Hardware Input Vector Pad</span>
		</span>
		<div class="text-xs font-mono">
			{#if selectedDirection}
				{@const d = directions.find((x) => x.dir === selectedDirection)}
				<span class="text-zinc-400">Target:</span>
				<span class="ml-1.5 px-2 py-0.5 rounded-md font-bold text-white bg-white/10 border border-white/20">
					{d?.label} ({selectedDirection})
				</span>
			{:else}
				<span class="text-zinc-600">Select mapped direction</span>
			{/if}
		</div>
	</div>

	<!-- Direction Selector Buttons -->
	<div class="grid grid-cols-5 gap-2 sm:gap-3" role="group" aria-label="Direction Controls">
		{#each directions as item}
			{@const isSelected = selectedDirection === item.dir}
			<button
				type="button"
				class="relative flex flex-col items-center justify-center p-3 sm:p-3.5 rounded-2xl border transition-all duration-150 cursor-pointer select-none group
				{isSelected
					? 'bg-gradient-to-b from-white/[0.12] to-white/[0.04] border-white/40 text-white shadow-[0_0_20px_rgba(255,255,255,0.1)] ring-1 ring-white/50 scale-[1.02]'
					: 'bg-[#0b0d14]/80 border-white/[0.07] text-zinc-400 hover:bg-white/[0.05] hover:border-white/20 hover:text-zinc-200'}"
				onclick={() => onSelect(item.dir)}
				aria-pressed={isSelected}
				aria-label="Direction {item.label} ({item.hotkey})"
			>
				<span class="text-xl sm:text-2xl font-bold mb-1 transition-transform group-hover:scale-110 {isSelected ? 'text-white' : item.color}">
					{item.arrow}
				</span>
				<span class="text-xs font-semibold tracking-wide text-zinc-200">{item.label}</span>
				<span class="text-[10px] font-mono text-zinc-500 mt-0.5">[{item.hotkey}]</span>

				{#if isSelected}
					<span class="absolute -top-1 -right-1 h-2.5 w-2.5 rounded-full bg-white ring-2 ring-black"></span>
				{/if}
			</button>
		{/each}
	</div>

	<!-- Primary Action Buttons -->
	<div class="flex flex-col sm:flex-row gap-3 pt-1">
		<button
			type="button"
			class="flex-1 flex items-center justify-center gap-2 py-3.5 px-6 rounded-2xl font-bold text-sm tracking-wide transition-all duration-150 cursor-pointer shadow-xl
			{canSubmit
				? 'bg-white hover:bg-zinc-200 text-black shadow-white/10 active:scale-[0.99] ring-2 ring-white/30'
				: 'bg-white/[0.03] border border-white/[0.06] text-zinc-600 cursor-not-allowed shadow-none'}"
			disabled={!canSubmit}
			onclick={onSubmit}
		>
			{#if isSubmitting}
				<svg
					class="animate-spin -ml-1 mr-2 h-4 w-4 text-black"
					xmlns="http://www.w3.org/2000/svg"
					fill="none"
					viewBox="0 0 24 24"
				>
					<circle
						class="opacity-25"
						cx="12"
						cy="12"
						r="10"
						stroke="currentColor"
						stroke-width="4"
					></circle>
					<path
						class="opacity-75"
						fill="currentColor"
						d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
					></path>
				</svg>
				<span>Verifying with Enclave...</span>
			{:else}
				<span>Authorize Cryptographic Signature</span>
				<span class="text-[11px] font-mono px-2 py-0.5 rounded bg-black/10 text-black/70 font-semibold">
					[Enter]
				</span>
			{/if}
		</button>

		<button
			type="button"
			class="sm:w-36 py-3.5 px-4 rounded-2xl border border-white/[0.08] bg-[#0c0e15]/60 hover:bg-red-950/30 hover:border-red-500/30 hover:text-red-300 text-zinc-400 text-xs font-mono font-semibold transition-all duration-150 cursor-pointer flex items-center justify-center gap-2"
			onclick={onCancel}
		>
			<span>Cancel</span>
			<span class="text-[10px] text-zinc-600">[Esc]</span>
		</button>
	</div>

	<!-- Minimalist Keyboard Guide -->
	<div class="flex items-center justify-center gap-3 text-[11px] text-zinc-500 font-mono py-1">
		<span>Select: <kbd class="px-1.5 py-0.5 rounded bg-white/[0.05] text-zinc-300 border border-white/[0.08]">W/A/S/D</kbd> or <kbd class="px-1.5 py-0.5 rounded bg-white/[0.05] text-zinc-300 border border-white/[0.08]">Arrows</kbd></span>
		<span>•</span>
		<span>Submit: <kbd class="px-1.5 py-0.5 rounded bg-white/[0.05] text-zinc-300 border border-white/[0.08]">Enter</kbd></span>
		<span>•</span>
		<span>Abort: <kbd class="px-1.5 py-0.5 rounded bg-white/[0.05] text-zinc-300 border border-white/[0.08]">Esc</kbd></span>
	</div>
</div>
