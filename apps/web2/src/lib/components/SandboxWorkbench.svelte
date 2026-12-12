<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import ChallengeGrid from './ChallengeGrid.svelte';
	import DirectionPad from './DirectionPad.svelte';
	import Icon from './Icon.svelte';
	import PassphraseRoundHint from './PassphraseRoundHint.svelte';
	import SessionCard from './SessionCard.svelte';
	import StatusBanner from './StatusBanner.svelte';
	import WindowFrame from './WindowFrame.svelte';
	import { ChallengeStore } from '../stores/challenge.svelte.js';
	import { deviceStore } from '../stores/device.svelte.js';
	import { paletteStore } from '../stores/palette.svelte.js';
	import { wasmEnclave } from '../stores/wasm.svelte.js';
	import type { Direction } from '../types/protocol.js';

	const hasUsbHardwareConnected = $derived(
		deviceStore.mode === 'local' && deviceStore.hardwareAttached
	);

	const store = new ChallengeStore();

	let passphrase = $state<string>('');
	let latencyMs = $state<number>(200);
	let wasmStarting = $state(false);
	let wasmPinHint = $state<string | null>(null);
	let wasmError = $state<string | null>(null);
	let passphraseSelected = $state<boolean>(false);

	// Brute-force security calculations
	const DIRECTIONS = 4; // U, D, L, R

	function calculateEntropy(phrase: string): number {
		// Calculate Shannon entropy considering character frequency
		if (!phrase.length) return 0;
		const freq: Record<string, number> = {};
		for (const char of phrase) {
			freq[char] = (freq[char] || 0) + 1;
		}
		let entropy = 0;
		for (const char in freq) {
			const p = freq[char] / phrase.length;
			entropy -= p * Math.log2(p);
		}
		return entropy * phrase.length;
	}

	function estimateBruteForceTime(phrase: string): { min: number; avg: number; max: number } {
		const len = phrase.length;
		if (len === 0) return { min: 0, avg: 0, max: 0 };

		// Each round: 4 choices (2 bits of entropy)
		// Passphrase of length N requires N rounds (cyclic)
		// Total combinations: 4^N = 2^(2N)
		const combos = Math.pow(DIRECTIONS, len);
		// Time per attempt includes network latency + processing
		const timePerAttemptMs = latencyMs + 50; // latency + ~50ms processing

		// Min: lucky first try, Avg: half the combinations, Max: all combinations
		const minMs = timePerAttemptMs;
		const avgMs = (combos / 2) * timePerAttemptMs;
		const maxMs = combos * timePerAttemptMs;

		return { min: minMs, avg: avgMs, max: maxMs };
	}

	function formatTime(ms: number): string {
		if (ms < 1000) return `${ms.toFixed(0)}ms`;
		const seconds = ms / 1000;
		if (seconds < 60) return `${seconds.toFixed(1)}s`;
		const minutes = seconds / 60;
		if (minutes < 60) return `${minutes.toFixed(1)}min`;
		const hours = minutes / 60;
		if (hours < 24) return `${hours.toFixed(1)}h`;
		const days = hours / 24;
		if (days < 365) return `${days.toFixed(1)}d`;
		const years = days / 365;
		if (years < 1000) return `${years.toFixed(1)}y`;
		const millennia = years / 1000;
		return `${millennia.toFixed(1)}k years`;
	}

	function getStrengthLevel(entropyBits: number, passphraseLength: number): { level: string; color: string; bgColor: string; percent: number; rating: number; oddsDesc: string } {
		// Based on entropy bits (each char = 2 bits in 1P*)
		// Key protection: exponential escalation (0 -> +1 -> +3 -> +7 -> +15 -> 30 rounds), 10 fails lockout for 15min
		// Even 1-char has substantial protection via exponential round scaling + hidden length
		if (entropyBits === 0) return { level: 'None', color: 'text-gray-500', bgColor: 'bg-gray-500', percent: 0, rating: 0, oddsDesc: '—' };
		// 1 char (2 bits): base 2 rounds, exponential escalation -> 30 rounds in 5 fails
		if (entropyBits <= 2) return { level: 'Protected', color: 'text-yellow-500', bgColor: 'bg-yellow-500', percent: 35, rating: 3, oddsDesc: '2→30 rounds in 5 fails' };
		// 2-4 chars: base rounds = chars, scales with failures
		if (entropyBits < 10) return { level: 'Strong', color: 'text-green-500', bgColor: 'bg-green-500', percent: 55, rating: 4, oddsDesc: 'scaling rounds on failure' };
		if (entropyBits < 20) return { level: 'Very Strong', color: 'text-emerald-500', bgColor: 'bg-emerald-500', percent: 80, rating: 5, oddsDesc: 'high round counts' };
		return { level: 'Maximum', color: 'text-emerald-600', bgColor: 'bg-emerald-600', percent: 100, rating: 5, oddsDesc: 'max 30 rounds' };
	}

	function formatOdds(combinations: number): string {
		// Show "1 in N" odds
		if (combinations <= 1) return '—';
		if (combinations < 100) return `1 in ${combinations}`;
		if (combinations < 1000) return `1 in ${combinations.toFixed(0)}`;
		if (combinations < 1e6) return `1 in ${(combinations / 1e3).toFixed(1)}K`;
		if (combinations < 1e9) return `1 in ${(combinations / 1e6).toFixed(1)}M`;
		if (combinations < 1e12) return `1 in ${(combinations / 1e9).toFixed(1)}B`;
		if (combinations < 1e15) return `1 in ${(combinations / 1e12).toFixed(1)}T`;
		return `1 in ${(combinations / 1e15).toFixed(1)} quadrillion`;
	}

	function formatNumber(n: number): string {
		if (n < 1000) return n.toString();
		if (n < 1e6) return `${(n / 1e3).toFixed(1)}K`;
		if (n < 1e9) return `${(n / 1e6).toFixed(1)}M`;
		if (n < 1e12) return `${(n / 1e9).toFixed(1)}B`;
		return `${(n / 1e12).toFixed(1)}T`;
	}

	// Compute rounds after N failures (1P* exponential scaling: 2^f - 1 penalty rounds)
	function computeRoundsAfterFailures(passphraseLen: number, failures: number): number {
		const base = Math.max(2, passphraseLen); // min 2 rounds, or passphrase length
		if (failures <= 0) return Math.min(30, base);
		const penalty = Math.pow(2, Math.min(failures, 6)) - 1;
		return Math.min(30, base + penalty); // cap at 30 rounds max
	}

	// Session config: 30s timeout, ~2s per round
	const SESSION_TIMEOUT_SECS = 30;
	const TIME_PER_ROUND_SECS = 2;
	const LOCKOUT_FAILURES = 10;
	const LOCKOUT_DURATION_SECS = 900; // 15 min

	// Compute if attempt fits in session timeout
	function attemptFitsInSession(rounds: number): boolean {
		return rounds * TIME_PER_ROUND_SECS <= SESSION_TIMEOUT_SECS;
	}

	// Generate data for all passphrase lengths 1-12
	function generateResistanceData(): { len: number; roundsAtLockout: number; fits: boolean; timeSecs: number }[] {
		const data = [];
		for (let len = 1; len <= 12; len++) {
			const rounds = computeRoundsAfterFailures(len, LOCKOUT_FAILURES);
			const timeSecs = rounds * TIME_PER_ROUND_SECS;
			const fits = attemptFitsInSession(rounds);
			data.push({ len, roundsAtLockout: rounds, fits, timeSecs });
		}
		return data;
	}

	const bruteForceEstimate = $derived(estimateBruteForceTime(passphrase));
	const onePEntropyBits = $derived(2 * passphrase.length);
	const strengthInfo = $derived(getStrengthLevel(onePEntropyBits, passphrase.length));
	const combinations = $derived(passphrase.length > 0 ? Math.pow(DIRECTIONS, passphrase.length) : 0);
	const oddsDisplay = $derived(formatOdds(combinations));
	// 1P* protocol requires min 2 rounds for SSH signing
	const minRounds = $derived(Math.max(2, passphrase.length));

	// Star rating display
	const starRating = $derived('★'.repeat(strengthInfo.rating) + '☆'.repeat(5 - strengthInfo.rating));

	// Rounds after various failure counts
	const roundsAfter1Fail = $derived(computeRoundsAfterFailures(passphrase.length, 1));
	const roundsAfter5Fails = $derived(computeRoundsAfterFailures(passphrase.length, 5));
	const roundsAtLockout = $derived(computeRoundsAfterFailures(passphrase.length, 10));
	const currentFits = $derived(attemptFitsInSession(roundsAtLockout));
	
	// Dynamic resistance chart data
	const resistanceData = $derived(generateResistanceData());

	const samplePassphrases = [
		{ value: 'ha', label: '2-Char' },
		{ value: 'dabao', label: '5-Char' },
		{ value: 'K9#x', label: 'Mixed' },
		{ value: '龙9é', label: 'UTF-8' }
	];

	function selectPassphrase(value: string) {
		passphrase = value;
		passphraseSelected = true;
		initChallenge(60, value);
	}

	function initChallenge(timeoutSecs = 60, phraseOverride?: string) {
		wasmPinHint = null;
		wasmError = null;
		const targetPhrase = (phraseOverride ?? passphrase).trim() || 'ha';
		passphrase = targetPhrase;
		store.initMock({
			timeoutSecs,
			passphrase: targetPhrase,
			latencyMs
		});
	}

	async function runLiveWasmSession() {
		wasmStarting = true;
		wasmError = null;
		try {
			if (deviceStore.mode !== 'wasm') {
				const connected = await deviceStore.connectWasm();
				if (!connected) {
					wasmError = deviceStore.error || 'Failed to initialize WASM enclave';
					return;
				}
			}
			const res = await wasmEnclave.issueDemoSession<{
				session_id: string;
				device_code?: string;
			}>('', 60);
			if (!res.ok || !res.data?.session_id) {
				wasmError = res.error || 'Could not issue Rust WASM demo session';
				return;
			}
			wasmPinHint = res.data.device_code || null;
			await store.loadSession(res.data.session_id);
			void deviceStore.refreshWasmSnapshot();
		} finally {
			wasmStarting = false;
		}
	}

	async function runAutoPass() {
		if (!passphraseSelected) return;
		initChallenge(60);
		while (store.status === 'Challenging' && store.expectedDirection) {
			store.selectDirection(store.expectedDirection);
			await store.submit();
		}
	}

	async function runAutoFail() {
		if (!passphraseSelected) return;
		initChallenge(60);
		const dirs: Direction[] = ['U', 'D', 'L', 'R'];
		while (store.status === 'Challenging') {
			const wrong = dirs.find((d) => d !== store.expectedDirection) ?? 'U';
			store.selectDirection(wrong);
			await store.submit();
		}
	}

	function handleKeydown(e: KeyboardEvent) {
		const tag = (e.target as HTMLElement | null)?.tagName;
		if (store.status !== 'Challenging') return;

		if (e.key === 'Escape') {
			e.preventDefault();
			store.cancel();
			return;
		}
		if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;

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
		} else if (key === 'Escape') {
			e.preventDefault();
			store.cancel();
		}
	}

	onMount(() => {
		// Do NOT auto-start challenge - user must select a passphrase first
	});

	onDestroy(() => {
		store.destroy();
	});
