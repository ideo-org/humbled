<script lang="ts">
	import { onMount } from 'svelte';
	import { fade, fly } from 'svelte/transition';
	import ChallengeGrid from '#lib/components/ChallengeGrid.svelte';
	import DirectionPad from '#lib/components/DirectionPad.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import WindowFrame from '#lib/components/WindowFrame.svelte';
	import {
		completeOnboarding,
		fetchAuthPolicy,
		fetchSignerInfo,
		generateMockChallenge
	} from '#lib/stores/api.js';
	import {
		COLOR_CATEGORIES,
		ALL_COLOR_KEYS,
		ALL_VISUAL_COLORS,
		CARDINAL_DIRECTIONS,
		contrastTextHex,
		findCvdConflicts,
		paletteStore,
		pickRandomFourColors,
		type CardinalDirection,
		type ColorCategory,
		RAINBOW_COLOR_KEYS,
		EXTENDED_COLOR_KEYS,
		hexToRgb,
		rgbToHex,
		normalizeHex
	} from '#lib/stores/palette.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import { relayStore } from '#lib/stores/relay.svelte.js';
	import type { ChallengeData, Direction, SignerInfo } from '#lib/types/protocol.js';

	type StepNum = 1 | 2 | 3 | 4;

	let step = $state<StepNum>(1);
	let isRelayOnline = $state<boolean | null>(null);
	let backendOnboarded = $state<boolean>(false);
	let signerInfo = $state<SignerInfo | null>(null);

	// Step 1: Color Selection (ephemeral in-memory only; never stored in localStorage)
	let colorShufflePulse = $state<number>(0);
	let selectedCategory = $state<ColorCategory>('rainbow');
	let showAllColors = $state<boolean>(false);
	let cvdSafeMode = $state<boolean>(false);
	const cvdConflicts = $derived(cvdSafeMode ? findCvdConflicts(paletteStore.selectedColors) : []);
	let draftCustomHex = $state<string>('#64748B');
	let draftCustomName = $state<string>('');
	let draftCustomRgb = $derived.by(() => {
		const [r, g, b] = hexToRgb(draftCustomHex);
		return { r, g, b };
	});
	// Category filter for progressive disclosure
	const visibleColorKeys = $derived.by(() => {
		if (showAllColors) {
			// Show all 16 colors + custom
			return [...RAINBOW_COLOR_KEYS, ...EXTENDED_COLOR_KEYS, ...paletteStore.customColors.map((c) => c.key)];
		}
		// Show only selected category
		const categoryKeys = [...COLOR_CATEGORIES[selectedCategory].keys];
		// Include any custom colors user added
		const customKeys = paletteStore.customColors.map((c) => c.key);
		return [...categoryKeys, ...customKeys];
	});

	// Step 2: One-Time Memorized Direction Legend
	let legendSpinCount = $state<number>(0);

	// Step 3: Password + Single Key Identity
	let passwordInput = $state<string>(import.meta.env.DEV ? '1' : '');
	let showPassword = $state<boolean>(false);
	let sshMinRounds = $state<number>(2);
	let roundTimeoutSecs = $state<number>(30);
	let decoyRoundsEnabled = $state<boolean>(true);
	let keyComment = $state<string>('enterprise@humbled-chip');

	// Step 4: Live Whole-Password Crack Verification & Seal
	let crackActive = $state<boolean>(false);
	let crackRound = $state<number>(1);
	let crackFailedDuringRun = $state<boolean>(false);
	let crackCompleted = $state<boolean>(false);
	let crackChallenge = $state<ChallengeData | null>(null);
	let crackExpected = $state<Direction>('U');
	let crackSelected = $state<Direction | null>(null);
	let crackFeedback = $state<{ ok: boolean; msg: string } | null>(null);

	let isSealing = $state<boolean>(false);
	let sealError = $state<string | null>(null);
	let copiedField = $state<string | null>(null);

	type ClientOs = 'macos' | 'linux' | 'windows';
	function detectClientOs(): ClientOs {
		if (typeof navigator === 'undefined') return 'macos';
		const ua = `${navigator.userAgent} ${(navigator as Navigator & { userAgentData?: { platform?: string } }).userAgentData?.platform || navigator.platform || ''}`.toLowerCase();
		if (ua.includes('win')) return 'windows';
		if (ua.includes('linux')) return 'linux';
		return 'macos';
	}
	let selectedOs = $state<ClientOs>(detectClientOs());
	const sshConfigSnippet = $derived(
		selectedOs === 'windows'
			? 'Host *\n    IdentityAgent \\\\.\\pipe\\humbled-ssh-agent\n    IdentityFile ~/.ssh/humbled.pub\n    IdentitiesOnly yes'
			: 'Host *\n    IdentityAgent /tmp/humbled-ssh-agent.sock\n    IdentityFile ~/.ssh/humbled.pub\n    IdentitiesOnly yes'
	);

	const isPhysicalMode = $derived(deviceStore.isHardwareOrSimulator);
	const isBleBlocked = false;
	const isAlreadySealed = $derived(
		isPhysicalMode
			? backendOnboarded
			: backendOnboarded || paletteStore.wasmOnboarded || Boolean(paletteStore.onboardingSeal?.sealed)
	);
	const hasFourColors = $derived(paletteStore.selectedColors.length === 4);
	const hasAllDirections = $derived(
		CARDINAL_DIRECTIONS.every((d) => Boolean(paletteStore.directionToColor[d])) &&
			new Set(CARDINAL_DIRECTIONS.map((d) => paletteStore.directionToColor[d])).size === 4
	);
	const passwordChars = $derived(Array.from(passwordInput));
	const isPasswordValid = $derived(passwordChars.length >= 1 && passwordChars.length <= 64);
	const verifyTotalRounds = $derived(Math.max(2, passwordChars.length));

	// Live 1P* Brute-Force & Activity Monitor Preview (mirrors services/signer ExponentialThrottle)
	function computeExponentialRounds(baseRounds: number, failures: number): number {
		const clampedBase = Math.max(1, Math.min(30, baseRounds));
		if (failures <= 0) return clampedBase;
		const penalty = Math.pow(2, Math.min(failures, 6)) - 1;
		return Math.min(30, clampedBase + penalty);
	}

	function computeThrottleBackoffSecs(failures: number): number {
		if (failures <= 0) return 2;
		return Math.min(60, 2 * Math.pow(2, Math.min(failures, 6)));
	}

	function formatApproxDuration(seconds: number): string {
		if (!Number.isFinite(seconds) || seconds >= 3.1536e16) return '> 1B years';
		if (seconds < 60) return `${Math.max(1, Math.round(seconds))}s`;
		const mins = seconds / 60;
		if (mins < 60) return `${mins.toFixed(1)} min`;
		const hours = mins / 60;
		if (hours < 24) return `${hours.toFixed(1)} hrs`;
		const days = hours / 24;
		if (days < 365) return `${days.toFixed(1)} days`;
		const years = days / 365;
		if (years < 1000) return `${years.toFixed(1)} years`;
		if (years < 1e6) return `${(years / 1000).toFixed(1)}k years`;
		if (years < 1e9) return `${(years / 1e6).toFixed(1)}M years`;
		return `${(years / 1e9).toFixed(1)}B+ years`;
	}

	function formatCombinationCount(n: number): string {
		if (n < 1000) return n.toFixed(0);
		if (n < 1e6) return `${(n / 1e3).toFixed(1)}K`;
		if (n < 1e9) return `${(n / 1e6).toFixed(1)}M`;
		if (n < 1e12) return `${(n / 1e9).toFixed(1)}B`;
		if (n < 1e15) return `${(n / 1e12).toFixed(1)}T`;
		return n.toExponential(2);
	}

	const effectiveBaseRounds = $derived(
		Math.min(30, Math.max(sshMinRounds, Math.max(1, passwordChars.length)))
	);

	const escalationTimeline = $derived.by(() => {
		const failCounts = [0, 1, 2, 3, 4, 5, 10];
		return failCounts.map((f) => {
			const rounds = computeExponentialRounds(effectiveBaseRounds, f);
			const backoffSecs = computeThrottleBackoffSecs(f);
			const lockoutSecs = f >= 20 ? 3600 : f >= 10 ? 900 : 0;
			const sessionWindowSecs = rounds * roundTimeoutSecs;
			return {
				failures: f,
				label: f === 10 ? '10 (Lock)' : `${f} fail${f === 1 ? '' : 's'}`,
				rounds,
				backoffSecs,
				lockoutSecs,
				sessionWindowSecs
			};
		});
	});

	const liveBruteForceStats = $derived.by(() => {
		const choicesPerRound = decoyRoundsEnabled ? 5 : 4;
		const baseCombos = Math.pow(choicesPerRound, effectiveBaseRounds);
		const escalatedRounds = computeExponentialRounds(effectiveBaseRounds, 5); // 5 fails saturates 1-char -> 30
		const escalatedCombos = Math.pow(choicesPerRound, escalatedRounds);
		// Average time per attempt once escalated: 60s throttle backoff + ~2s/round interaction + amortized 15m/10-fail & 1h/20-fail lockouts
		// 10 failures = 900s lockout (avg +90s/attempt), 20+ failures = 3600s tamper lockout (avg +180s/attempt)
		const avgSecsPerAttemptAfterEscalation = 60 + escalatedRounds * 2 + 180;
		const avgCrackSecs = (escalatedCombos / 2) * avgSecsPerAttemptAfterEscalation;
		const unthrottledBaseSecs = (baseCombos / 2) * 2;
		const firstFiveAttemptsWindowSecs =
			computeThrottleBackoffSecs(0) +
			computeThrottleBackoffSecs(1) +
			computeThrottleBackoffSecs(2) +
			computeThrottleBackoffSecs(3) +
			computeThrottleBackoffSecs(4);

		return {
			choicesPerRound,
			baseCombos,
			escalatedRounds,
			escalatedCombos,
			avgCrackSecs,
			unthrottledBaseSecs,
			firstFiveAttemptsWindowSecs,
			sessionWindowBaseSecs: effectiveBaseRounds * roundTimeoutSecs,
			sessionWindowEscalatedSecs: escalatedRounds * roundTimeoutSecs
		};
	});

	const gameTips = $derived<Record<StepNum, { badge: string; title: string; body: string }>>({
		1: {
			badge: `STEP 1 • CHOOSE 4 COLORS OUT OF ${ALL_COLOR_KEYS.length}`,
			title: 'Pick any 4 distinct hues you can easily remember.',
			body: `Your 4 colors are only your secret legend — challenge generation uses the full ${ALL_COLOR_KEYS.length}+ color pool (including extra distractor hues). The other colors mean Skip (S). Nothing is saved to browser storage.`
		},
		2: {
			badge: 'STEP 2 • MEMORIZE ONCE (NEVER STORED IN BROWSER)',
			title: 'Map your 4 colors to Up, Down, Left, and Right and memorize them.',
			body: 'Once sealed inside Baochip, this direction mapping NEVER leaves the chip and is NEVER shown again in 1P* Auth.app or Onboarding.app. Only your human memory knows it.'
		},
		3: {
			badge: 'STEP 3 • CYCLIC PASSWORDS + DECOYS',
			title: 'Short or multi-character, your length stays hidden.',
			body: '1P* indexes your secret cyclically across N rounds (e.g. "ha" across 3 rounds checks h → a → h) and injects Skip (S) decoys so eavesdroppers cannot deduce passphrase length.'
		},
		4: {
			badge: 'FINAL CHECK • SOLVE FROM MEMORY & SEAL',
			title: `Verify ${verifyTotalRounds} rounds from memory before sealing your key.`,
			body: `Use your memorized 4-color → direction mapping against the ${ALL_COLOR_KEYS.length}-hue light-canvas grid (no legend will be displayed during auth). Once sealed, your secret palette & legend stay locked inside Baochip.`
		}
	});

	async function refreshRelayStatus() {
		if (deviceStore.mode === 'disconnected' && !relayStore.apiBase) {
			isRelayOnline = false;
			return;
		}
		if (deviceStore.mode === 'wasm') {
			isRelayOnline = false;
			return;
		}
		const apiTarget = relayStore.apiBase || undefined;
		const [infoRes, policyRes] = await Promise.all([
			fetchSignerInfo(apiTarget),
			fetchAuthPolicy(apiTarget)
		]);
		if (infoRes.ok && infoRes.data) {
			signerInfo = infoRes.data;
			isRelayOnline = true;
		} else {
			isRelayOnline = false;
		}
		if (policyRes.ok && policyRes.data) {
			backendOnboarded = Boolean(policyRes.data.onboarded);
		}
	}

	onMount(async () => {
		await deviceStore.whenReady();
		await refreshRelayStatus();
	});

	$effect(() => {
		const mode = deviceStore.mode;
		const api = relayStore.apiBase;
		if (mode === 'local' || mode === 'ble' || (mode !== 'wasm' && Boolean(api))) {
			void refreshRelayStatus();
		}
	});

	function pickFourRandom() {
		colorShufflePulse++;
		// Pick from currently visible category or all colors
		const pool = showAllColors 
			? [...ALL_COLOR_KEYS]
			: [...COLOR_CATEGORIES[selectedCategory].keys];
		// Shuffle and pick 4
		for (let i = pool.length - 1; i > 0; i--) {
			const j = Math.floor(Math.random() * (i + 1));
			[pool[i], pool[j]] = [pool[j], pool[i]];
		}
		paletteStore.setSelectedFour(pool.slice(0, 4));
	}

	function handleRgbChange(channel: 'r' | 'g' | 'b', value: string) {
		const num = Math.max(0, Math.min(255, parseInt(value) || 0));
		const newRgb = { ...draftCustomRgb, [channel]: num };
		draftCustomHex = rgbToHex(newRgb.r, newRgb.g, newRgb.b);
	}

	function handleAddCustomColor() {
		paletteStore.addCustomColor(draftCustomName, draftCustomHex);
		draftCustomName = '';
		draftCustomHex = '#64748B';
	}

	function shuffleDirections() {
		legendSpinCount++;
		paletteStore.shuffleDirectionMapping();
	}

	const dirInfo: Record<Direction, { label: string; arrow: string }> = {
		U: { label: 'Up', arrow: '↑' },
		D: { label: 'Down', arrow: '↓' },
		L: { label: 'Left', arrow: '←' },
		R: { label: 'Right', arrow: '→' },
		S: { label: 'Skip', arrow: '⏭' }
	};

	function buildCrackRound(roundNum: number) {
		const chars = passwordChars.length > 0 ? passwordChars : ['K'];
		const target = chars[(roundNum - 1) % chars.length];
		const mock = generateMockChallenge({
			secretChar: target,
			timeoutSecs: roundTimeoutSecs * verifyTotalRounds,
			customLegend: paletteStore.colorToDirection,
			customColors: { ...paletteStore.hexMap }
		});
		mock.challenge.colors = { ...paletteStore.hexMap };
		mock.challenge.round = roundNum;
		mock.challenge.total_rounds = verifyTotalRounds;
		crackChallenge = mock.challenge;
		crackExpected = mock.correctDirection;
		crackSelected = null;
	}

	function startCrackChallenge() {
		crackActive = true;
		crackRound = 1;
		crackFailedDuringRun = false;
		crackCompleted = false;
		crackFeedback = null;
		buildCrackRound(1);
	}

	function submitCrackRound() {
		if (!crackSelected) return;
		const roundOk = crackSelected === crackExpected;
		const nextFailed = crackFailedDuringRun || !roundOk;

		if (crackRound < verifyTotalRounds) {
			crackFailedDuringRun = nextFailed;
			const next = crackRound + 1;
			crackFeedback = {
				ok: true,
				msg: `Round ${crackRound} locked in. Preparing round ${next} of ${verifyTotalRounds}...`
			};
			crackRound = next;
			buildCrackRound(next);
			return;
		}

		// Defer verdict until final round just like hardened 1P* protocol!
		if (nextFailed) {
			crackFeedback = {
				ok: false,
				msg: `Authentication failed across ${verifyTotalRounds} rounds — verify your memorized 4-color legend and passphrase, then try again.`
			};
			crackRound = 1;
			crackFailedDuringRun = false;
			buildCrackRound(1);
		} else {
			crackCompleted = true;
			crackFeedback = {
				ok: true,
				msg: `Cracked all ${verifyTotalRounds}/${verifyTotalRounds} rounds from memory! Ready to seal device.`
			};
		}
	}

	async function handleCompleteOnboarding() {
		if (!isPasswordValid) {
			sealError = 'Enter a secret passphrase between 1 and 64 characters.';
			return;
		}
		if (!hasFourColors) {
			sealError = 'Select exactly 4 distinct colors in Step 1 before sealing.';
			return;
		}
		sealError = null;
		isSealing = true;

		const sealedLegend = { ...paletteStore.colorToDirection };
		if (deviceStore.mode === 'ble') {
			isSealing = false;
			sealError =
				'Physical Baochip onboarding requires a direct USB-C connection (humbled-signer --hardware). Wireless BLE only supports signing after onboarding.';
			return;
		}
		const useHardwareRelay =
			deviceStore.isLocalRelay ||
			(deviceStore.mode !== 'wasm' && (isRelayOnline === true || Boolean(relayStore.apiBase)));

		if (useHardwareRelay) {
			const res = await completeOnboarding(
				{
					password: passwordInput,
					ssh_min_rounds: sshMinRounds,
					decoy_rounds_enabled: decoyRoundsEnabled,
					key_comment: keyComment.trim() || 'enterprise@humbled-chip',
					legend: sealedLegend,
					palette_colors: { ...paletteStore.hexMap },
					round_timeout_secs: roundTimeoutSecs,
					cvd_safe: cvdSafeMode
				},
				relayStore.apiBase
			);
			isSealing = false;
			if (!res.ok || !res.data) {
				sealError = res.error || 'Hardware enclave rejected onboarding request.';
				return;
			}
			backendOnboarded = true;
			signerInfo = {
				...(signerInfo ?? {}),
				public_key: res.data.public_key
			};
			// Immediately wipe passphrase & secret legend from browser memory
			passwordInput = '';
			crackChallenge = null;
			paletteStore.sealOnboarding({
				sealed: true,
				sealedAt: new Date().toISOString(),
				fingerprint: res.data.public_key.fingerprint,
				authorizedKeysLine: res.data.public_key.authorized_keys_line,
				sshMinRounds: res.data.policy.ssh_min_rounds,
				decoyRoundsEnabled: res.data.policy.decoy_rounds_enabled,
				roundTimeoutSecs: res.data.policy.round_timeout_secs ?? roundTimeoutSecs
			});
			return;
		}

		// No local relay attached: execute real Rust WASM enclave onboarding (ephemeral browser Ed25519)
		if (deviceStore.mode !== 'wasm') {
			await deviceStore.connectWasm();
		}
		const wasmRes = await completeOnboarding({
			password: passwordInput,
			ssh_min_rounds: sshMinRounds,
			decoy_rounds_enabled: decoyRoundsEnabled,
			key_comment: keyComment.trim() || 'wasm-sim@humbled-enclave',
			legend: sealedLegend,
			round_timeout_secs: roundTimeoutSecs,
			cvd_safe: cvdSafeMode
		});
		isSealing = false;
		if (!wasmRes.ok || !wasmRes.data) {
			sealError = wasmRes.error || 'WASM enclave rejected onboarding request.';
			return;
		}
		backendOnboarded = true;
		signerInfo = {
			...(signerInfo ?? {}),
			public_key: wasmRes.data.public_key
		};
		// Immediately wipe passphrase & secret legend from browser memory
		passwordInput = '';
		crackChallenge = null;
		paletteStore.sealOnboarding(
			{
				sealed: true,
				sealedAt: new Date().toISOString(),
				fingerprint: wasmRes.data.public_key.fingerprint,
				authorizedKeysLine: wasmRes.data.public_key.authorized_keys_line,
				sshMinRounds: wasmRes.data.policy.ssh_min_rounds,
				decoyRoundsEnabled: wasmRes.data.policy.decoy_rounds_enabled,
				roundTimeoutSecs: wasmRes.data.policy.round_timeout_secs ?? roundTimeoutSecs
			},
			{ persistWasm: true }
		);
	}

	function copyText(value: string, id: string) {
		if (!value) return;
		navigator.clipboard.writeText(value);
		copiedField = id;
		setTimeout(() => {
			if (copiedField === id) copiedField = null;
		}, 1800);
	}

	function downloadPublicKey(value: string) {
		if (!value || typeof document === 'undefined') return;
		const blob = new Blob([`${value.trim()}\n`], { type: 'text/plain;charset=utf-8' });
		const url = URL.createObjectURL(blob);
		const a = document.createElement('a');
		a.href = url;
		a.download = 'humbled.pub';
		document.body.appendChild(a);
		a.click();
		a.remove();
		URL.revokeObjectURL(url);
		copiedField = 'download-pub';
		setTimeout(() => {
			if (copiedField === 'download-pub') copiedField = null;
		}, 1800);
	}

	const sealedPubKey = $derived(
		signerInfo?.public_key?.authorized_keys_line ||
			(deviceStore.mode === 'wasm' ? deviceStore.authorizedKeysLine : '') ||
			paletteStore.onboardingSeal?.authorizedKeysLine ||
			''
	);
	const sealedFingerprint = $derived(
		signerInfo?.public_key?.fingerprint ||
			(deviceStore.mode === 'wasm' ? deviceStore.fingerprint : '') ||
			paletteStore.onboardingSeal?.fingerprint ||
			''
	);
