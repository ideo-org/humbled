<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import ChallengeGrid from '#lib/components/ChallengeGrid.svelte';
	import DirectionPad from '#lib/components/DirectionPad.svelte';
	import SessionCard from '#lib/components/SessionCard.svelte';
	import StatusBanner from '#lib/components/StatusBanner.svelte';
	import { ChallengeStore } from '#lib/stores/challenge.svelte.js';
	import type { Direction } from '#lib/types/protocol.js';

	const store = new ChallengeStore();

	let timeoutOption = $state<number>(60);
	let latencyOption = $state<number>(200);

	function startNewMock(direction?: Direction, timeoutSecs?: number) {
		store.initMock({
			timeoutSecs: timeoutSecs ?? timeoutOption,
			secretDirection: direction,
			latencyMs: latencyOption
		});
	}

	onMount(() => {
		startNewMock();
		window.addEventListener('keydown', handleKeydown);
		return () => {
			window.removeEventListener('keydown', handleKeydown);
		};
	});

	onDestroy(() => {
		store.destroy();
	});

	function handleKeydown(e: KeyboardEvent) {
		if (store.status !== 'Challenging') return;

		const key = e.key;

		if (key === 'ArrowUp' || key === 'w' || key === 'W') {
			e.preventDefault();
			store.selectDirection('U');
		} else if (key === 'ArrowDown' || key === 's' || key === 'S') {
			e.preventDefault();
			store.selectDirection('D');
		} else if (key === 'ArrowLeft' || key === 'a' || key === 'A') {
			e.preventDefault();
			store.selectDirection('L');
		} else if (key === 'ArrowRight' || key === 'd' || key === 'D') {
			e.preventDefault();
			store.selectDirection('R');
		} else if (key === 'x' || key === 'X') {
			e.preventDefault();
			store.selectDirection('S');
		} else if (key === 'Enter' || key === ' ') {
			e.preventDefault();
			if (store.canSubmit) {
				store.submit();
			}
		} else if (key === 'Escape' || key === 'Esc') {
			e.preventDefault();
			store.cancel();
		}
	}
</script>

