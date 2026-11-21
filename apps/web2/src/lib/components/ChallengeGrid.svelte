<script lang="ts">
	import type { ColorBuckets } from '../types/protocol.js';

	interface Props {
		buckets: ColorBuckets;
		secretChar?: string | null;
	}

	let { buckets, secretChar = null }: Props = $props();

	const bucketConfigs = [
		{
			key: 'red' as const,
			label: 'Red Bucket',
			direction: 'Up (U / W / ↑)',
			accentColor: 'text-red-400',
			borderGlow: 'border-red-500/40 hover:border-red-400',
			bgGradient: 'bg-gradient-to-b from-red-950/25 to-slate-900/60',
			badgeBg: 'bg-red-500/15 border-red-500/30 text-red-300',
			charBubble: 'bg-red-900/20 border-red-500/30 text-red-200 hover:bg-red-500/25 hover:border-red-400'
		},
		{
			key: 'green' as const,
			label: 'Green Bucket',
			direction: 'Down (D / S / ↓)',
			accentColor: 'text-emerald-400',
			borderGlow: 'border-emerald-500/40 hover:border-emerald-400',
			bgGradient: 'bg-gradient-to-b from-emerald-950/25 to-slate-900/60',
			badgeBg: 'bg-emerald-500/15 border-emerald-500/30 text-emerald-300',
			charBubble: 'bg-emerald-900/20 border-emerald-500/30 text-emerald-200 hover:bg-emerald-500/25 hover:border-emerald-400'
		},
		{
			key: 'blue' as const,
			label: 'Blue Bucket',
			direction: 'Left (L / A / ←)',
			accentColor: 'text-cyan-400',
			borderGlow: 'border-cyan-500/40 hover:border-cyan-400',
			bgGradient: 'bg-gradient-to-b from-cyan-950/25 to-slate-900/60',
			badgeBg: 'bg-cyan-500/15 border-cyan-500/30 text-cyan-300',
			charBubble: 'bg-cyan-900/20 border-cyan-500/30 text-cyan-200 hover:bg-cyan-500/25 hover:border-cyan-400'
		},
		{
			key: 'yellow' as const,
			label: 'Yellow Bucket',
			direction: 'Right (R / D / →)',
			accentColor: 'text-amber-400',
			borderGlow: 'border-amber-500/40 hover:border-amber-400',
			bgGradient: 'bg-gradient-to-b from-amber-950/25 to-slate-900/60',
			badgeBg: 'bg-amber-500/15 border-amber-500/30 text-amber-300',
			charBubble: 'bg-amber-900/20 border-amber-500/30 text-amber-200 hover:bg-amber-500/25 hover:border-amber-400'
		}
	];
</script>

<div class="space-y-3">
	<div class="flex items-center justify-between text-xs text-slate-400">
		<span class="flex items-center gap-1.5 font-medium tracking-wide">
			<span class="inline-block h-2 w-2 rounded-full bg-indigo-500 animate-pulse"></span>
			VISUAL CHALLENGE BUCKETS
		</span>
		<span class="text-slate-400 font-mono">Select mapped direction of your secret character</span>
	</div>

	<div class="grid grid-cols-1 sm:grid-cols-2 gap-3" role="region" aria-label="Visual Challenge Buckets">
		{#each bucketConfigs as bucket}
			<div
				class="relative overflow-hidden rounded-xl border {bucket.borderGlow} {bucket.bgGradient} p-3.5 backdrop-blur-sm transition-all duration-200 shadow-md group"
			>
				<div class="flex items-center justify-between mb-2.5">
					<div class="flex items-center gap-2">
						<span class="font-bold text-sm uppercase tracking-wider {bucket.accentColor}">
							{bucket.label}
						</span>
					</div>
					<span
						class="text-[11px] font-mono px-2 py-0.5 rounded border {bucket.badgeBg} font-semibold"
					>
						{bucket.direction}
					</span>
				</div>

				<div class="flex flex-wrap gap-2 pt-1" aria-label="{bucket.label} characters">
					{#if buckets[bucket.key]?.length}
						{#each buckets[bucket.key] as char}
							<div
								class="h-9 w-9 rounded-lg border font-mono font-bold text-base flex items-center justify-center transition-all duration-150 select-none shadow-sm {bucket.charBubble} {secretChar === char ? 'ring-2 ring-indigo-400 ring-offset-2 ring-offset-slate-950 scale-110' : ''}"
								title={secretChar === char ? 'Your secret character (Sandbox Guide)' : char}
							>
								{char}
							</div>
						{/each}
					{:else}
						<span class="text-xs text-slate-500 italic py-1 font-mono">(empty bucket)</span>
					{/if}
				</div>
			</div>
		{/each}
	</div>
</div>
