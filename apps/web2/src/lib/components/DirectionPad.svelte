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

	const directions: { dir: Direction; label: string; arrow: string; hotkey: string }[] = [
		{ dir: 'U', label: 'Up', arrow: '↑', hotkey: 'W / ↑' },
		{ dir: 'D', label: 'Down', arrow: '↓', hotkey: 'S / ↓' },
		{ dir: 'L', label: 'Left', arrow: '←', hotkey: 'A / ←' },
		{ dir: 'R', label: 'Right', arrow: '→', hotkey: 'D / →' },
		{ dir: 'S', label: 'Skip', arrow: '⏭', hotkey: 'X' }
	];
</script>

<div class="space-y-4">
	<div class="flex items-center justify-between">
		<span class="text-xs uppercase tracking-wider font-semibold text-slate-400">
			Interactive Direction Pad
		</span>
		<span class="text-xs font-mono text-indigo-400 font-medium">
			{#if selectedDirection}
				Selected: <span class="text-white font-bold bg-indigo-600/40 px-2 py-0.5 rounded border border-indigo-500/50">{selectedDirection}</span>
			{:else}
				<span class="text-slate-500">No direction selected</span>
			{/if}
		</span>
	</div>

	<!-- Direction Selector Buttons -->
	<div class="grid grid-cols-5 gap-2 sm:gap-3" role="group" aria-label="Direction Controls">
		{#each directions as item}
			<button
				type="button"
				class="relative flex flex-col items-center justify-center p-2.5 sm:p-3 rounded-xl border transition-all duration-150 cursor-pointer select-none group
				{selectedDirection === item.dir
					? 'bg-indigo-600/30 border-indigo-500 text-white shadow-lg shadow-indigo-500/20 ring-2 ring-indigo-400/50'
					: 'bg-slate-900/60 border-slate-700/60 text-slate-300 hover:bg-slate-800/80 hover:border-slate-500 hover:text-white'}"
				onclick={() => onSelect(item.dir)}
				aria-pressed={selectedDirection === item.dir}
				aria-label="Direction {item.label} ({item.hotkey})"
			>
				<span class="text-xl sm:text-2xl font-bold mb-1 transition-transform group-hover:scale-110">
					{item.arrow}
				</span>
				<span class="text-xs font-semibold">{item.label}</span>
				<span class="text-[10px] font-mono text-slate-400 mt-0.5">[{item.hotkey}]</span>

				{#if selectedDirection === item.dir}
					<span class="absolute -top-1 -right-1 h-3 w-3 rounded-full bg-indigo-400 ring-2 ring-slate-950"></span>
				{/if}
			</button>
		{/each}
	</div>

	<!-- Action Buttons -->
	<div class="flex flex-col sm:flex-row gap-3 pt-1">
		<button
			type="button"
			class="flex-1 flex items-center justify-center gap-2 py-3 px-5 rounded-xl font-bold text-sm tracking-wide text-white transition-all duration-150 cursor-pointer shadow-lg
			{canSubmit
				? 'bg-gradient-to-r from-indigo-600 to-violet-600 hover:from-indigo-500 hover:to-violet-500 shadow-indigo-500/25 active:scale-[0.99] ring-2 ring-indigo-400/40'
				: 'bg-slate-800/60 border border-slate-700/60 text-slate-500 cursor-not-allowed shadow-none'}"
			disabled={!canSubmit}
			onclick={onSubmit}
		>
			{#if isSubmitting}
				<svg
					class="animate-spin -ml-1 mr-2 h-4 w-4 text-white"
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
				Verifying with Microkernel...
			{:else}
				<span>Authorize Signature</span>
				<span class="text-xs font-mono px-1.5 py-0.5 rounded bg-white/20 text-white font-normal">
					[Enter]
				</span>
			{/if}
		</button>

		<button
			type="button"
			class="sm:w-36 py-3 px-4 rounded-xl border border-slate-700/80 bg-slate-900/50 hover:bg-red-950/20 hover:border-red-500/40 hover:text-red-300 text-slate-400 text-sm font-semibold transition-all duration-150 cursor-pointer flex items-center justify-center gap-1.5"
			onclick={onCancel}
		>
			<span>Cancel</span>
			<span class="text-xs font-mono text-slate-500">[Esc]</span>
		</button>
	</div>

	<!-- Keyboard Shortcuts Hints Footer -->
	<div class="flex items-center justify-center gap-3 text-[11px] text-slate-400 font-mono py-1">
		<span>Navigation: <kbd class="px-1 py-0.5 rounded bg-slate-800 text-slate-300 border border-slate-700">W/A/S/D</kbd> or <kbd class="px-1 py-0.5 rounded bg-slate-800 text-slate-300 border border-slate-700">Arrows</kbd></span>
		<span>•</span>
		<span>Confirm: <kbd class="px-1 py-0.5 rounded bg-slate-800 text-slate-300 border border-slate-700">Enter / Space</kbd></span>
		<span>•</span>
		<span>Abort: <kbd class="px-1 py-0.5 rounded bg-slate-800 text-slate-300 border border-slate-700">Esc</kbd></span>
	</div>
</div>
