<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import ChallengeGrid from '#lib/components/ChallengeGrid.svelte';
	import DirectionPad from '#lib/components/DirectionPad.svelte';
	import SessionCard from '#lib/components/SessionCard.svelte';
	import StatusBanner from '#lib/components/StatusBanner.svelte';
	import DashboardView from '#lib/components/DashboardView.svelte';
	import KeyInfoModal from '#lib/components/KeyInfoModal.svelte';
	import { challengeStore } from '#lib/stores/challenge.svelte.js';
	import { fetchSignerInfo } from '#lib/stores/api.js';
	import type { SignerInfo } from '#lib/types/protocol.js';

	let signerInfo = $state<SignerInfo | null>(null);
	let isSignerOnline = $state<boolean>(false);
	let pingLatencyMs = $state<number | null>(null);
	let isKeyModalOpen = $state<boolean>(false);

	let currentSessionParam = $derived(page.url.searchParams.get('session') || '');

	async function checkSignerStatus() {
		const start = performance.now();
		const res = await fetchSignerInfo();
		const elapsed = Math.round(performance.now() - start);

		if (res.ok && res.data) {
			signerInfo = res.data;
			isSignerOnline = true;
			pingLatencyMs = elapsed;
		} else {
			isSignerOnline = false;
			pingLatencyMs = null;
		}
	}

	$effect(() => {
		const s = currentSessionParam;
		if (s) {
			challengeStore.loadSession(s);
		} else {
			challengeStore.reset();
			checkSignerStatus();
		}
	});

	onMount(() => {
		checkSignerStatus();
		window.addEventListener('keydown', handleKeydown);
		return () => {
			window.removeEventListener('keydown', handleKeydown);
		};
	});

	onDestroy(() => {
		challengeStore.destroy();
	});

	function handleKeydown(e: KeyboardEvent) {
		if (challengeStore.status !== 'Challenging') return;

		const key = e.key;

		if (key === 'ArrowUp' || key === 'w' || key === 'W') {
			e.preventDefault();
			challengeStore.selectDirection('U');
		} else if (key === 'ArrowDown' || key === 's' || key === 'S') {
			e.preventDefault();
			challengeStore.selectDirection('D');
		} else if (key === 'ArrowLeft' || key === 'a' || key === 'A') {
			e.preventDefault();
			challengeStore.selectDirection('L');
		} else if (key === 'ArrowRight' || key === 'd' || key === 'D') {
			e.preventDefault();
			challengeStore.selectDirection('R');
		} else if (key === 'x' || key === 'X') {
			e.preventDefault();
			challengeStore.selectDirection('S');
		} else if (key === 'Enter' || key === ' ') {
			e.preventDefault();
			if (challengeStore.canSubmit) {
				challengeStore.submit();
			}
		} else if (key === 'Escape') {
			e.preventDefault();
			challengeStore.cancel();
		}
	}

	function handleOpenSession(sessionId: string) {
		goto(`/?session=${encodeURIComponent(sessionId)}`);
	}

	function handleOpenSandbox() {
		goto('/sandbox');
	}

	function handleResetSession() {
		goto('/');
	}
</script>


<div class="space-y-6">
	{#if currentSessionParam}
		<!-- EPHEMERAL AUTHORIZATION VIEW -->
		<div class="space-y-5">
			<div class="flex items-center justify-between border-b border-slate-800 pb-3">
				<div class="flex items-center gap-2">
					<span class="inline-flex h-2.5 w-2.5 rounded-full bg-cyan-400 animate-ping"></span>
					<span class="text-xs font-mono font-bold uppercase tracking-wider text-cyan-400">
						Active SSH Signing Challenge
					</span>
				</div>
				<button
					type="button"
					onclick={handleResetSession}
					class="text-xs font-mono text-slate-400 hover:text-white transition-colors cursor-pointer"
				>
					Exit Challenge →
				</button>
			</div>

			<SessionCard
				sessionId={challengeStore.sessionId || currentSessionParam}
				fingerprint={challengeStore.fingerprint}
				digest={challengeStore.digest}
				remainingSeconds={challengeStore.remainingSeconds}
				urgency={challengeStore.timerUrgency}
				round={challengeStore.round}
				totalRounds={challengeStore.totalRounds}
				status={challengeStore.status}
			/>

			{#if challengeStore.status === 'Loading'}
				<div class="rounded-xl border border-slate-800 bg-slate-900/60 p-12 text-center space-y-3">
					<svg
						class="animate-spin h-8 w-8 text-indigo-400 mx-auto"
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
					<p class="text-sm font-medium text-slate-300">
						Querying challenge from Humbled microkernel...
					</p>
					<p class="text-xs font-mono text-slate-500">Session: {currentSessionParam}</p>
				</div>
			{:else if challengeStore.status === 'Challenging'}
				<div class="space-y-5 animate-in fade-in duration-150">
					<ChallengeGrid buckets={challengeStore.buckets} />

					<DirectionPad
						selectedDirection={challengeStore.selectedDirection}
						canSubmit={challengeStore.canSubmit}
						isSubmitting={challengeStore.isSubmitting}
						onSelect={(dir) => challengeStore.selectDirection(dir)}
						onSubmit={() => challengeStore.submit()}
						onCancel={() => challengeStore.cancel()}
					/>
				</div>
			{:else if challengeStore.status === 'Error'}
				<div class="rounded-xl border border-red-500/40 bg-red-950/20 p-6 text-center space-y-3">
					<p class="text-sm font-bold text-red-300">Unable to load challenge session</p>
					<p class="text-xs text-red-400/80 font-mono">
						{challengeStore.errorMessage || 'Signer service unreachable or session not found.'}
					</p>
					<div class="pt-2 flex justify-center gap-2">
						<button
							type="button"
							onclick={() => challengeStore.loadSession(currentSessionParam)}
							class="px-3 py-1.5 rounded-lg bg-red-600 hover:bg-red-500 text-white text-xs font-semibold cursor-pointer"
						>
							Retry
						</button>
						<button
							type="button"
							onclick={handleResetSession}
							class="px-3 py-1.5 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-300 text-xs font-semibold cursor-pointer"
						>
							Back to Dashboard
						</button>
					</div>
				</div>
			{:else}
				<StatusBanner
					status={challengeStore.status}
					errorMessage={challengeStore.errorMessage}
					adminToken={challengeStore.adminToken}
					onReset={handleResetSession}
				/>
			{/if}
		</div>
	{:else}
		<!-- DASHBOARD / SYSTEM VIEW -->
		<DashboardView
			{signerInfo}
			{isSignerOnline}
			{pingLatencyMs}
			onOpenSession={handleOpenSession}
			onOpenSandbox={handleOpenSandbox}
			onRefreshInfo={checkSignerStatus}
		/>
	{/if}
</div>

<KeyInfoModal
	isOpen={isKeyModalOpen}
	info={signerInfo}
	onClose={() => (isKeyModalOpen = false)}
/>
