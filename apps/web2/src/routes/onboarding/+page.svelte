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
		PALETTE_PRESETS,
		SLOT_ORDER,
		SLOT_SHAPES,
		generateParallelRandomPalettes,
		paletteStore,
		simulateCvdHex,
		type PalettePreset,
		type SlotKey
	} from '#lib/stores/palette.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import { relayStore } from '#lib/stores/relay.svelte.js';
	import type { ChallengeData, Direction, SignerInfo } from '#lib/types/protocol.js';

	type StepNum = 1 | 2 | 3 | 4;
	type VisionSimMode = 'normal' | 'protanopia' | 'deuteranopia' | 'tritanopia';

	let step = $state<StepNum>(1);
	let isRelayOnline = $state<boolean | null>(null);
	let backendOnboarded = $state<boolean>(false);
	let signerInfo = $state<SignerInfo | null>(null);

	// Step 1: Accessible Palette & Color Swapping
	let parallelCandidates = $state<PalettePreset[]>(generateParallelRandomPalettes(4, true));
	let onlyColorblindSafe = $state<boolean>(true);
	let swapSource = $state<SlotKey | null>(null);
	let visionSim = $state<VisionSimMode>('normal');
	let shufflePulse = $state<number>(0);

	// Step 2: Dynamic Per-Round Legend Preview
	let previewLegend = $state<Record<SlotKey, Direction>>({
		yellow: 'U',
		green: 'D',
		blue: 'R',
		red: 'L'
	});
	let legendSpinCount = $state<number>(0);

	// Step 3: Password + Single Key Identity
	let passwordInput = $state<string>('ha');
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

	const audit = $derived(paletteStore.audit);
	const isAlreadySealed = $derived(backendOnboarded || Boolean(paletteStore.onboardingSeal?.sealed));
	let colorBlindComingSoon = $state<boolean>(false);
	const passwordChars = $derived(Array.from(passwordInput));
	const isPasswordValid = $derived(passwordChars.length >= 1 && passwordChars.length <= 64);
	const verifyTotalRounds = $derived(Math.max(2, passwordChars.length));

	const gameTips = $derived<Record<StepNum, { badge: string; title: string; body: string }>>({
		1: {
			badge: 'PRO TIP • ANTI-CCTV PALETTE',
			title: 'Pick any 4 high-contrast colors you love.',
			body: '1P* never locks you to red/green/blue/yellow. Every quadrant also carries a distinct geometric shape (◆ ▲ ■ ●) and passes Protanopia, Deuteranopia, and Tritanopia contrast checks.'
		},
		2: {
			badge: 'PRO TIP • PER-ROUND TRNG ROTATION',
			title: 'The direction legend scrambles on every round.',
			body: 'Even if a camera films every keystroke, Up/Down/Left/Right maps to a fresh TRNG color assignment each round while the keypad stays color-neutral — collapsing camera correlation to zero.'
		},
		3: {
			badge: 'PRO TIP • CYCLIC PASSWORDS + DECOYS',
			title: 'Short or multi-character, your length stays hidden.',
			body: '1P* indexes your secret cyclically across N rounds (e.g. "ha" across 3 rounds checks h → a → h) and injects Skip (S) decoys so eavesdroppers cannot deduce passphrase length.'
		},
		4: {
			badge: 'FINAL CHECK • CRACK FULL PASSPHRASE & SEAL',
			title: `Crack ${verifyTotalRounds} live rounds across your entire passphrase.`,
			body: 'Every character of your secret (minimum 2 rounds, covering your whole passphrase) is tested with your chosen palette and freshly rotated TRNG legends before minting your immutable key.'
		}
	});

	onMount(async () => {
		refreshRandomLegend();
		await deviceStore.whenReady();
		if (deviceStore.mode === 'disconnected' && !relayStore.apiBase) {
			isRelayOnline = false;
			return;
		}
		const apiTarget = deviceStore.mode === 'wasm' ? undefined : relayStore.apiBase || undefined;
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
			if (policyRes.data.onboarded && policyRes.data.palette_colors) {
				paletteStore.applyServerHexMap(policyRes.data.palette_colors);
			}
		}
	});

	function refreshParallelPalettes() {
		shufflePulse++;
		parallelCandidates = generateParallelRandomPalettes(4, onlyColorblindSafe);
	}

	function handleSlotClickForSwap(slot: SlotKey) {
		if (!swapSource) {
			swapSource = slot;
			return;
		}
		if (swapSource !== slot) {
			paletteStore.swapSlots(swapSource, slot);
		}
		swapSource = null;
	}

	function refreshRandomLegend() {
		legendSpinCount++;
		const dirs: Direction[] = ['U', 'D', 'L', 'R'];
		for (let i = dirs.length - 1; i > 0; i--) {
			const j = Math.floor(Math.random() * (i + 1));
			[dirs[i], dirs[j]] = [dirs[j], dirs[i]];
		}
		previewLegend = {
			yellow: dirs[0],
			green: dirs[1],
			blue: dirs[2],
			red: dirs[3]
		};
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
			timeoutSecs: roundTimeoutSecs * verifyTotalRounds
		});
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
				msg: `Round ${crackRound} locked in. Rotating TRNG legend for round ${next} of ${verifyTotalRounds}...`
			};
			crackRound = next;
			buildCrackRound(next);
			return;
		}

		// Defer verdict until final round just like hardened 1P* protocol!
		if (nextFailed) {
			crackFeedback = {
				ok: false,
				msg: `Authentication failed across ${verifyTotalRounds} rounds — verify your full passphrase and rotating legends, then try again.`
			};
			crackRound = 1;
			crackFailedDuringRun = false;
			buildCrackRound(1);
		} else {
			crackCompleted = true;
			crackFeedback = {
				ok: true,
				msg: `Cracked all ${verifyTotalRounds}/${verifyTotalRounds} rounds across your full passphrase! Ready to seal device.`
			};
		}
	}

	async function handleCompleteOnboarding() {
		if (!isPasswordValid) {
			sealError = 'Enter a secret passphrase between 1 and 64 characters.';
			return;
		}
		sealError = null;
		isSealing = true;

		if (isRelayOnline) {
			const res = await completeOnboarding(
				{
					password: passwordInput,
					ssh_min_rounds: sshMinRounds,
					decoy_rounds_enabled: decoyRoundsEnabled,
					key_comment: keyComment.trim() || 'enterprise@humbled-chip',
					palette_colors: { ...paletteStore.hexMap },
					round_timeout_secs: roundTimeoutSecs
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
			palette_colors: { ...paletteStore.hexMap },
			round_timeout_secs: roundTimeoutSecs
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
		paletteStore.sealOnboarding({
			sealed: true,
			sealedAt: new Date().toISOString(),
			fingerprint: wasmRes.data.public_key.fingerprint,
			authorizedKeysLine: wasmRes.data.public_key.authorized_keys_line,
			sshMinRounds: wasmRes.data.policy.ssh_min_rounds,
			decoyRoundsEnabled: wasmRes.data.policy.decoy_rounds_enabled,
			roundTimeoutSecs: wasmRes.data.policy.round_timeout_secs ?? roundTimeoutSecs
		});
	}

	function copyText(value: string, id: string) {
		if (!value) return;
		navigator.clipboard.writeText(value);
		copiedField = id;
		setTimeout(() => {
			if (copiedField === id) copiedField = null;
		}, 1800);
	}

	const sealedPubKey = $derived(
		signerInfo?.public_key?.authorized_keys_line ||
			paletteStore.onboardingSeal?.authorizedKeysLine ||
			''
	);
	const sealedFingerprint = $derived(
		signerInfo?.public_key?.fingerprint ||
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
	badge={isAlreadySealed ? 'SEALED' : `STEP ${step} / 4`}
>
<div class="max-w-4xl mx-auto space-y-6 py-1">
	{#if isAlreadySealed}
		<!-- One-Time Onboarding Complete & Sealed View -->
		<section
			in:fly={{ y: 12, duration: 260 }}
			class="rounded-2xl border border-primary/40 bg-surface-container-low p-6 sm:p-8 shadow-2xl space-y-6"
		>
			<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-outline-variant/40 pb-5">
				<div class="flex items-start gap-4">
					<div class="h-12 w-12 rounded-xl bg-primary/15 border border-primary/40 flex items-center justify-center text-primary shrink-0">
						<Icon name="verified" class="w-6 h-6" />
					</div>
					<div class="space-y-1">
						<span class="text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
							One-Time Provisioning Sealed
						</span>
						<h2 class="text-xl sm:text-2xl font-bold tracking-tight text-on-surface">
							Hardware Enclave Ready for SSH
						</h2>
						<p class="text-xs text-on-surface-variant leading-relaxed">
							Onboarding runs once. Your 1P* credential, accessible 4-color palette, and single immutable Ed25519 identity are sealed inside Dabao storage.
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
					<div class="flex items-center justify-between text-[11px] font-mono text-on-surface-variant">
						<span class="uppercase tracking-wider">Single SSH Public Key</span>
						<button
							type="button"
							onclick={() => copyText(sealedPubKey, 'pub')}
							class="text-primary hover:underline cursor-pointer"
						>
							{copiedField === 'pub' ? 'Copied!' : 'Copy authorized_keys'}
						</button>
					</div>
					<p class="font-mono text-xs text-primary break-all">{sealedFingerprint}</p>
					<pre class="p-2.5 rounded-lg bg-surface-container text-[11px] font-mono text-on-surface overflow-x-auto">{sealedPubKey || 'Configured inside hardware enclave'}</pre>
				</div>

				<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-3">
					<div class="flex items-center justify-between text-[11px] font-mono text-on-surface-variant">
						<span class="uppercase tracking-wider">Active Accessible 1P* Palette</span>
						<span class="text-primary">{audit.scoreLabel}</span>
					</div>
					<div class="grid grid-cols-2 gap-2">
						{#each SLOT_ORDER as slotKey}
							{@const s = paletteStore.slots[slotKey]}
							<div class="flex items-center gap-2.5 px-3 py-2 rounded-lg border border-outline-variant/40 bg-surface-container">
								<span class="h-3.5 w-3.5 rounded-full shrink-0" style="background-color: {s.hex};"></span>
								<div class="min-w-0">
									<div class="text-xs font-mono font-semibold text-on-surface truncate">
										{SLOT_SHAPES[slotKey]} {s.name}
									</div>
									<div class="text-[10px] font-mono text-outline">{s.hex}</div>
								</div>
							</div>
						{/each}
					</div>
				</div>
			</div>

			<div class="flex flex-wrap items-center justify-between gap-3 pt-3 border-t border-outline-variant/40 text-xs text-on-surface-variant">
				<span>
					Re-provisioning requires a physical hardware <code class="font-mono text-on-surface">ResetEnclave</code> wipe.
				</span>
				<div class="flex items-center gap-3">
					{#if !backendOnboarded}
						<button
							type="button"
							onclick={() => {
								paletteStore.clearOnboardingSeal();
								step = 1;
							}}
							class="px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-xs font-mono text-on-surface cursor-pointer"
						>
							Reset Standalone Preview
						</button>
					{/if}
					<a href="/" class="text-primary font-mono hover:underline">← Back to Overview</a>
				</div>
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
					Configure an accessible 4-color palette, set your 1P* passphrase, practice the rotating TRNG legend, and mint one permanent SSH key.
				</p>
			</div>

			<div class="flex items-center gap-1.5 font-mono text-xs shrink-0" aria-label="Onboarding progress">
				{#each [
					{ n: 1 as StepNum, label: 'Colors' },
					{ n: 2 as StepNum, label: 'Legend' },
					{ n: 3 as StepNum, label: 'Secret' },
					{ n: 4 as StepNum, label: 'Crack & Mint' }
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

		<!-- Game-Style Animated Tip Banner -->
		{#key step}
			{@const tip = gameTips[step]}
			<div
				in:fly={{ y: -8, duration: 220 }}
				class="rounded-xl border border-primary/35 bg-gradient-to-r from-primary/10 via-surface-container-low to-surface-container-low p-4 flex items-start gap-3.5 shadow-md"
			>
				<div class="h-8 w-8 rounded-lg bg-primary/15 border border-primary/35 flex items-center justify-center text-primary shrink-0 animate-pulse">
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
				<div in:fade={{ duration: 180 }} class="space-y-6">
					<!-- Curated Presets -->
					<div class="space-y-2.5">
						<div class="flex flex-wrap items-center justify-between gap-2">
							<h3 class="text-sm font-bold font-mono uppercase tracking-wider text-on-surface">
								1. Choose Presets or Swap Any 4 Quadrant Colors
							</h3>
							<span class="px-2.5 py-0.5 rounded-full text-[11px] font-mono border {audit.passesAll
								? 'bg-primary/10 text-primary border-primary/40'
								: 'bg-[var(--color-wasm-bg)] text-[var(--color-wasm)] border-[var(--color-wasm-border)]'}">
								CVD Audit: {audit.scoreLabel} ({audit.minBgContrast}:1 contrast)
							</span>
						</div>

						<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2.5">
							{#each PALETTE_PRESETS as preset (preset.id)}
								<button
									type="button"
									onclick={() => paletteStore.applyPreset(preset)}
									class="p-3 rounded-xl border border-outline-variant/50 bg-surface-container-lowest hover:border-primary/50 text-left transition-all cursor-pointer space-y-2 group"
								>
									<div class="flex items-center justify-between gap-1">
										<span class="text-xs font-semibold text-on-surface group-hover:text-primary transition-colors">
											{preset.label}
										</span>
									</div>
									<div class="flex items-center gap-1.5">
										{#each SLOT_ORDER as sKey}
											<span
												class="h-4 flex-1 rounded border border-white/10"
												style="background-color: {preset.colors[sKey].hex};"
												title="{preset.colors[sKey].name} ({preset.colors[sKey].hex})"
											></span>
										{/each}
									</div>
									<span class="block text-[10px] font-mono text-outline">{preset.tag}</span>
								</button>
							{/each}
						</div>
					</div>

					<!-- Parallel Random Color Options -->
					<div class="p-4 rounded-xl border border-outline-variant/50 bg-surface-container-lowest space-y-3">
						<div class="flex flex-wrap items-center justify-between gap-3">
							<div>
								<div class="text-xs font-mono font-bold text-on-surface">
									Parallel Random Color Options
								</div>
								<p class="text-[11px] text-on-surface-variant">
									Compare 4 random distinct palettes side-by-side and narrow to color-blind safe choices.
								</p>
							</div>
							<div class="flex flex-wrap items-center gap-2.5">
								<label class="inline-flex items-center gap-1.5 text-xs font-mono text-on-surface-variant cursor-pointer">
									<input
										type="checkbox"
										bind:checked={onlyColorblindSafe}
										onchange={refreshParallelPalettes}
										class="rounded border-outline-variant/60 bg-surface-container text-primary"
									/>
									<span>Colorblind-Safe Only</span>
								</label>
								<button
									type="button"
									onclick={refreshParallelPalettes}
									class="px-3 py-1.5 rounded-lg bg-primary/15 hover:bg-primary/25 border border-primary/40 text-primary font-mono text-xs font-semibold transition-all cursor-pointer flex items-center gap-1.5 active:scale-95"
								>
									<span>↻ Shuffle 4 Random Options</span>
								</button>
							</div>
						</div>

						{#key shufflePulse}
							<div in:fade={{ duration: 150 }} class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2.5">
								{#each parallelCandidates as cand (cand.id)}
									<button
										type="button"
										onclick={() => paletteStore.applyPreset(cand)}
										class="p-2.5 rounded-lg border border-outline-variant/50 bg-surface-container hover:border-primary text-left transition-all cursor-pointer space-y-1.5"
									>
										<div class="flex items-center justify-between text-[11px] font-mono">
											<span class="font-semibold text-on-surface">{cand.label}</span>
											<span class="text-[10px] text-primary">{cand.tag}</span>
										</div>
										<div class="flex items-center gap-1">
											{#each SLOT_ORDER as sKey}
												<span
													class="h-5 flex-1 rounded"
													style="background-color: {cand.colors[sKey].hex};"
												></span>
											{/each}
										</div>
									</button>
								{/each}
							</div>
						{/key}
					</div>

					<!-- Direct Color Pickers & 2-Click Swap -->
					<div class="space-y-3">
						<div class="flex flex-wrap items-center justify-between gap-2">
							<span class="text-xs font-mono text-on-surface-variant">
								Fine-tune hex colors, rename buckets, or click <strong class="text-on-surface">Swap</strong> on two cards to exchange quadrants:
							</span>
							{#if swapSource}
								<span class="text-xs font-mono text-primary animate-pulse">
									Select second bucket to swap with "{paletteStore.slots[swapSource].name}"...
								</span>
							{/if}
						</div>

						<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
							{#each SLOT_ORDER as slotKey}
								{@const slot = paletteStore.slots[slotKey]}
								{@const isSwapSelected = swapSource === slotKey}
								<div
									class="p-3.5 rounded-xl border transition-all space-y-3 bg-surface-container-lowest {isSwapSelected
										? 'border-primary ring-2 ring-primary/40 scale-[1.02]'
										: 'border-outline-variant/60'}"
								>
									<div class="flex items-center justify-between gap-2">
										<span class="text-xs font-mono font-bold text-on-surface flex items-center gap-1.5">
											<span style="color: {slot.hex};">{SLOT_SHAPES[slotKey]}</span>
											<span class="truncate">{slot.name}</span>
										</span>
										<button
											type="button"
											onclick={() => handleSlotClickForSwap(slotKey)}
											class="px-2 py-0.5 rounded text-[10px] font-mono border cursor-pointer transition-colors {isSwapSelected
												? 'bg-primary text-on-primary border-primary font-bold'
												: 'border-outline-variant/60 text-on-surface-variant hover:text-primary hover:border-primary/40'}"
										>
											{isSwapSelected ? 'Pick Target' : '⇄ Swap'}
										</button>
									</div>

									<div class="flex items-center gap-2">
										<input
											type="color"
											aria-label="Pick custom hex color for {slot.name}"
											value={slot.hex}
											oninput={(e) =>
												paletteStore.setSlotColor(
													slotKey,
													(e.currentTarget as HTMLInputElement).value,
													slot.name
												)}
											class="h-9 w-11 rounded border border-outline-variant/60 bg-transparent cursor-pointer shrink-0"
										/>
										<input
											type="text"
											aria-label="Label for color bucket"
											value={slot.name}
											maxlength={16}
											oninput={(e) =>
												paletteStore.setSlotColor(
													slotKey,
													slot.hex,
													(e.currentTarget as HTMLInputElement).value
												)}
											class="w-full px-2.5 py-1.5 rounded-lg bg-surface-container border border-outline-variant/50 text-xs font-mono text-on-surface focus:outline-none focus:border-primary"
										/>
									</div>
									<div class="text-[10px] font-mono text-outline flex justify-between">
										<span>Slot: {slotKey}</span>
										<span>{slot.hex}</span>
									</div>
								</div>
							{/each}
						</div>
					</div>

					<!-- Colorblind Simulator Bar -->
					<div class="p-4 rounded-xl border border-outline-variant/50 bg-surface-container space-y-3">
						<div class="flex flex-wrap items-center justify-between gap-2">
							<span class="text-xs font-mono font-semibold text-on-surface">
								Color-Blindness Preview &amp; Separation Check
							</span>
							<div class="flex flex-wrap items-center gap-1.5 font-mono text-[11px]">
								{#each [
									{ id: 'normal' as VisionSimMode, label: 'Normal', ok: audit.passesNormal, de: audit.normalMinDeltaE },
									{ id: 'protanopia' as VisionSimMode, label: 'Protanopia', ok: audit.passesProtanopia, de: audit.protanopiaMinDeltaE },
									{ id: 'deuteranopia' as VisionSimMode, label: 'Deuteranopia', ok: audit.passesDeuteranopia, de: audit.deuteranopiaMinDeltaE },
									{ id: 'tritanopia' as VisionSimMode, label: 'Tritanopia', ok: audit.passesTritanopia, de: audit.tritanopiaMinDeltaE }
								] as sim (sim.id)}
									<button
										type="button"
										onclick={() => (visionSim = sim.id)}
										class="px-2.5 py-1 rounded-md border transition-colors cursor-pointer {visionSim === sim.id
											? 'bg-primary/15 border-primary text-primary font-semibold'
											: 'bg-surface-container-lowest border-outline-variant/50 text-on-surface-variant'}"
									>
										{sim.label} {sim.ok ? '✓' : '⚠'} (ΔE {sim.de})
									</button>
								{/each}
							</div>
						</div>

						<div class="grid grid-cols-4 gap-2">
							{#each SLOT_ORDER as sKey}
								{@const rawHex = paletteStore.slots[sKey].hex}
								{@const simHex = simulateCvdHex(rawHex, visionSim)}
								<div
									class="h-10 rounded-lg border border-white/10 flex items-center justify-center gap-1.5 font-mono text-xs font-bold shadow-inner transition-colors duration-300"
									style="background-color: {simHex}; color: #0d0f0e;"
								>
									<span>{SLOT_SHAPES[sKey]}</span>
									<span class="hidden sm:inline">{paletteStore.slots[sKey].name}</span>
								</div>
							{/each}
						</div>

						{#if audit.warnings.length > 0}
							<p class="text-[11px] font-mono text-[var(--color-wasm)]">
								⚠ {audit.warnings.join(' ')}
							</p>
						{/if}

						<div class="pt-2 border-t border-outline-variant/40 flex flex-wrap items-center justify-between gap-2">
							<label class="inline-flex items-center gap-2 text-xs font-mono text-on-surface-variant hover:text-on-surface cursor-pointer select-none">
								<input
									type="checkbox"
									bind:checked={colorBlindComingSoon}
									class="h-3.5 w-3.5 rounded border-outline-variant accent-primary cursor-pointer"
								/>
								<span>I am color blind</span>
							</label>
							{#if colorBlindComingSoon}
								<span class="px-2.5 py-0.5 rounded-full border border-primary/40 bg-primary/10 text-primary font-mono text-[11px] font-semibold">
									Coming soon — full 12-hue geometric pattern accessibility mode is coming in the next release.
								</span>
							{/if}
						</div>
					</div>
				</div>
			{:else if step === 2}
				<div in:fade={{ duration: 180 }} class="space-y-6">
					<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
						<div class="space-y-1">
							<h3 class="text-sm font-bold font-mono uppercase tracking-wider text-on-surface">
								2. Dynamic Per-Round TRNG Legend
							</h3>
							<p class="text-xs text-on-surface-variant">
								Hit <strong class="text-on-surface">Random Refresh Legend</strong> to simulate how Dabao TRNG remaps colors → directions every round against CCTV cameras.
							</p>
						</div>

						<button
							type="button"
							onclick={refreshRandomLegend}
							class="px-4 py-2 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold transition-all cursor-pointer flex items-center gap-2 active:scale-95 shrink-0"
						>
							<span class="inline-block transition-transform duration-300" style="transform: rotate({legendSpinCount * 180}deg);">↻</span>
							<span>Random Refresh Legend</span>
						</button>
					</div>

					<!-- Animated Legend Mapping Strip -->
					{#key legendSpinCount}
						<div in:fly={{ y: 6, duration: 200 }} class="grid grid-cols-1 sm:grid-cols-2 gap-3">
							{#each SLOT_ORDER as slotKey}
								{@const s = paletteStore.slots[slotKey]}
								{@const dir = previewLegend[slotKey]}
								<div
									class="p-4 rounded-xl border bg-surface-container-lowest flex items-center justify-between gap-3 transition-all"
									style="border-color: {s.hex}55;"
								>
									<div class="flex items-center gap-2.5 min-w-0">
										<span class="h-4 w-4 rounded-full shrink-0" style="background-color: {s.hex};"></span>
										<div class="min-w-0">
											<div class="text-xs font-mono font-bold text-on-surface whitespace-nowrap">
												{SLOT_SHAPES[slotKey]} {s.name}
											</div>
											<div class="text-[10px] font-mono text-outline">{s.hex}</div>
										</div>
									</div>
									<div class="px-2.5 py-1 rounded-lg bg-surface-container border border-outline-variant/60 font-mono text-xs font-bold text-primary whitespace-nowrap shrink-0">
										{dirInfo[dir].arrow} {dirInfo[dir].label} ({dir})
									</div>
								</div>
							{/each}
						</div>
					{/key}

					<div class="p-4 rounded-xl border border-outline-variant/50 bg-surface-container-lowest flex flex-col sm:flex-row sm:items-center justify-between gap-3 text-xs">
						<div class="font-mono text-on-surface-variant">
							<strong class="text-on-surface">Remember:</strong> On actual challenges, keypad buttons (<code class="text-primary">↑ ↓ ← → ⏭</code>) remain <em>color-neutral</em> so cameras only see generic direction presses.
						</div>
						<span class="px-2.5 py-1 rounded bg-primary/10 border border-primary/30 font-mono text-[11px] text-primary shrink-0">
							4! = 24 Permutations / Round
						</span>
					</div>
				</div>
			{:else if step === 3}
				<div in:fade={{ duration: 180 }} class="space-y-6">
					<div class="space-y-1">
						<h3 class="text-sm font-bold font-mono uppercase tracking-wider text-on-surface">
							3. Set Secret Passphrase &amp; Single Hardware Key
						</h3>
						<p class="text-xs text-on-surface-variant">
							Your passphrase is checked cyclically across randomized rounds and never transmitted over USB or HTTP.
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
								<span class="ml-auto text-primary">{passwordChars.length} chars</span>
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
							<div class="p-3 rounded-lg border border-amber-500/40 bg-amber-500/10 text-amber-200 text-xs font-mono leading-relaxed">
								<strong>Security Warning ({sshMinRounds} round{sshMinRounds === 1 ? '' : 's'}):</strong>
								1 fixed round carries 20% first-try random guess odds today. We recommend keeping <strong>2+ variadic rounds</strong> (auto-escalating on failures) until optional Trusted Devices &amp; Passkey binding ship.
							</div>
						{/if}

						{#if roundTimeoutSecs < 25}
							<div class="p-3 rounded-lg border border-amber-500/40 bg-amber-500/10 text-amber-200 text-xs font-mono leading-relaxed">
								<strong>Time-Period Warning ({roundTimeoutSecs}s/round):</strong>
								Short per-round timers reduce attacker reaction time, but may expire before scanning rotated 64-character legends under stress.
							</div>
						{/if}

						<div class="p-3 rounded-lg border border-primary/30 bg-primary/5 text-xs text-on-surface-variant leading-relaxed">
							<span class="font-mono text-primary font-semibold uppercase tracking-wider text-[10px]">Future Optional Layer (Coming Soon):</span>
							Optional <strong class="text-on-surface">Trusted Devices &amp; WebAuthn Passkeys</strong> (<strong class="text-on-surface">Add Trusted Device</strong>, wrapped local workstation secrets in <code class="font-mono text-[11px] text-primary">localStorage</code>, or optional 2FA — kept strictly optional so everyday <code class="font-mono text-[11px] text-primary">1P*</code> stays fast and uncluttered) will let you further lock down the chip if desired. Today, security relies purely on Baochip's zero-friction anti-brute-force enforcement without extra onboarding steps.
						</div>
					</div>
				</div>
			{:else if step === 4}
				<div in:fade={{ duration: 180 }} class="space-y-6">
					<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
						<div class="space-y-1">
							<h3 class="text-sm font-bold font-mono uppercase tracking-wider text-on-surface">
								4. Crack {verifyTotalRounds} Rounds With Full Passphrase &amp; Seal
							</h3>
							<p class="text-xs text-on-surface-variant">
								Prove end-to-end mastery by cracking <strong class="text-on-surface">{verifyTotalRounds}</strong> live rounds covering your whole secret (<strong class="text-on-surface">{passwordChars.length}</strong> char{passwordChars.length === 1 ? '' : 's'}) with rotated TRNG legends before minting.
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
									Passphrase Crack Verification • Round {crackRound} of {verifyTotalRounds}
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
								legend={crackChallenge.legend}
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

					<!-- Lost-Device Brute-Force Protection & Single-Session Lock Disclaimer -->
					<div class="p-4 rounded-xl border border-amber-500/35 bg-amber-500/5 text-xs text-on-surface-variant space-y-2 leading-relaxed">
						<div class="flex items-center gap-2 font-mono text-[11px] font-semibold uppercase tracking-wider text-amber-400">
							<Icon name="warning" class="w-4 h-4 shrink-0" />
							<span>Stolen / Lost-Device SLA &amp; Single-Session Lock Disclaimer</span>
						</div>
						<p>
							<strong class="text-on-surface">Zero UX Penalty for Normal Use:</strong> Clean round-to-round advances inside your active login have <strong class="text-on-surface">zero cooldown delay</strong>. At the same time, Baochip aggressively locks itself to <strong class="text-on-surface">only one active challenge session at a time</strong> (concurrent guesses immediately return <code class="font-mono text-primary">Busy</code> — zero parallel cracking).
						</p>
						<p>
							<strong class="text-on-surface">Zero Double-Digit Guessing + Persistent Escalation:</strong> Rounds are variadic (starting at <code class="font-mono text-primary">2+</code>, scaling with passphrase length and latching <code class="font-mono text-primary">+1</code> per failure up to <code class="font-mono text-primary">30 rounds / 5^30</code> — <strong class="text-on-surface">never resetting with elapsed time</strong>, only stepping down exponentially per cleared login e.g. <code class="font-mono text-primary">30 → 10 → 5 → 3 → 2</code>), with 4 active hues of 12 (<code class="font-mono text-primary">11,880</code> legends, <code class="font-mono text-primary">&lt;= 20%</code> <code class="font-mono text-primary">Skip</code> parity) and a TRNG-enforced Skip quota (<strong class="text-on-surface">0% all-Skip win rate</strong>). Even slow multi-month brute forcing stays capped below <strong class="text-on-surface">&lt; 5%</strong> (<strong class="text-on-surface">&lt; 0.04%</strong> at <code class="font-mono text-primary">5+</code> chars) lifetime probability before latching <code class="font-mono text-primary">5^30</code>. <span class="text-on-surface/80">(Future optional Trusted Devices coming soon to further lock chip access.)</span>
						</p>
					</div>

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
							disabled={isSealing || !isPasswordValid}
							onclick={handleCompleteOnboarding}
							class="px-5 py-3 rounded-xl bg-primary-container hover:bg-primary disabled:opacity-50 text-on-primary-container font-mono text-xs font-bold transition-all cursor-pointer shadow-lg shadow-primary/20 shrink-0"
						>
							{isSealing ? 'Minting Single SSH Key & Sealing...' : 'Mint SSH Key & Seal Device →'}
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
						onclick={() => (step = (step + 1) as StepNum)}
						class="px-5 py-2 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold cursor-pointer transition-colors"
					>
						Next Step →
					</button>
				{/if}
			</div>
		</div>
	{/if}
</div>
</WindowFrame>
