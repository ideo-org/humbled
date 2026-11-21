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
		// Only listen if challenging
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
	<div class="rounded-2xl border border-indigo-500/40 bg-slate-900/90 p-4 sm:p-5 backdrop-blur-md shadow-xl space-y-4">
		<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-slate-800 pb-3">
			<div>
				<div class="flex items-center gap-2">
					<span class="inline-flex items-center px-2 py-0.5 rounded text-[10px] font-mono font-bold bg-indigo-500/20 text-indigo-300 border border-indigo-500/30 uppercase">
						Developer Simulation Sandbox
					</span>
					<span class="text-xs text-slate-500 font-mono">Mock Engine v1.0</span>
				</div>
				<h2 class="text-base font-bold text-white mt-1">
					Interactive Hardware Challenge Simulator
				</h2>
			</div>

			<a
				href="/"
				class="text-xs font-mono text-slate-400 hover:text-white flex items-center gap-1.5 transition-colors self-start sm:self-auto py-1 px-2.5 rounded-lg border border-slate-700 bg-slate-800/80 cursor-pointer"
			>
				<span>← Back to Dashboard</span>
			</a>
		</div>

		<!-- Simulation Quick Controls -->
		<div class="grid grid-cols-1 md:grid-cols-3 gap-3 pt-1">
			<!-- Scenario presets -->
			<div class="space-y-1.5">
				<span class="text-[10px] font-semibold uppercase tracking-wider text-slate-400">
					Preset Scenarios
				</span>
				<div class="flex flex-wrap gap-1.5">
					<button
						type="button"
						onclick={() => startNewMock(store.expectedDirection || 'U', 60)}
						class="px-2.5 py-1.5 rounded-lg text-xs font-semibold bg-emerald-950/60 hover:bg-emerald-900/70 text-emerald-300 border border-emerald-500/40 transition-colors cursor-pointer"
					>
						Reset (60s)
					</button>
					<button
						type="button"
						onclick={() => startNewMock(undefined, 8)}
						class="px-2.5 py-1.5 rounded-lg text-xs font-semibold bg-red-950/60 hover:bg-red-900/70 text-red-300 border border-red-500/40 transition-colors cursor-pointer"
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
						class="px-2.5 py-1.5 rounded-lg text-xs font-semibold bg-indigo-950/60 hover:bg-indigo-900/70 text-indigo-300 border border-indigo-500/40 transition-colors cursor-pointer"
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
						class="px-2.5 py-1.5 rounded-lg text-xs font-semibold bg-amber-950/60 hover:bg-amber-900/70 text-amber-300 border border-amber-500/40 transition-colors cursor-pointer"
					>
						Auto-Fail
					</button>
				</div>
			</div>

			<!-- Secret Character Inspector -->
			<div class="space-y-1.5 p-2.5 rounded-xl bg-slate-950/60 border border-slate-800">
				<span class="text-[10px] font-semibold uppercase tracking-wider text-slate-400">
					Simulated Secret Guide
				</span>
				<div class="flex items-center gap-3">
					<div class="flex items-center gap-1.5">
						<span class="text-xs text-slate-400">Secret Char:</span>
						<span class="h-7 w-7 rounded bg-indigo-600/30 border border-indigo-400 font-mono font-bold text-white flex items-center justify-center text-sm shadow">
							{store.secretChar ?? '?'}
						</span>
					</div>
					<div class="flex items-center gap-1.5">
						<span class="text-xs text-slate-400">Target Dir:</span>
						<span class="font-mono font-bold text-emerald-400 bg-emerald-950/50 px-2 py-0.5 rounded border border-emerald-500/30 text-xs">
							{store.expectedDirection ?? 'U'}
						</span>
					</div>
				</div>
			</div>

			<!-- Latency Simulator -->
			<div class="space-y-1.5 p-2.5 rounded-xl bg-slate-950/60 border border-slate-800">
				<div class="flex items-center justify-between">
					<span class="text-[10px] font-semibold uppercase tracking-wider text-slate-400">
						Simulated Latency
					</span>
					<span class="text-xs font-mono text-indigo-300 font-semibold">{latencyOption}ms</span>
				</div>
				<input
					type="range"
					min="0"
					max="1500"
					step="100"
					bind:value={latencyOption}
					class="w-full accent-indigo-500 cursor-pointer"
				/>
			</div>
		</div>
	</div>

	<!-- Main Active Challenge Area -->
	<SessionCard
		sessionId={store.sessionId}
		fingerprint={store.fingerprint}
		digest={store.digest}
		remainingSeconds={store.remainingSeconds}
		urgency={store.timerUrgency}
		round={store.round}
		status={store.status}
	/>

	{#if store.status === 'Challenging'}
		<div class="space-y-5 animate-in fade-in duration-150">
			<ChallengeGrid buckets={store.buckets} secretChar={store.secretChar} />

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
			onReset={() => startNewMock()}
		/>
	{/if}
</div>