</script>

<svelte:head>
	<title>Humbled — One-Time Hardware Onboarding</title>
</svelte:head>

<WindowFrame
	title="Onboarding.app"
	subtitle="1P* Key Sealing"
	badge={isAlreadySealed ? 'DISABLED · ALREADY COMPLETED' : `STEP ${step} / 4`}
>
<div class="w-full space-y-6 py-1">
	{#if isAlreadySealed}
		<!-- One-Time Onboarding Complete & Permanently Disabled View (No reset, no secret palette/legend) -->
		<section
			in:fly={{ y: 12, duration: 260 }}
			data-testid="onboarding-completed-disabled"
			class="rounded-2xl border border-outline-variant/70 bg-surface-container-low p-6 sm:p-8 shadow-2xl space-y-6"
		>
			<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-outline-variant/40 pb-5">
				<div class="flex items-start gap-4">
					<div class="h-12 w-12 rounded-xl bg-surface-container border border-outline-variant/60 flex items-center justify-center text-primary shrink-0">
						<Icon name="lock" class="w-6 h-6" />
					</div>
					<div class="space-y-1">
						<span class="text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
							Write-Once Provisioning Disabled • Already Completed
						</span>
						<h2 class="text-xl sm:text-2xl font-bold tracking-tight text-on-surface">
							Onboarding Already Completed
						</h2>
						<p class="text-xs text-on-surface-variant leading-relaxed">
							Onboarding runs strictly once per device and is now disabled. Your 1P* passphrase, 4-color selection, and direction mapping are sealed inside {isPhysicalMode ? 'Baochip silicon' : 'WASM enclave lock'} — users cannot reset, edit, or replay onboarding from this app.
						</p>
					</div>
				</div>

				<div class="flex items-center gap-2 shrink-0">
					<a
						href="/oauth/device"
						class="px-4 py-2.5 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold flex items-center gap-2 transition-colors"
					>
						<Icon name="pin" class="w-4 h-4" />
						<span>Authorize Device</span>
					</a>
				</div>
			</div>

			<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
				<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-2.5">
					<div class="flex items-center justify-between text-[11px] font-mono text-on-surface-variant gap-2">
						<span class="uppercase tracking-wider">Single SSH Public Key</span>
						<div class="flex items-center gap-3">
							<button
								type="button"
								onclick={() => downloadPublicKey(sealedPubKey)}
								disabled={!sealedPubKey}
								class="text-primary hover:underline cursor-pointer disabled:opacity-45"
							>
								{copiedField === 'download-pub' ? 'Downloaded!' : 'Download humbled.pub'}
							</button>
							<button
								type="button"
								onclick={() => copyText(sealedPubKey, 'pub')}
								class="text-primary hover:underline cursor-pointer"
							>
								{copiedField === 'pub' ? 'Copied!' : 'Copy authorized_keys'}
							</button>
						</div>
					</div>
					<p class="font-mono text-xs text-primary break-all">{sealedFingerprint}</p>
					<pre class="p-2.5 rounded-lg bg-surface-container text-[11px] font-mono text-on-surface overflow-x-auto">{sealedPubKey || 'Configured inside hardware enclave'}</pre>
				</div>

				<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/60 space-y-3 flex flex-col justify-between">
					<div class="space-y-2">
						<div class="flex items-center gap-2 text-[11px] font-mono uppercase tracking-wider text-on-surface">
							<Icon name="verified" class="w-4 h-4 text-primary shrink-0" />
							<span>Onboarding Disabled • Secrets Non-Exportable</span>
						</div>
						<p class="text-xs text-on-surface-variant leading-relaxed">
							Your 4 chosen colors, <code class="font-mono text-on-surface">U / D / L / R</code> legend, and passphrase never leave the enclave after sealing. Only your non-secret completion status is retained.
						</p>
					</div>
					<div class="text-[11px] font-mono text-outline border-t border-outline-variant/40 pt-2 space-y-1">
						<div>Secret material in browser storage: <span class="text-primary font-semibold">0 bytes</span></div>
						{#if !isPhysicalMode}
							<div class="text-on-surface-variant">
								Browser WASM note: keys live in ephemeral RAM (a page reload issues a fresh WASM identity, while Onboarding.app remains permanently locked).
							</div>
						{/if}
					</div>
				</div>
			</div>

			<!-- Post-Seal Ready-to-Use SSH & Public Key Guide -->
			<div
				data-testid="onboarding-usage-guide"
				class="rounded-2xl border border-primary/35 bg-surface-container-lowest p-5 sm:p-6 space-y-5"
			>
				<div class="flex flex-wrap items-center justify-between gap-2 border-b border-outline-variant/40 pb-3">
					<div class="space-y-0.5">
						<span class="text-[11px] font-mono uppercase tracking-wider text-primary font-semibold">
							Next Steps • Ready to Connect
						</span>
						<h3 class="text-base sm:text-lg font-bold text-on-surface">
							How to Use Your New Hardware SSH Key
						</h3>
					</div>
					<span class="text-[11px] font-mono text-on-surface-variant">
						2 ways to authenticate with OpenSSH
					</span>
				</div>

				<!-- Step A: Server authorized_keys -->
				<div class="p-4 rounded-xl border border-outline-variant/60 bg-surface-container-low space-y-2.5">
					<div class="flex flex-wrap items-center justify-between gap-2">
						<span class="text-xs font-mono font-bold text-on-surface">
							1. Add Your Public Key to Any Server You SSH Into
						</span>
						<button
							type="button"
							onclick={() =>
								copyText(
									`mkdir -p ~/.ssh && chmod 700 ~/.ssh && echo '${sealedPubKey || '<YOUR_PUBLIC_KEY>'}' >> ~/.ssh/authorized_keys && chmod 600 ~/.ssh/authorized_keys`,
									'auth-cmd'
								)}
							class="text-[11px] font-mono text-primary hover:underline cursor-pointer"
						>
							{copiedField === 'auth-cmd' ? 'Copied server command!' : 'Copy server setup command'}
						</button>
					</div>
					<p class="text-xs text-on-surface-variant leading-relaxed">
						Most servers will reject SSH until they trust your newly minted hardware public key. Paste your public key above into <code class="font-mono text-on-surface">~/.ssh/authorized_keys</code> on your remote host (or GitHub/GitLab SSH Keys).
					</p>
				</div>

				<!-- Step B: Two Ways to Use SSH -->
				<div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
					<!-- Way 1: humbled ssh -->
					<div class="p-4 rounded-xl border border-primary/40 bg-primary/[0.04] space-y-3 flex flex-col justify-between">
						<div class="space-y-2">
							<div class="flex items-center justify-between gap-2">
								<span class="text-xs font-mono font-bold text-primary uppercase tracking-wider">
									Way 1 · humbled ssh (Zero Config)
								</span>
								<button
									type="button"
									onclick={() => copyText('humbled daemon\nhumbled ssh user@your-server', 'way1')}
									class="text-[11px] font-mono text-primary hover:underline cursor-pointer"
								>
									{copiedField === 'way1' ? 'Copied!' : 'Copy commands'}
								</button>
							</div>
							<p class="text-xs text-on-surface-variant leading-relaxed">
								No <code class="font-mono text-on-surface">~/.ssh/config</code> edits required. Start the hardware daemon once, then run <code class="font-mono text-on-surface">humbled ssh</code> — the 6-digit approval code prints right in your terminal:
							</p>
							<pre class="p-3 rounded-lg bg-surface-container border border-outline-variant/50 text-[11px] font-mono text-on-surface overflow-x-auto">humbled daemon
humbled ssh user@your-server</pre>
						</div>
						<p class="text-[11px] font-mono text-on-surface-variant">
							Use <code class="text-on-surface">humbled start</code> instead if you prefer foreground logs, and <code class="text-on-surface">humbled stop</code> to stop.
						</p>
					</div>

					<!-- Way 2: Direct ssh via IdentityAgent -->
					<div class="p-4 rounded-xl border border-outline-variant/60 bg-surface-container-low space-y-3 flex flex-col justify-between">
						<div class="space-y-2">
							<div class="flex flex-wrap items-center justify-between gap-2">
								<span class="text-xs font-mono font-bold text-on-surface uppercase tracking-wider">
									Way 2 · Direct ssh (IdentityAgent)
								</span>
								<div class="flex items-center gap-2.5">
									<label class="inline-flex items-center gap-1.5 text-[11px] font-mono text-on-surface-variant">
										<span>Your OS</span>
										<select
											aria-label="Your OS"
											bind:value={selectedOs}
											class="rounded-md border border-outline-variant/70 bg-surface-container px-2 py-0.5 text-[11px] font-mono text-on-surface cursor-pointer focus:outline-none focus:border-primary"
										>
											<option value="macos">macOS</option>
											<option value="linux">Linux</option>
											<option value="windows">Windows</option>
										</select>
									</label>
									<button
										type="button"
										onclick={() => copyText(sshConfigSnippet, 'way2')}
										class="text-[11px] font-mono text-primary hover:underline cursor-pointer"
									>
										{copiedField === 'way2' ? 'Copied config!' : 'Copy SSH config'}
									</button>
								</div>
							</div>
							<div class="p-3 rounded-lg bg-surface-container/70 border border-outline-variant/40 space-y-2">
								<div class="text-[11px] font-mono uppercase tracking-wider text-on-surface-variant">
									Save {selectedOs === 'windows' ? '%USERPROFILE%\\.ssh\\humbled.pub' : '~/.ssh/humbled.pub'} (pick one)
								</div>
								<ul class="text-xs text-on-surface-variant space-y-1.5 list-disc pl-4">
									<li>
										<strong class="text-on-surface">Option 1 (Automatic):</strong> Restart <code class="font-mono text-on-surface">humbled start</code> — <code class="font-mono text-on-surface">humbled-agent</code> automatically exports <code class="font-mono text-on-surface">{selectedOs === 'windows' ? '%USERPROFILE%\\.ssh\\humbled.pub' : '~/.ssh/humbled.pub'}</code>.
									</li>
									<li>
										<strong class="text-on-surface">Option 2 (Manual):</strong>
										<button
											type="button"
											onclick={() => downloadPublicKey(sealedPubKey)}
											disabled={!sealedPubKey}
											class="text-primary font-mono hover:underline cursor-pointer disabled:opacity-45"
										>
											{copiedField === 'download-pub' ? 'Downloaded humbled.pub!' : 'Download humbled.pub'}
										</button>
										and put it at <code class="font-mono text-on-surface">{selectedOs === 'windows' ? '%USERPROFILE%\\.ssh\\humbled.pub' : '~/.ssh/humbled.pub'}</code>.
									</li>
								</ul>
							</div>
							<p class="text-xs text-on-surface-variant leading-relaxed">
								Then add this to <code class="font-mono text-on-surface">{selectedOs === 'windows' ? '%USERPROFILE%\\.ssh\\config' : '~/.ssh/config'}</code>:
							</p>
							<pre class="p-3 rounded-lg bg-surface-container border border-outline-variant/50 text-[11px] font-mono text-on-surface overflow-x-auto">{sshConfigSnippet}</pre>
						</div>
						<p class="text-[11px] font-mono text-on-surface-variant">
							<code class="text-on-surface">humbled.pub</code> only selects your Baochip key; the private key never leaves the chip.
						</p>
					</div>
				</div>
			</div>

			<div class="flex flex-wrap items-center justify-between gap-3 pt-3 border-t border-outline-variant/40 text-xs text-on-surface-variant">
				<span>
					Onboarding flow is locked (already completed) and cannot be reset by users.
				</span>
				<a href="/" class="text-primary font-mono hover:underline">← Back to Overview</a>
			</div>
		</section>
	{:else}
		<!-- Header & Animated Stepper -->
		<div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 border-b border-outline-variant/40 pb-5">
			<div class="space-y-1.5">
				<div class="inline-flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
					<Icon name="verified" class="w-3.5 h-3.5" />
					<span>One-Time Enterprise Provisioning</span>
				</div>
				<h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-on-surface">
					Initialize Your Dabao Key
				</h2>
				<p class="text-xs sm:text-sm text-on-surface-variant">
					Pick 4 colors from {ALL_COLOR_KEYS.length}, memorize your direction legend, set your 1P* passphrase, and seal them into Baochip once.
				</p>
			</div>

			<div class="flex items-center gap-1.5 font-mono text-xs shrink-0" aria-label="Onboarding progress">
				{#each [
					{ n: 1 as StepNum, label: 'Colors' },
					{ n: 2 as StepNum, label: 'Legend' },
					{ n: 3 as StepNum, label: 'Secret' },
					{ n: 4 as StepNum, label: 'Verify & Seal' }
				] as item (item.n)}
					<button
						type="button"
						onclick={() => (step = item.n)}
						class="px-3 py-1.5 rounded-lg border transition-all cursor-pointer flex items-center gap-1.5 {step === item.n
							? 'bg-primary-container text-on-primary-container border-primary font-bold shadow-lg shadow-primary/15'
							: step > item.n
								? 'bg-primary/10 text-primary border-primary/30'
								: 'bg-surface-container-low text-on-surface-variant border-outline-variant/50'}"
					>
						<span>{item.n}.</span>
						<span class="hidden sm:inline">{item.label}</span>
					</button>
				{/each}
			</div>
		</div>

		<!-- Animated Tip Banner -->
		{#key step}
			{@const tip = gameTips[step]}
			<div
				in:fly={{ y: -8, duration: 220 }}
				class="rounded-xl border border-primary/35 bg-gradient-to-r from-primary/10 via-surface-container-low to-surface-container-low p-4 flex items-start gap-3.5 shadow-md"
			>
				<div class="h-8 w-8 rounded-lg bg-primary/15 border border-primary/35 flex items-center justify-center text-primary shrink-0">
					<Icon name="developer_board" class="w-4 h-4" />
				</div>
				<div class="space-y-0.5">
					<div class="text-[10px] font-mono uppercase tracking-[0.18em] text-primary font-bold">
						{tip.badge}
					</div>
					<div class="text-xs font-semibold text-on-surface">{tip.title}</div>
					<p class="text-xs text-on-surface-variant leading-relaxed">{tip.body}</p>
				</div>
			</div>
		{/key}

		<!-- Step Card -->
		<div class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-7 shadow-2xl">
			{#if step === 1}
				<div in:fade={{ duration: 180 }} class="space-y-5">
					<div class="flex flex-wrap items-center justify-between gap-3">
						<div class="space-y-1">
							<h3 class="text-sm font-bold font-mono uppercase tracking-wider text-on-surface">
								1. Pick Any 4 Colors From the {ALL_COLOR_KEYS.length}-Hue Grid
							</h3>
							<p class="text-xs text-on-surface-variant">
								Selected: <strong class="text-primary font-mono">{paletteStore.selectedColors.length} / 4</strong>.
								All {ALL_COLOR_KEYS.length} colors appear uniformly during challenges; only you know your 4 active colors.
							</p>
						</div>
						<button
							type="button"
							onclick={pickFourRandom}
							class="px-3.5 py-2 rounded-xl bg-primary/15 hover:bg-primary/25 border border-primary/40 text-primary font-mono text-xs font-semibold transition-all cursor-pointer flex items-center gap-1.5 active:scale-95 shrink-0"
						>
							<span>↻ Pick 4 Random Colors</span>
						</button>
					</div>

					<!-- Category Filter Bar -->
					<div class="flex flex-wrap items-center gap-2 p-3 rounded-xl border border-slate-200 bg-white">
						{#each Object.entries(COLOR_CATEGORIES) as [catKey, catInfo] (catKey)}
							<button
								type="button"
								onclick={() => {
									selectedCategory = catKey as ColorCategory;
									showAllColors = false;
								}}
								class="px-3 py-1.5 rounded-lg border text-xs font-mono font-semibold transition-all cursor-pointer flex items-center gap-1.5 {selectedCategory === catKey && !showAllColors
									? 'bg-primary text-white border-primary shadow-sm'
									: 'bg-slate-50 border-slate-200 text-slate-700 hover:border-slate-400'}"
							>
								<span>{catInfo.label}</span>
							</button>
						{/each}
						<div class="ml-auto flex items-center gap-2">
							<label class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border text-xs font-mono font-semibold cursor-pointer transition-all {cvdSafeMode
								? 'bg-emerald-600 text-white border-emerald-600 shadow-sm'
								: 'bg-slate-50 border-slate-200 text-slate-700 hover:border-slate-400'}">
								<input
									type="checkbox"
									bind:checked={cvdSafeMode}
									onchange={() => {
										if (cvdSafeMode) {
											selectedCategory = 'cvdSafe';
											showAllColors = false;
										}
									}}
									class="sr-only"
								/>
								<span>♿ Color Blind Safe Mode {cvdSafeMode ? 'ON' : 'OFF'}</span>
							</label>
							<button
								type="button"
								onclick={() => (showAllColors = !showAllColors)}
								class="px-3 py-1.5 rounded-lg border text-xs font-mono font-semibold transition-all cursor-pointer flex items-center gap-1.5 {showAllColors
									? 'bg-slate-800 text-white border-slate-800 shadow-sm'
									: 'bg-slate-50 border-slate-200 text-slate-700 hover:border-slate-400'}"
							>
								<span>📋 All {ALL_COLOR_KEYS.length} Hues</span>
							</button>
						</div>
					</div>

					{#if cvdSafeMode}
						<div class="p-3 rounded-xl border border-emerald-300 bg-emerald-50 text-xs font-mono text-emerald-950 space-y-1">
							<div class="font-bold">♿ Color-Blind-Safe Evaluation Enabled (Full {ALL_COLOR_KEYS.length}+ Hue Grid Preserved)</div>
							<p class="text-[11px] text-emerald-900">
								All {ALL_COLOR_KEYS.length}+ hues still render uniformly during challenges so attackers never get a palette-size clue, while your target character is never placed on a Skip color confusable with your 4 legend hues.
							</p>
							{#if cvdConflicts.length > 0}
								<p class="text-[11px] font-bold text-amber-700">
									⚠ Confusable active colors selected ({cvdConflicts.join(', ')}). Pick 4 mutually distinct hues from the Color Blind Safe tab.
								</p>
							{/if}
						</div>
					{/if}

					<!-- Light-Background Color Picker for Clear Color Perception -->
					{#key colorShufflePulse + selectedCategory + showAllColors}
						<div
							in:fade={{ duration: 150 }}
							class="rounded-2xl border border-slate-200 bg-[#f8fafc] text-slate-900 p-4 sm:p-5 shadow-inner space-y-4"
						>
							<div class="flex flex-wrap items-center justify-between gap-2 text-[11px] font-mono text-slate-600">
								<span>
									{#if showAllColors}
										📋 Full 16-Hue Palette
									{:else}
										{COLOR_CATEGORIES[selectedCategory].label} — {COLOR_CATEGORIES[selectedCategory].description}
									{/if}
								</span>
								<div class="flex flex-wrap items-center gap-1.5">
									{#each paletteStore.selectedColors as sKey (sKey)}
										{@const sMeta = paletteStore.getColorMeta(sKey)}
										{#if sMeta}
											<span
												class="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[10px] font-bold shadow-sm"
												style="background-color: {sMeta.hex}; color: {contrastTextHex(sMeta.hex)};"
											>
												{sMeta.name}
											</span>
										{/if}
									{/each}
								</div>
							</div>

							<div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
								{#each visibleColorKeys as colorKey (colorKey)}
									{@const meta = paletteStore.getColorMeta(colorKey) || ALL_VISUAL_COLORS.yellow}
									{@const activeHex = meta.hex}
									{@const selected = paletteStore.selectedColors.includes(colorKey)}
									<button
										type="button"
										onclick={() => paletteStore.toggleColorSelection(colorKey)}
										aria-pressed={selected}
										class="p-3 rounded-xl border-2 text-left transition-all cursor-pointer flex items-center gap-3 bg-white hover:shadow-md active:scale-[0.98] {selected
											? 'ring-2 ring-offset-1 shadow-md scale-[1.01]'
											: 'border-slate-200 hover:border-slate-400 opacity-95'}"
										style={selected
											? `border-color: ${activeHex}; --tw-ring-color: ${activeHex};`
											: ''}
									>
										<span
											class="h-9 w-9 rounded-lg shrink-0 flex items-center justify-center font-bold text-sm shadow-sm border border-black/10"
											style="background-color: {activeHex}; color: {contrastTextHex(activeHex)};"
										>
											{selected ? '✓' : ''}
										</span>
										<div class="min-w-0 flex-1">
											<div class="text-xs font-mono font-bold truncate" style="color: {meta.textHex};">
												{meta.name}
											</div>
											<div class="text-[10px] font-mono text-slate-500">
												{selected ? 'Selected' : activeHex}
											</div>
										</div>
									</button>
								{/each}

								<!-- Enhanced Custom Color Builder -->
								<div class="p-3 rounded-xl border-2 border-dashed border-slate-300 bg-white/80 flex flex-col gap-3 col-span-2 sm:col-span-4">
									<div class="text-xs font-mono font-bold text-slate-700">🎨 Custom Color Builder</div>
									<div class="grid grid-cols-2 sm:grid-cols-5 gap-2">
										<!-- Color Picker + Preview -->
										<div class="flex items-center gap-2">
											<input type="color" bind:value={draftCustomHex}
												class="h-9 w-10 rounded border border-slate-300 bg-transparent p-0 cursor-pointer shrink-0" />
											<div class="h-9 w-9 rounded border border-black/10" style="background-color: {draftCustomHex};"></div>
										</div>
										<!-- Hex -->
										<div class="flex flex-col gap-0.5">
											<label class="text-[9px] font-mono text-slate-500 uppercase">Hex</label>
											<input type="text" bind:value={draftCustomHex} maxlength={7} placeholder="#64748B"
												class="px-2 py-1.5 rounded-lg border border-slate-200 bg-slate-50 text-xs font-mono text-slate-900 uppercase focus:outline-none focus:border-primary w-full" />
										</div>
										<!-- RGB -->
										<div class="flex gap-1">
											<div class="flex flex-col gap-0.5 flex-1">
												<label class="text-[9px] font-mono text-red-500">R</label>
												<input type="number" min={0} max={255} value={draftCustomRgb.r}
													oninput={(e) => handleRgbChange('r', (e.target as HTMLInputElement).value)}
													class="px-1.5 py-1.5 rounded border border-slate-200 bg-slate-50 text-xs font-mono text-center w-full" />
											</div>
											<div class="flex flex-col gap-0.5 flex-1">
												<label class="text-[9px] font-mono text-green-600">G</label>
												<input type="number" min={0} max={255} value={draftCustomRgb.g}
													oninput={(e) => handleRgbChange('g', (e.target as HTMLInputElement).value)}
													class="px-1.5 py-1.5 rounded border border-slate-200 bg-slate-50 text-xs font-mono text-center w-full" />
											</div>
											<div class="flex flex-col gap-0.5 flex-1">
												<label class="text-[9px] font-mono text-blue-600">B</label>
												<input type="number" min={0} max={255} value={draftCustomRgb.b}
													oninput={(e) => handleRgbChange('b', (e.target as HTMLInputElement).value)}
													class="px-1.5 py-1.5 rounded border border-slate-200 bg-slate-50 text-xs font-mono text-center w-full" />
											</div>
										</div>
										<!-- Name + Add -->
										<div class="flex gap-1.5">
											<input type="text" bind:value={draftCustomName} maxlength={24} placeholder="Name..."
												onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); handleAddCustomColor(); } }}
												class="flex-1 px-2 py-1.5 rounded-lg border border-slate-200 bg-slate-50 text-xs font-mono text-slate-900 focus:outline-none focus:border-primary" />
											<button type="button" onclick={handleAddCustomColor}
												class="px-2.5 py-1.5 rounded-lg bg-slate-900 hover:bg-slate-800 text-white text-xs font-mono font-semibold cursor-pointer shrink-0">+ Add</button>
										</div>
									</div>
									<div class="text-[10px] font-mono text-slate-500 flex items-center gap-2">
										<code class="bg-slate-100 px-1 rounded">{draftCustomHex.toUpperCase()}</code>
										<span>RGB({draftCustomRgb.r}, {draftCustomRgb.g}, {draftCustomRgb.b})</span>
									</div>
								</div>
							</div>
						</div>
					{/key}
				</div>
			{:else if step === 2}
				<div in:fade={{ duration: 180 }} class="space-y-6">
					<div class="space-y-1">
						<h3 class="text-sm font-bold font-mono uppercase tracking-wider text-on-surface">
							2. Assign &amp; Memorize Your 4-Color Direction Legend
						</h3>
						<p class="text-xs text-on-surface-variant">
							Manually assign each of your 4 chosen colors to <strong class="text-on-surface">Up, Down, Left, Right</strong> and memorize it. All 4 directions must be assigned before continuing.
						</p>
					</div>

					<!-- Light-Background Direction-to-Color Mapping Selector -->
					<div class="rounded-2xl border border-slate-200 bg-[#f8fafc] text-slate-900 p-4 sm:p-5 space-y-4">
						<div class="flex flex-wrap items-center justify-between gap-2 text-[11px] font-mono text-slate-600">
							<span>One-Time Human Memorization • Light Canvas</span>
							<span class="text-amber-700 font-semibold">
								{hasAllDirections ? 'All 4 directions assigned (not saved to browser storage)' : 'Select a unique color for each direction'}
							</span>
						</div>

						<div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
							{#each CARDINAL_DIRECTIONS as dir (dir)}
								{@const assignedKey = paletteStore.directionToColor[dir]}
								{@const assignedMeta = assignedKey ? paletteStore.getColorMeta(assignedKey) : undefined}
								{@const assignedHex = assignedMeta?.hex || '#CBD5E1'}
								<div
									class="p-4 rounded-xl border-2 bg-white space-y-3 shadow-sm {assignedMeta ? '' : 'border-dashed'}"
									style="border-color: {assignedHex};"
								>
									<div class="flex items-center justify-between gap-2">
										<span class="font-mono text-sm font-bold text-slate-900">
											{dirInfo[dir].arrow} {dirInfo[dir].label} ({dir})
										</span>
										{#if assignedMeta}
											<span
												class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-mono font-bold border border-black/15"
												style="background-color: {assignedHex}; color: {contrastTextHex(assignedHex)};"
											>
												<span>{assignedMeta.name}</span>
											</span>
										{:else}
											<span class="inline-flex items-center px-2.5 py-1 rounded-full text-[11px] font-mono font-semibold bg-slate-100 text-slate-500 border border-slate-200">
												Unassigned
											</span>
										{/if}
									</div>

									<div class="grid grid-cols-4 gap-1.5">
										{#each paletteStore.selectedColors as cKey (cKey)}
											{@const cMeta = paletteStore.getColorMeta(cKey) || ALL_VISUAL_COLORS.yellow}
											{@const cHex = cMeta.hex}
											{@const isAssigned = assignedKey === cKey}
											<button
												type="button"
												onclick={() => paletteStore.assignDirectionColor(dir, cKey)}
												class="px-2 py-1.5 rounded-lg border text-[11px] font-mono font-semibold flex items-center justify-center gap-1.5 cursor-pointer transition-all {isAssigned
													? 'shadow-sm'
													: 'bg-slate-50 border-slate-200 text-slate-700 hover:border-slate-400'}"
												style={isAssigned
													? `background-color: ${cHex}; border-color: ${cHex}; color: ${contrastTextHex(cHex)};`
													: ''}
												title="Assign {cMeta.name} to {dirInfo[dir].label}"
											>
												<span
													class="h-2.5 w-2.5 rounded-full shrink-0 border border-black/15"
													style="background-color: {isAssigned ? '#ffffff' : cHex};"
												></span>
												<span class="truncate">{cMeta.name}</span>
											</button>
										{/each}
									</div>
								</div>
							{/each}
						</div>

						<div class="p-3 rounded-xl border border-slate-200 bg-white flex flex-wrap items-center justify-between gap-2 text-xs font-mono text-slate-700">
							<span>All other <strong>{ALL_COLOR_KEYS.length - 4}</strong> grid hues or absent character → <strong class="text-slate-900">Skip (S)</strong></span>
							<span class="text-[11px] text-slate-500">Keypad remains color-neutral during auth</span>
						</div>
					</div>
				</div>
			{:else if step === 3}
				<div in:fade={{ duration: 180 }} class="space-y-6">
					<div class="space-y-1">
						<h3 class="text-sm font-bold font-mono uppercase tracking-wider text-on-surface">
							3. Set Secret Passphrase &amp; Single Hardware Key
						</h3>
						<p class="text-xs text-on-surface-variant">
							Your passphrase is checked cyclically across randomized rounds and never transmitted out of Baochip once sealed.
						</p>
					</div>

					<div class="grid grid-cols-1 md:grid-cols-2 gap-5">
						<div class="space-y-2">
							<label for="onboard-password" class="block text-xs font-mono uppercase tracking-wider text-on-surface-variant">
								1P* Secret Passphrase (1–64 UTF-8 Chars)
							</label>
							<div class="flex gap-2">
								<input
									id="onboard-password"
									type={showPassword ? 'text' : 'password'}
									maxlength={64}
									bind:value={passwordInput}
									placeholder="e.g. ha, K9🚀, or a phrase"
									class="flex-1 px-3.5 py-2.5 rounded-xl bg-surface-container-lowest border border-outline-variant/60 font-mono text-sm text-on-surface focus:outline-none focus:border-primary"
								/>
								<button
									type="button"
									onclick={() => (showPassword = !showPassword)}
									class="px-3 py-2 rounded-xl border border-outline-variant/60 bg-surface-container text-xs font-mono text-on-surface-variant hover:text-on-surface cursor-pointer"
								>
									{showPassword ? 'Hide' : 'Show'}
								</button>
							</div>
							<div class="flex flex-wrap items-center gap-1.5 text-[11px] font-mono">
								<span class="text-outline">Try quick presets:</span>
								{#each ['ha', 'K9🚀', 'dabao'] as sample}
									<button
										type="button"
										onclick={() => (passwordInput = sample)}
										class="px-2 py-0.5 rounded bg-surface-container border border-outline-variant/50 text-on-surface hover:border-primary/50 cursor-pointer"
									>
										{sample}
									</button>
								{/each}
								<span class="ml-auto text-primary">{passwordChars.length} {passwordChars.length === 1 ? 'char' : 'chars'}</span>
							</div>
						</div>

						<div class="space-y-2">
							<label for="onboard-key-comment" class="block text-xs font-mono uppercase tracking-wider text-on-surface-variant">
								Single Immutable SSH Key Label
							</label>
							<input
								id="onboard-key-comment"
								type="text"
								maxlength={64}
								bind:value={keyComment}
								placeholder="alice@acme.corp"
								class="w-full px-3.5 py-2.5 rounded-xl bg-surface-container-lowest border border-outline-variant/60 font-mono text-sm text-on-surface focus:outline-none focus:border-primary"
							/>
							<p class="text-[11px] text-on-surface-variant">
								One immutable Ed25519 key is minted in hardware RRAM during onboarding — no confusing multi-key switching.
							</p>
						</div>
					</div>

					<div class="grid grid-cols-1 sm:grid-cols-3 gap-3 pt-2 border-t border-outline-variant/40">
						<button
							type="button"
							onclick={() => {
								sshMinRounds = 2;
								decoyRoundsEnabled = true;
							}}
							class="p-3.5 rounded-xl border text-left cursor-pointer transition-all {sshMinRounds === 2 && decoyRoundsEnabled
								? 'border-primary bg-primary/10'
								: 'border-outline-variant/50 bg-surface-container-lowest'}"
						>
							<div class="font-mono text-xs font-bold text-primary">Variadic Standard</div>
							<div class="text-[11px] text-on-surface-variant mt-1">Starts at 2+ rounds · scales automatically with passphrase &amp; failures</div>
						</button>

						<button
							type="button"
							onclick={() => {
								sshMinRounds = 5;
								decoyRoundsEnabled = true;
							}}
							class="p-3.5 rounded-xl border text-left cursor-pointer transition-all {sshMinRounds === 5 && decoyRoundsEnabled
								? 'border-primary bg-primary/10'
								: 'border-outline-variant/50 bg-surface-container-lowest'}"
						>
							<div class="font-mono text-xs font-bold text-on-surface">High-Surveillance</div>
							<div class="text-[11px] text-on-surface-variant mt-1">5+ rounds + Skip Decoys (625x brute-force barrier)</div>
						</button>

						<div class="p-3.5 rounded-xl border border-outline-variant/50 bg-surface-container-lowest space-y-2.5">
							<label for="onboard-rounds" class="block font-mono text-[10px] uppercase text-on-surface-variant">
								Custom Min Rounds (1–30, Default 2 · Variadic)
							</label>
							<div class="flex items-center gap-2">
								<input
									id="onboard-rounds"
									type="number"
									min={1}
									max={30}
									bind:value={sshMinRounds}
									class="w-20 px-2.5 py-1 rounded bg-surface-container border border-outline-variant/60 font-mono text-xs text-on-surface"
								/>
								<label class="inline-flex items-center gap-1.5 text-[11px] font-mono text-on-surface-variant cursor-pointer">
									<input
										type="checkbox"
										bind:checked={decoyRoundsEnabled}
										class="rounded border-outline-variant/60 bg-surface-container text-primary"
									/>
									<span>Skip Decoys</span>
								</label>
							</div>
						</div>
					</div>

					<!-- Per-Round Time Period & Warnings -->
					<div class="p-4 rounded-xl border border-outline-variant/50 bg-surface-container-lowest space-y-3">
						<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
							<div>
								<label for="onboard-timeout" class="block font-mono text-xs font-bold text-on-surface">
									Challenge Time Period Per Round (10s – 60s)
								</label>
								<p class="text-[11px] text-on-surface-variant">
									Default is 30s/round (total session window: <strong class="text-primary">{sshMinRounds * roundTimeoutSecs}s</strong> for {sshMinRounds} round{sshMinRounds === 1 ? '' : 's'}).
								</p>
							</div>
							<div class="flex items-center gap-2.5 shrink-0">
								<input
									type="range"
									min={10}
									max={60}
									step={5}
									bind:value={roundTimeoutSecs}
									aria-label="Time period per round slider"
									class="w-28 accent-primary cursor-pointer"
								/>
								<input
									id="onboard-timeout"
									type="number"
									min={10}
									max={60}
									bind:value={roundTimeoutSecs}
									class="w-16 px-2 py-1 rounded bg-surface-container border border-outline-variant/60 font-mono text-xs text-primary text-center"
								/>
								<span class="font-mono text-xs text-on-surface-variant">sec</span>
							</div>
						</div>

						{#if sshMinRounds < 2}
							<div class="p-3 rounded-lg border border-amber-500/50 bg-amber-500/20 text-amber-100 text-xs font-mono leading-relaxed flex items-start gap-2">
								<Icon name="warning" class="w-4 h-4 text-amber-400 shrink-0 mt-0.5" />
								<span>
									<strong>Security Warning ({sshMinRounds} round{sshMinRounds === 1 ? '' : 's'}):</strong>
									1 fixed round carries 20% first-try random guess odds today. We recommend keeping <strong>2+ variadic rounds</strong> (auto-escalating on failures) until optional Trusted Devices &amp; Passkey binding ship.
								</span>
							</div>
						{/if}

						{#if roundTimeoutSecs < 25}
							<div class="p-3 rounded-lg border border-amber-500/50 bg-amber-500/20 text-amber-100 text-xs font-mono leading-relaxed">
								<strong>Time-Period Warning ({roundTimeoutSecs}s/round):</strong>
								Short per-round timers reduce attacker reaction time, but may expire before scanning 64-character grids under stress.
							</div>
						{/if}

						<div class="p-3 rounded-lg border border-primary/30 bg-primary/5 text-xs text-on-surface-variant leading-relaxed">
							<span class="font-mono text-primary font-semibold uppercase tracking-wider text-[10px]">Future Optional Layer (Coming Soon):</span>
							Optional <strong class="text-on-surface">Trusted Devices &amp; WebAuthn Passkeys</strong> (<strong class="text-on-surface">Add Trusted Device</strong>, wrapped local workstation secrets, or optional 2FA) will let you further lock down the chip if desired.
						</div>
					</div>

					<!-- Live 1P* Brute-Force Resistance & Activity Monitor Preview -->
					<div class="p-4 sm:p-5 rounded-2xl border border-primary/35 bg-surface-container-lowest space-y-4 shadow-sm">
						<div class="flex flex-wrap items-center justify-between gap-2">
							<div class="flex items-center gap-2">
								<span class="h-2.5 w-2.5 rounded-full bg-emerald-500 animate-pulse"></span>
								<span class="font-mono text-xs font-bold uppercase tracking-wider text-on-surface">
									Live Activity Monitor &amp; Brute-Force Resistance
								</span>
							</div>
							<span class="px-2.5 py-0.5 rounded-full bg-primary/10 border border-primary/30 text-[10px] font-mono font-semibold text-primary">
								{passwordChars.length || 1}-char • {effectiveBaseRounds}→{liveBruteForceStats.escalatedRounds} rounds
							</span>
						</div>

						<!-- Live Approx Time to Brute Force -->
						<div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
							<div class="p-3 rounded-xl border border-outline-variant/50 bg-surface-container/40 space-y-1">
								<div class="text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
									Approx. Brute-Force Time (1P* Live)
								</div>
								<div class="text-lg font-bold font-mono text-emerald-500">
									{formatApproxDuration(liveBruteForceStats.avgCrackSecs)}
								</div>
								<div class="text-[10px] font-mono text-on-surface-variant">
									{formatCombinationCount(liveBruteForceStats.escalatedCombos)} combos @ {liveBruteForceStats.escalatedRounds} rounds + lockouts
								</div>
							</div>

							<div class="p-3 rounded-xl border border-outline-variant/50 bg-surface-container/40 space-y-1">
								<div class="text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
									Exponential Round Escalation
								</div>
								<div class="text-lg font-bold font-mono text-primary">
									{effectiveBaseRounds} → {liveBruteForceStats.escalatedRounds} rounds
								</div>
								<div class="text-[10px] font-mono text-on-surface-variant">
									2^f - 1 penalty (+1, +3, +7, +15, +28) in 5 fails
								</div>
							</div>

							<div class="p-3 rounded-xl border border-outline-variant/50 bg-surface-container/40 space-y-1">
								<div class="text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
									Challenge Request Timeout
								</div>
								<div class="text-lg font-bold font-mono text-on-surface">
									{liveBruteForceStats.sessionWindowBaseSecs}s → {liveBruteForceStats.sessionWindowEscalatedSecs}s
								</div>
								<div class="text-[10px] font-mono text-on-surface-variant">
									{roundTimeoutSecs}s/round · timeouts also escalate!
								</div>
							</div>
						</div>

						<!-- Activity-Monitor-Style Escalation Bar Chart -->
						<div class="p-3.5 rounded-xl border border-outline-variant/40 bg-surface-container/25 space-y-2.5">
							<div class="flex flex-wrap items-center justify-between gap-2 text-[10px] font-mono text-on-surface-variant">
								<span class="uppercase font-semibold">Activity Monitor Preview: Rounds &amp; Backoff per Failure</span>
								<span>Step-down on valid auth: 30 → 10 → 5 → 3 → 2</span>
							</div>

							<div class="grid grid-cols-7 gap-1.5 items-end h-24 pt-2">
								{#each escalationTimeline as pt (pt.failures)}
									{@const heightPct = Math.max(18, Math.round((pt.rounds / 30) * 100))}
									<div class="flex flex-col items-center gap-1 h-full justify-end">
										<span class="text-[9px] font-mono font-bold {pt.rounds >= 30 ? 'text-red-400' : pt.rounds >= 9 ? 'text-amber-400' : 'text-primary'}">
											{pt.rounds}r
										</span>
										<div
											class="w-full rounded-t transition-all duration-300 {pt.lockoutSecs > 0 ? 'bg-red-500/85' : pt.rounds >= 15 ? 'bg-amber-500/85' : 'bg-primary/80'}"
											style="height: {heightPct}%"
											title="{pt.label}: {pt.rounds} rounds, {pt.backoffSecs}s backoff, {pt.sessionWindowSecs}s timeout"
										></div>
										<span class="text-[9px] font-mono text-on-surface-variant truncate max-w-full">
											{pt.label}
										</span>
									</div>
								{/each}
							</div>

							<div class="flex flex-wrap items-center justify-between gap-2 text-[10px] font-mono text-on-surface-variant pt-1 border-t border-outline-variant/30">
								<span>Backoff: 2s → 4s → 8s → 16s → 32s → 60s</span>
								<span>Lockouts: 15m @ 10 fails · 1h tamper @ 20 fails</span>
							</div>
						</div>

						<!-- Password Length Non-Disclosure Notice -->
						<div class="p-3.5 rounded-xl border border-emerald-500/35 bg-emerald-500/10 text-xs text-on-surface-variant leading-relaxed flex items-start gap-2.5">
							<Icon name="shield" class="w-4 h-4 text-emerald-500 shrink-0 mt-0.5" />
							<div class="space-y-1">
								<div class="font-mono text-[11px] font-bold uppercase tracking-wider text-emerald-500">
									Password Length Is Never Disclosed
								</div>
								<p>
									1P* pads even a <strong class="text-on-surface">1-letter password</strong> to <code class="font-mono text-primary">{sshMinRounds}+</code> variadic rounds, indexes characters cyclically, and injects <strong class="text-on-surface">Skip (S)</strong> decoys. An attacker <strong class="text-on-surface">never learns your password length</strong> — so they cannot target a shorter search space or deduce how much strengthening is protecting your key.
								</p>
							</div>
						</div>
					</div>
				</div>
			{:else if step === 4}
				<div in:fade={{ duration: 180 }} class="space-y-6">
					<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
						<div class="space-y-1">
							<h3 class="text-sm font-bold font-mono uppercase tracking-wider text-on-surface">
								4. Practice From Memory ({verifyTotalRounds} Rounds) &amp; Seal
							</h3>
							<p class="text-xs text-on-surface-variant">
								Test your memorized 4-color → direction mapping across <strong class="text-on-surface">{verifyTotalRounds}</strong> rounds covering your passphrase (<strong class="text-on-surface">{passwordChars.length}</strong> char{passwordChars.length === 1 ? '' : 's'}) before sealing into Baochip.
							</p>
						</div>
						<button
							type="button"
							onclick={startCrackChallenge}
							class="px-4 py-2 rounded-xl border border-primary/40 bg-primary/10 hover:bg-primary/20 text-primary font-mono text-xs font-semibold cursor-pointer transition-colors shrink-0"
						>
							{crackActive ? `Restart ${verifyTotalRounds}-Round Challenge` : `Start ${verifyTotalRounds}-Round Challenge`}
						</button>
					</div>

					{#if crackActive && crackChallenge}
						<div in:fly={{ y: 8, duration: 220 }} class="space-y-4 p-4 rounded-xl border border-outline-variant/60 bg-surface-container-lowest">
							<div class="flex flex-wrap items-center justify-between gap-2 text-xs font-mono">
								<span class="text-primary font-bold">
									Memory Check • Round {crackRound} of {verifyTotalRounds}
								</span>
								<span class="text-on-surface-variant">
									Character position #{((crackRound - 1) % Math.max(1, passwordChars.length)) + 1} of {passwordChars.length}
								</span>
							</div>

							<ChallengeGrid
								buckets={crackChallenge.buckets || crackChallenge.color_groups!}
								colorBuckets={crackChallenge.color_buckets || null}
								grid={crackChallenge.grid || null}
								colors={crackChallenge.colors || null}
							/>

							{#if crackFeedback}
								<div
									class="p-3 rounded-lg border font-mono text-xs {crackFeedback.ok
										? 'bg-primary/10 border-primary/40 text-primary'
										: 'bg-[var(--color-wasm-bg)] border-[var(--color-wasm-border)] text-[var(--color-wasm)]'}"
								>
									{crackFeedback.msg}
								</div>
							{/if}

							{#if !crackCompleted}
								<DirectionPad
									selectedDirection={crackSelected}
									canSubmit={crackSelected !== null}
									isSubmitting={false}
									onSelect={(d) => (crackSelected = d)}
									onSubmit={submitCrackRound}
									onCancel={() => {
										crackActive = false;
									}}
								/>
							{/if}
						</div>
					{/if}

					{#if sealError}
						<div class="p-3 rounded-xl bg-error-container/30 border border-error/40 text-error text-xs font-mono">
							{sealError}
						</div>
					{/if}

					<!-- Lost-Device Brute-Force Protection & Zero-Storage Reminder -->
					<div class="p-4 rounded-xl border border-amber-500/35 bg-amber-500/5 text-xs text-on-surface-variant space-y-2 leading-relaxed">
						<div class="flex items-center gap-2 font-mono text-[11px] font-semibold uppercase tracking-wider text-amber-400">
							<Icon name="warning" class="w-4 h-4 shrink-0" />
							<span>One-Time Memorization &amp; Enclave Sealing</span>
						</div>
						<p>
							Once you click <strong class="text-on-surface">Mint SSH Key &amp; Seal Device</strong>, your passphrase, chosen 4 colors, and direction mapping are sealed inside Baochip and wiped from browser memory. Neither Onboarding.app nor 1P* Auth.app will ever show them again.
						</p>
						<p>
							<strong class="text-on-surface">Anti-Brute-Force Escalation:</strong> Rounds are variadic (starting at <code class="font-mono text-primary">2+</code>, escalating exponentially <code class="font-mono text-primary">+1, +3, +7, +15, +28</code> per failure or timed-out challenge up to <code class="font-mono text-primary">30 rounds / 5^30</code> with zero time reset, stepping down exponentially per cleared login e.g. <code class="font-mono text-primary">30 → 10 → 5 → 3 → 2</code>). Password length is never disclosed.
						</p>
					</div>

					{#if isBleBlocked}
						<div class="p-4 rounded-xl border border-amber-500/50 bg-amber-500/20 text-xs font-mono text-amber-100 flex items-start gap-2.5">
							<Icon name="lock" class="w-4 h-4 text-amber-300 shrink-0 mt-0.5" />
							<span>
								<strong>USB-C Required for Physical Onboarding:</strong> Connected wirelessly over BLE GATT. Plug Baochip directly via USB-C (<code class="text-on-surface">humbled-signer --hardware</code>) to seal one-time onboarding configuration.
							</span>
						</div>
					{/if}

					<div class="p-5 rounded-xl border border-primary/35 bg-primary/5 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
						<div class="space-y-1">
							<div class="text-sm font-bold text-on-surface">
								Ready to Seal One-Time Hardware Configuration
							</div>
							<div class="text-xs font-mono text-on-surface-variant">
								Key label: <span class="text-on-surface">{keyComment || 'enterprise@humbled-chip'}</span> • Min rounds: <span class="text-primary">{sshMinRounds}</span> (max 30) • Window: <span class="text-primary">{roundTimeoutSecs}s/round</span> • Decoys: <span class="text-primary">{decoyRoundsEnabled ? 'ON' : 'OFF'}</span>
							</div>
						</div>

						<button
							type="button"
							disabled={isSealing || isBleBlocked || !isPasswordValid || !hasFourColors}
							onclick={handleCompleteOnboarding}
							class="px-5 py-3 rounded-xl bg-primary-container hover:bg-primary disabled:opacity-50 text-on-primary-container font-mono text-xs font-bold transition-all cursor-pointer shadow-lg shadow-primary/20 shrink-0"
						>
							{isBleBlocked ? 'Requires USB-C Connection' : isSealing ? 'Minting Single SSH Key & Sealing...' : 'Mint SSH Key & Seal Device →'}
						</button>
					</div>
				</div>
			{/if}

			<!-- Step Navigation Footer -->
			<div class="mt-6 pt-5 border-t border-outline-variant/40 flex items-center justify-between gap-3">
				<button
					type="button"
					disabled={step === 1}
					onclick={() => (step = (step - 1) as StepNum)}
					class="px-4 py-2 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high disabled:opacity-40 font-mono text-xs text-on-surface cursor-pointer"
				>
					← Back
				</button>

				{#if step < 4}
					<button
						type="button"
						disabled={(step === 1 && !hasFourColors) || (step === 2 && !hasAllDirections)}
						onclick={() => (step = (step + 1) as StepNum)}
						class="px-5 py-2 rounded-lg bg-primary-container hover:bg-primary disabled:opacity-45 text-on-primary-container font-mono text-xs font-semibold cursor-pointer transition-colors"
					>
						Next Step →
					</button>
				{/if}
			</div>
		</div>
	{/if}
</div>
</WindowFrame>