<div class="space-y-6">
	<!-- Sandbox Header & Control Strip -->
	<div class="rounded-3xl border border-white/[0.08] bg-gradient-to-b from-[#0e1017]/90 to-[#08090d]/95 p-5 sm:p-6 backdrop-blur-2xl shadow-2xl space-y-4">
		<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-white/[0.06] pb-4">
			<div>
				<div class="flex items-center gap-2">
					<span class="inline-flex items-center px-2 py-0.5 rounded-md text-[10px] font-mono font-bold bg-white/[0.06] text-zinc-300 border border-white/[0.1] uppercase tracking-wider">
						Developer Simulation Sandbox
					</span>
					<span class="text-xs text-zinc-500 font-mono">Mock Engine v1.0</span>
				</div>
				<h2 class="text-base font-bold text-white mt-1">
					Interactive Hardware Challenge Simulator
				</h2>
			</div>

			<a
				href="/"
				class="text-xs font-mono text-zinc-400 hover:text-white flex items-center gap-1.5 transition-colors self-start sm:self-auto py-1.5 px-3 rounded-xl border border-white/[0.08] bg-white/[0.02] cursor-pointer"
			>
				<span>← Back to Dashboard</span>
			</a>
		</div>

		<!-- Simulation Quick Controls -->
		<div class="grid grid-cols-1 md:grid-cols-3 gap-3 pt-1">
			<!-- Scenario presets -->
			<div class="space-y-1.5">
				<span class="text-[10px] font-mono font-semibold uppercase tracking-wider text-zinc-400">
					Preset Scenarios
				</span>
				<div class="flex flex-wrap gap-1.5">
					<button
						type="button"
						onclick={() => startNewMock(store.expectedDirection || 'U', 60)}
						class="px-3 py-1.5 rounded-xl text-xs font-semibold bg-white/[0.04] hover:bg-white/[0.08] text-zinc-200 border border-white/[0.08] transition-colors cursor-pointer"
					>
						Reset (60s)
					</button>
					<button
						type="button"
						onclick={() => startNewMock(undefined, 8)}
						class="px-3 py-1.5 rounded-xl text-xs font-semibold bg-red-950/30 hover:bg-red-900/40 text-red-300 border border-red-500/30 transition-colors cursor-pointer"
					>
						Fast Timeout (8s)
					</button>
					<button
						type="button"
						onclick={() => {
							if (store.expectedDirection) {
								store.selectDirection(store.expectedDirection);
								store.submit();
							}
						}}
						class="px-3 py-1.5 rounded-xl text-xs font-semibold bg-emerald-950/30 hover:bg-emerald-900/40 text-emerald-300 border border-emerald-500/30 transition-colors cursor-pointer"
					>
						Auto-Pass
					</button>
					<button
						type="button"
						onclick={() => {
							const wrong: Direction = store.expectedDirection === 'U' ? 'D' : 'U';
							store.selectDirection(wrong);
							store.submit();
						}}
						class="px-3 py-1.5 rounded-xl text-xs font-semibold bg-amber-950/30 hover:bg-amber-900/40 text-amber-300 border border-amber-500/30 transition-colors cursor-pointer"
					>
						Auto-Fail
					</button>
				</div>
			</div>

			<!-- Secret Character Guide & Target Direction -->
			<div class="space-y-1.5">
				<span class="text-[10px] font-mono font-semibold uppercase tracking-wider text-zinc-400">
					Simulated User Secret (UTF-8)
				</span>
				<div class="flex flex-wrap items-center gap-2">
					<div class="h-8 w-8 rounded-xl bg-white/[0.06] border border-white/20 flex items-center justify-center font-mono font-bold text-white text-base shadow-sm">
						{store.secretChar || 'K'}
					</div>
					<div class="flex gap-1">
						{#each ['K', '龙', '🚀', 'Ж', 'é'] as sampleChar}
							<button
								type="button"
								onclick={() => {
									store.initMock({
										timeoutSecs: timeoutOption,
										secretChar: sampleChar,
										latencyMs: latencyOption
									});
								}}
								class="px-2 py-0.5 rounded-lg text-xs font-mono font-semibold transition-colors cursor-pointer {store.secretChar === sampleChar ? 'bg-white text-black font-bold' : 'bg-white/[0.04] hover:bg-white/[0.1] text-zinc-300 border border-white/[0.08]'}"
								title="Switch to {sampleChar} script mock"
							>
								{sampleChar}
							</button>
						{/each}
					</div>
				</div>
			</div>

			<!-- Latency & Window Adjustments -->
			<div class="space-y-1.5">
				<span class="text-[10px] font-mono font-semibold uppercase tracking-wider text-zinc-400">
					Latency Simulation
				</span>
				<div class="flex items-center gap-2 text-xs font-mono">
					<select
						bind:value={latencyOption}
						class="px-2.5 py-1.5 rounded-xl bg-black/60 border border-white/[0.08] text-zinc-300 text-xs focus:outline-none focus:border-white/20"
					>
						<option value={0}>0ms (Instant)</option>
						<option value={200}>200ms (Local TCP)</option>
						<option value={1000}>1000ms (Slow I/O)</option>
					</select>
					<span class="text-[10px] text-zinc-500">Simulate bus delay</span>
				</div>
			</div>
		</div>
	</div>

	<!-- Active Mock Session Card -->
	<SessionCard
		sessionId={store.sessionId || 'mock_sandbox_session_01'}
		fingerprint={store.fingerprint}
		digest={store.digest}
		remainingSeconds={store.remainingSeconds}
		urgency={store.timerUrgency}
		round={store.round}
		totalRounds={store.totalRounds}
		status={store.status}
	/>

	<!-- Active Stage (Grid / Pad or Terminal Banner) -->
	{#if store.status === 'Challenging'}
		<div class="space-y-5 animate-in fade-in duration-150">
			<!-- Multi-View Challenge Grid (Honeycomb, Radar Dial, Orbital, Spiral, Matrix) -->
			<ChallengeGrid buckets={store.buckets} secretChar={store.secretChar} />

			<!-- Directional Controls -->
			<DirectionPad
				selectedDirection={store.selectedDirection}
				canSubmit={store.canSubmit}
				isSubmitting={store.isSubmitting}
				onSelect={(dir) => store.selectDirection(dir)}
				onSubmit={() => store.submit()}
				onCancel={() => store.cancel()}
			/>
		</div>
	{:else}
		<StatusBanner
			status={store.status}
			errorMessage={store.errorMessage}
			onReset={() => startNewMock(store.expectedDirection || 'U', 60)}
		/>
	{/if}
</div>
