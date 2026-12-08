<script lang="ts">
	interface Props {
		round?: number;
		totalRounds?: number;
	}

	let { round = 1, totalRounds = 1 }: Props = $props();

	function formatOrdinal(n: number): string {
		const mod100 = n % 100;
		if (mod100 >= 11 && mod100 <= 13) return `${n}th`;
		switch (n % 10) {
			case 1:
				return `${n}st`;
			case 2:
				return `${n}nd`;
			case 3:
				return `${n}rd`;
			default:
				return `${n}th`;
		}
	}

	const safeRound = $derived(Math.max(1, round));
	const roundOrdinal = $derived(formatOrdinal(safeRound));

	const exampleSteps = [
		{ round: 1, char: 'c', wrapped: false },
		{ round: 2, char: 'a', wrapped: false },
		{ round: 3, char: 't', wrapped: false },
		{ round: 4, char: 'c', wrapped: true },
		{ round: 5, char: 'a', wrapped: true }
	];
</script>

<div
	class="rounded-xl border border-outline-variant/50 bg-surface-container-lowest/80 px-4 py-3.5 space-y-2.5 text-xs"
	aria-label="Passphrase round guide"
>
	<div class="flex flex-wrap items-center justify-between gap-2">
		<div class="flex items-center gap-2 flex-wrap">
			<span class="px-2 py-0.5 rounded-md bg-primary/15 border border-primary/40 font-mono text-[11px] font-bold text-primary">
				Round {safeRound}{totalRounds > 1 ? ` of ${totalRounds}` : ''}
			</span>
			<span class="font-semibold text-on-surface">
				Look up the <span class="text-primary">{roundOrdinal} character</span> of your passphrase
			</span>
		</div>
		<span class="font-mono text-[10px] uppercase tracking-wider text-on-surface-variant">
			Cyclic Rule
		</span>
	</div>

	<p class="text-[11px] text-on-surface-variant leading-relaxed">
		Round 1 uses your 1st character, Round 2 uses your 2nd, and so on.
		If your passphrase is shorter than {safeRound} {safeRound === 1 ? 'character' : 'characters'}, it wraps back to the beginning and repeats.
	</p>

	<div class="pt-1 border-t border-outline-variant/30 flex flex-wrap items-center gap-1.5 font-mono text-[11px]">
		<span class="text-on-surface-variant mr-1">Example (<code class="text-on-surface font-semibold">cat</code>):</span>
		{#each exampleSteps as step (step.round)}
			{@const isCurrentStep = safeRound <= 5 && safeRound === step.round}
			<span
				class="inline-flex items-center gap-1 px-2 py-0.5 rounded border transition-colors {isCurrentStep
					? 'border-primary/60 bg-primary/15 text-primary font-semibold'
					: 'border-outline-variant/40 bg-surface-container text-on-surface-variant'}"
			>
				<span>R{step.round}:</span>
				<span class="text-on-surface font-semibold">{step.char}</span>
				{#if step.wrapped}
					<span class="text-[10px] opacity-75" title="Wrapped back to start">↺</span>
				{/if}
			</span>
		{/each}
	</div>
</div>