</script>

<svelte:window onkeydown={handleKeydown} />

<WindowFrame title="Sandbox.app" subtitle="humbled_wasm_enclave — WASM Simulator">
<div class="space-y-8">
	<!-- Sandbox Header -->
	<div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 border-b border-outline-variant/40 pb-5">
		<div class="space-y-1.5">
			<div class="inline-flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
				<Icon name="developer_board" class="w-3.5 h-3.5" />
				<span>In-Browser 1P* Software Challenge Sandbox</span>
			</div>
			<h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-on-surface">
				Developer Simulation Sandbox
			</h2>
			<p class="text-xs sm:text-sm text-on-surface-variant max-w-2xl">
				Interactive software workbench for 1P* multi-round visual challenge flows, UTF-8 passphrase matrices, timeouts, and in-browser WASM challenge verification. Hardware glitch and tamper labs require physical Baochip silicon over USB-C in Sandbox-Bao.app.
			</p>
		</div>

		<a
			href="/oauth/device"
			class="px-3.5 py-2 rounded-lg border border-outline-variant/60 bg-surface-container-low hover:bg-surface-container text-xs font-mono text-on-surface flex items-center gap-2 transition-colors self-start sm:self-auto"
		>
			<Icon name="pin" class="w-3.5 h-3.5 text-primary" />
			<span>Live Device Auth →</span>
		</a>
	</div>

	<!-- Simulation Controls Toolbar -->
	<section class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 shadow-xl space-y-4">
		<div class="flex flex-col lg:flex-row lg:items-center justify-between gap-4">
			<!-- Preset Actions -->
			<div class="space-y-1.5">
				<span class="block text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
					Deterministic Challenge Presets
				</span>
				<div class="flex flex-wrap items-center gap-2">
					<button
						type="button"
						onclick={runAutoPass}
						disabled={!passphraseSelected}
						class="px-3.5 py-2 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed"
					>
						Auto-Pass
					</button>
					<button
						type="button"
						onclick={runAutoFail}
						disabled={!passphraseSelected}
						class="px-3.5 py-2 rounded-lg bg-error-container/40 hover:bg-error-container/60 border border-error/40 text-error font-mono text-xs font-semibold transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed"
					>
						Auto-Fail
					</button>
					<button
						type="button"
						onclick={() => initChallenge(8)}
						disabled={!passphraseSelected}
						class="px-3.5 py-2 rounded-lg border border-[var(--color-wasm-border)] bg-[var(--color-wasm-bg)] hover:opacity-90 text-[var(--color-wasm)] font-mono text-xs font-semibold transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed"
					>
						Fast Timeout (8s)
					</button>
					<button
						type="button"
						onclick={() => initChallenge(60)}
						disabled={!passphraseSelected}
						class="px-3.5 py-2 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-on-surface font-mono text-xs transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed"
					>
						Fresh Challenge
					</button>
					<button
						type="button"
						onclick={runLiveWasmSession}
						disabled={wasmStarting}
						data-testid="run-wasm-session-btn"
						class="px-3.5 py-2 rounded-lg border border-[var(--color-wasm-border)] bg-[var(--color-wasm-bg)] hover:opacity-90 text-[var(--color-wasm)] font-mono text-xs font-semibold inline-flex items-center gap-1.5 transition-colors cursor-pointer disabled:opacity-50"
					>
						<Icon name="developer_board" class="w-3.5 h-3.5" />
						<span>{wasmStarting ? 'Booting WASM...' : 'Live Rust WASM Session'}</span>
					</button>
				</div>
				{#if wasmError}
					<p class="text-[11px] font-mono text-error">{wasmError}</p>
				{/if}
			</div>

			<!-- 1P* Passphrase & Latency -->
			<div class="flex flex-wrap items-end gap-4">
				<div class="space-y-1.5">
					<span class="block text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
						1P* Passphrase (Multi-Round Cyclic)
					</span>
					<div class="flex flex-wrap items-center gap-1.5">
						{#each samplePassphrases as sp}
							<button
								type="button"
								onclick={() => selectPassphrase(sp.value)}
								class="px-2.5 py-1.5 rounded-lg text-xs font-mono border transition-colors cursor-pointer {passphrase === sp.value ? 'bg-primary-container/20 border-primary/50 text-primary' : 'bg-surface-container-lowest border-outline-variant/50 text-on-surface hover:border-outline-variant'}"
								title={sp.label}
							>
								<span>{sp.value}</span>
								<span class="ml-1 text-[10px] text-on-surface-variant">{sp.label}</span>
							</button>
						{/each}
						<input
							type="text"
							aria-label="Custom 1P* sandbox passphrase"
							maxlength={64}
							bind:value={passphrase}
							onchange={() => {
								if (passphrase.trim()) {
									selectPassphrase(passphrase);
								}
							}}
							placeholder="Custom passphrase..."
							class="w-32 px-2.5 py-1.5 rounded-lg bg-surface-container-lowest border border-outline-variant/60 text-xs font-mono text-on-surface placeholder:text-outline focus:outline-none focus:border-primary"
						/>
					</div>
				</div>

				<div class="space-y-1.5">
					<label for="latency-select" class="block text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
						Latency
					</label>
					<select
						id="latency-select"
						bind:value={latencyMs}
						onchange={() => {
							store.mockLatencyMs = latencyMs;
						}}
						class="px-3 py-1.5 rounded-lg bg-surface-container-lowest border border-outline-variant/60 text-xs font-mono text-on-surface focus:outline-none focus:border-primary"
					>
						<option value={0}>0ms (Instant)</option>
						<option value={200}>200ms (USB)</option>
						<option value={800}>800ms (WAN)</option>
						<option value={2500}>2500ms (Slow)</option>
					</select>
				</div>
			</div>
		</div>

		<!-- Passphrase Selection Notice with Security Visualization -->
		{#if !passphraseSelected}
			<div class="rounded-xl border border-primary/30 bg-primary/5 px-4 py-3 text-xs font-mono">
				<div class="flex items-center gap-2 text-primary">
					<Icon name="shield" class="w-4 h-4 shrink-0" />
					<span>
						<strong>Select a passphrase above</strong> to begin the 1P* challenge simulation. Your passphrase stays local — it is never sent to any server.
					</span>
				</div>
			</div>
		{/if}

		<!-- Brute-Force Security Visualization -->
		{#if passphrase.length > 0}
			<div class="rounded-xl border border-outline-variant/50 bg-surface-container-lowest px-4 py-3 space-y-3">
				<!-- Header with Star Rating -->
				<div class="flex items-center justify-between">
					<div class="flex items-center gap-2 text-xs font-mono text-on-surface-variant">
						<Icon name="lock" class="w-4 h-4" />
						<span class="uppercase tracking-wider">Brute-Force Resistance</span>
					</div>
					<div class="flex items-center gap-2">
						<span class="text-sm">{starRating}</span>
						<span class="text-[10px] font-mono {strengthInfo.color} font-semibold">
							{strengthInfo.level}
						</span>
					</div>
				</div>

				<!-- Strength Bar -->
				<div class="h-2 rounded-full bg-outline-variant/20 overflow-hidden">
					<div
						class="h-full rounded-full {strengthInfo.bgColor} transition-all duration-300"
						style="width: {strengthInfo.percent}%"
					></div>
				</div>

				<!-- Main Metrics Grid -->
				<div class="grid grid-cols-2 sm:grid-cols-4 gap-3 text-xs font-mono">
					<!-- Odds (1 in N) - THE KEY METRIC -->
					<div class="space-y-0.5">
						<span class="block text-[10px] text-on-surface-variant uppercase">Odds to Crack</span>
						<span class="block text-on-surface font-bold text-sm">{oddsDisplay}</span>
						<span class="block text-[10px] text-on-surface-variant">{strengthInfo.oddsDesc}</span>
					</div>
					<!-- Entropy -->
					<div class="space-y-0.5">
						<span class="block text-[10px] text-on-surface-variant uppercase">Entropy</span>
						<span class="block text-on-surface font-semibold">{onePEntropyBits} bits</span>
						<span class="block text-[10px] text-on-surface-variant">{passphrase.length} chars × 2 bits/char</span>
					</div>
					<!-- Min Rounds -->
					<div class="space-y-0.5">
						<span class="block text-[10px] text-on-surface-variant uppercase">Min. Rounds</span>
						<span class="block text-on-surface font-semibold">{minRounds}</span>
						<span class="block text-[10px] text-on-surface-variant">1 round per char</span>
					</div>
					<!-- Time to Crack -->
					<div class="space-y-0.5">
						<span class="block text-[10px] text-on-surface-variant uppercase">Avg. Time</span>
						<span class="block text-on-surface font-semibold">{formatTime(bruteForceEstimate.avg)}</span>
						<span class="block text-[10px] text-on-surface-variant">@ {latencyMs}ms/attempt</span>
					</div>
				</div>

				<!-- Dynamic Brute-Force Resistance Chart -->
				<div class="space-y-2">
					<div class="flex items-center justify-between text-[10px] font-mono">
						<span class="text-on-surface-variant uppercase">Crack Difficulty by Passphrase Length</span>
						<span class="text-on-surface-variant">
							<span class="text-emerald-600">●</span> Fits in 30s
							<span class="text-red-500 ml-2">●</span> Times out (impossible)
						</span>
					</div>
					
					<!-- Horizontal stacked bar chart -->
					<div class="relative h-24 bg-surface-container/20 rounded-lg overflow-hidden">
						<!-- Y-axis labels (passphrase length) -->
						<div class="absolute left-0 top-0 bottom-0 w-6 flex flex-col justify-between py-1 text-[9px] font-mono text-on-surface-variant text-right pr-1">
							{#each resistanceData as d}
								<span class:font-bold={d.len === passphrase.length} class:text-primary={d.len === passphrase.length}>{d.len}</span>
							{/each}
						</div>
						
						<!-- Chart area -->
						<div class="ml-6 mr-2 h-full flex flex-col justify-between py-1">
							{#each resistanceData as d}
								{@const maxTimeSecs = 60}
								{@const barWidth = Math.min(100, (d.timeSecs / maxTimeSecs) * 100)}
								{@const isCurrent = d.len === passphrase.length}
								<div class="flex items-center gap-1 h-3">
									<!-- Time bar -->
									<div 
										class="h-full rounded-sm transition-all duration-300 {d.fits ? 'bg-emerald-400' : 'bg-red-400'} {isCurrent ? 'ring-1 ring-primary' : ''}"
										style="width: {barWidth}%"
									></div>
									<!-- Time label -->
									<span class="text-[8px] font-mono whitespace-nowrap {d.fits ? 'text-emerald-600' : 'text-red-500'}">
										{d.timeSecs}s
									</span>
								</div>
							{/each}
						</div>
						
						<!-- 30s threshold line -->
						<div class="absolute right-8 top-0 bottom-0 w-px bg-black/30 border-l border-dashed border-black/20" style="left: calc(30/60*100% + 24px)"></div>
					</div>
					
					<!-- X-axis labels -->
					<div class="flex justify-between text-[8px] font-mono text-on-surface-variant px-8">
						<span>0s</span>
						<span>15s</span>
						<span class="text-primary font-bold">30s (session limit)</span>
						<span>45s</span>
						<span>60s</span>
					</div>
					
					<!-- Current passphrase analysis -->
					<div class="mt-2 text-[10px] font-mono text-on-surface-variant bg-surface-container/30 rounded-lg px-3 py-2">
						<div class="flex items-center gap-4">
							<span>
								<strong>{passphrase.length}-char</strong> needs <span class="text-primary font-bold">{roundsAtLockout} rounds</span> @ lockout
							</span>
							<span>×</span>
							<span>
								<span class="font-bold">{roundsAtLockout * TIME_PER_ROUND_SECS}s</span> to complete
							</span>
							<span>→</span>
							<span class="{currentFits ? 'text-emerald-600' : 'text-red-500 font-semibold'}">
								{currentFits ? '⚠ Fits (theoretically crackable)' : '❌ Times out (impossible to brute-force!)'}
							</span>
						</div>
					</div>
				</div>

				<!-- Make It Harder Suggestions -->
				{#if onePEntropyBits < 30}
					<div class="pt-2 border-t border-outline-variant/30">
						<div class="flex items-center gap-2 text-[10px] font-mono text-on-surface-variant">
							<Icon name="arrow_right" class="w-3 h-3" />
							<span class="uppercase tracking-wider">Make It Harder:</span>
						</div>
						<div class="mt-1.5 flex flex-wrap gap-2">
							{#if passphrase.length < 8}
								<span class="px-2 py-1 rounded bg-primary/10 text-primary text-[10px]">
									+{Math.max(8 - passphrase.length, 1)} more chars = +{(Math.max(8 - passphrase.length, 1)) * 2} bits
								</span>
							{/if}
							{#if passphrase.length < 12 && passphrase.length >= 8}
								<span class="px-2 py-1 rounded bg-primary/10 text-primary text-[10px]">
									Target 12+ chars for 24+ bits
								</span>
							{/if}
							{#if passphrase.length < 16}
								<span class="px-2 py-1 rounded bg-emerald-500/10 text-emerald-600 text-[10px]">
									16 chars = 32 bits (4B combinations)
								</span>
							{/if}
							<span class="px-2 py-1 rounded bg-outline-variant/10 text-on-surface-variant text-[10px]">
								Add symbols (K9#x) for more variety
							</span>
						</div>
					</div>
				{:else}
					<div class="pt-2 border-t border-outline-variant/30">
						<div class="flex items-center gap-2 text-[10px] font-mono text-emerald-600">
							<Icon name="check" class="w-3 h-3" />
							<span class="uppercase tracking-wider">Strong resistance — brute-force infeasible</span>
						</div>
					</div>
				{/if}
			</div>
		{/if}
	</section>

	<!-- Interactive Challenge Area -->
	<div class="space-y-6">
		<SessionCard
			sessionId={store.sessionId}
			fingerprint={store.fingerprint}
			digest={store.digest}
			remainingSeconds={store.remainingSeconds}
			urgency={store.timerUrgency}
			round={store.round}
			totalRounds={store.totalRounds}
			status={store.status}
		/>

		{#if store.status === 'Challenging'}
			<div class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-2xl space-y-6">
				<div class="flex flex-wrap items-center justify-between gap-2 pb-3 border-b border-outline-variant/40 text-xs font-mono">
					{#if store.isMock}
						<div class="flex items-center gap-2 text-on-surface-variant">
							<span>Sandbox 1P* Passphrase:</span>
							<span class="px-2 py-0.5 rounded bg-surface-container border border-primary/40 text-primary font-bold">
								{store.mockPassphrase}
							</span>
							<span class="text-[11px] text-outline">
								({Array.from(store.mockPassphrase).length} chars · {store.totalRounds} cyclic rounds)
							</span>
						</div>
						<span class="text-[11px] text-on-surface-variant">
							Auto-Pass / Auto-Fail exercise full multi-round verdict
						</span>
					{:else}
						<div class="flex flex-wrap items-center gap-2 text-[var(--color-wasm)]">
							<span class="px-2 py-0.5 rounded bg-[var(--color-wasm-bg)] border border-[var(--color-wasm-border)] font-semibold">
								SIMULATED / SANDBOX ONLY · RUST WASM
							</span>
							<span class="text-on-surface-variant">
								{paletteStore.wasmOnboarded
									? 'Using your sealed WASM 1P* passphrase & 4-color legend'
									: 'Default Demo Passphrase: ha (until sealed in Onboarding.app)'}
							</span>
						</div>
						{#if wasmPinHint}
							<div class="text-on-surface-variant">
								OAuth PIN: <span class="text-[var(--color-wasm)] font-bold">{wasmPinHint}</span>
							</div>
						{/if}
					{/if}
				</div>

				<ChallengeGrid
					buckets={store.buckets}
					colorBuckets={store.colorBuckets}
					grid={store.grid}
					colors={store.colors}
				/>

				<div class="pt-5 border-t border-outline-variant/40">
					<DirectionPad
						selectedDirection={store.selectedDirection}
						canSubmit={store.canSubmit}
						isSubmitting={store.isSubmitting}
						onSelect={(d) => store.selectDirection(d)}
						onSubmit={() => store.submit()}
						onCancel={() => store.cancel()}
					/>

					<div class="mt-4">
						<PassphraseRoundHint round={store.round} totalRounds={store.totalRounds} />
					</div>
				</div>
			</div>
		{:else if passphraseSelected}
			<StatusBanner
				status={store.status}
				errorMessage={store.errorMessage}
				adminToken={store.adminToken}
				allowReset={true}
				onReset={() => initChallenge(60)}
			/>
		{:else}
			<!-- Idle state before passphrase selection -->
			<div class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-8 shadow-xl text-center">
				<div class="space-y-3">
					<div class="inline-flex items-center justify-center w-12 h-12 rounded-full bg-primary/10 mb-2">
						<Icon name="lock" class="w-6 h-6 text-primary" />
					</div>
					<h3 class="text-lg font-bold text-on-surface">Ready to Simulate</h3>
					<p class="text-sm text-on-surface-variant max-w-md mx-auto">
						Select a passphrase preset or enter your own above to start a 1P* challenge simulation.
						Your passphrase is processed entirely in-browser and never leaves your device.
					</p>
				</div>
			</div>
		{/if}
	</div>

	<!-- Hardware Lab Status Notice (No fake software silicon glitch/tamper simulation in Sandbox.app) -->
	{#if hasUsbHardwareConnected}
		<div
			data-testid="bao-sandbox-usb-ready"
			class="rounded-xl border border-primary/40 bg-primary/5 px-4 py-3 flex flex-wrap items-center justify-between gap-3 text-xs font-mono"
		>
			<div class="flex items-center gap-2.5 text-on-surface-variant">
				<span class="h-2 w-2 rounded-full bg-primary animate-pulse shrink-0"></span>
				<span>
					<strong class="text-on-surface">Baochip USB-C Silicon Detected</strong> — real glitch/tamper fault injection &amp; telemetry live in <strong class="text-primary">Sandbox-Bao.app</strong>.
				</span>
			</div>
			<a
				href="/sandbox-bao"
				class="px-3 py-1.5 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-semibold transition-colors whitespace-nowrap"
			>
				Open Sandbox-Bao.app →
			</a>
		</div>
	{:else}
		<div
			data-testid="bao-sandbox-locked"
			class="rounded-xl border border-outline-variant/50 bg-surface-container-low/60 px-4 py-3 flex flex-wrap items-center justify-between gap-3 text-xs font-mono"
		>
			<div class="flex items-center gap-2.5 text-on-surface-variant">
				<Icon name="lock" class="w-4 h-4 text-outline shrink-0" />
				<span>
					<strong class="text-on-surface">Sandbox-Bao.app (Hardware Glitch Lab)</strong> is disabled ({deviceStore.mode === 'ble'
						? '⊘ BLE GATT connected — glitch & fault injection require direct USB-C'
						: deviceStore.mode === 'wasm'
							? '⊘ Unsupported device connected: WASM Sim (no physical silicon)'
							: deviceStore.mode === 'local'
								? '⊘ Local software agent — physical Baochip USB-C required'
								: '⊘ Connect physical Baochip over USB-C'}).
				</span>
			</div>
			<div class="flex flex-wrap items-center gap-2">
				<button
					type="button"
					onclick={() => deviceStore.openConnectModal()}
					class="px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container hover:border-primary/40 hover:text-primary text-on-surface cursor-pointer transition-colors whitespace-nowrap"
				>
					Connect USB-C Hardware
				</button>
			</div>
		</div>
	{/if}
</div>
</WindowFrame>
