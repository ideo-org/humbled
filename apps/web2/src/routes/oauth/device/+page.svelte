<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { page } from '$app/state';
	import ChallengeGrid from '#lib/components/ChallengeGrid.svelte';
	import DirectionPad from '#lib/components/DirectionPad.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import PassphraseRoundHint from '#lib/components/PassphraseRoundHint.svelte';
	import SessionCard from '#lib/components/SessionCard.svelte';
	import StatusBanner from '#lib/components/StatusBanner.svelte';
	import WindowFrame from '#lib/components/WindowFrame.svelte';
	import {
		fetchSignerInfo,
		issueStandaloneEvalCode
	} from '#lib/stores/api.js';
	import { ChallengeStore } from '#lib/stores/challenge.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import { paletteStore } from '#lib/stores/palette.svelte.js';
	import { relayStore } from '#lib/stores/relay.svelte.js';
	import { wasmEnclave } from '#lib/stores/wasm.svelte.js';

	const store = new ChallengeStore();
	const onboardingLocked = $derived(
		deviceStore.mode === 'ble' || deviceStore.mode === 'local'
			? deviceStore.backendOnboarded
			: paletteStore.wasmOnboarded || Boolean(paletteStore.onboardingSeal?.sealed)
	);

	let digits = $state<string[]>(['', '', '', '', '', '']);
	let inputRefs = $state<(HTMLInputElement | null)[]>([]);
	let lastUrlKey = '';
	let prefilledCode = $state<string | null>(null);
	let relayReachable = $state<boolean | null>(null);
	let evalPreviewCode = $state<string | null>(null);
	let wasmPinCode = $state<string | null>(null);
	let wasmIssuing = $state(false);
	let wasmIssueError = $state<string | null>(null);

	const codeParam = $derived((page.url.searchParams.get('code') || '').trim());
	const sessionParam = $derived((page.url.searchParams.get('session') || '').trim());
	const fullPin = $derived(digits.join(''));
	const isPinComplete = $derived(/^\d{6}$/.test(fullPin));

	$effect(() => {
		if (codeParam) {
			const key = `code:${codeParam}`;
			if (key !== lastUrlKey) {
				lastUrlKey = key;
				store.reset();
				const cleaned = codeParam.replace(/\D/g, '').slice(0, 6);
				for (let i = 0; i < 6; i++) {
					digits[i] = cleaned[i] || '';
				}
				prefilledCode = cleaned.length === 6 ? cleaned : null;
			}
		} else if (sessionParam) {
			const key = `session:${sessionParam}`;
			if (key !== lastUrlKey) {
				lastUrlKey = key;
				prefilledCode = null;
				store.loadSession(sessionParam);
			}
		} else if (lastUrlKey) {
			lastUrlKey = '';
			prefilledCode = null;
			store.reset();
		}
	});

	onMount(() => {
		window.addEventListener('keydown', handleChallengeKeydown);
		if (!codeParam && !sessionParam) {
			inputRefs[0]?.focus();
		}
		void deviceStore.whenReady().then(async () => {
			if (deviceStore.mode === 'disconnected') {
				relayReachable = false;
				return;
			}
			const apiTarget = deviceStore.mode === 'wasm' ? undefined : relayStore.apiBase || undefined;
			const res = await fetchSignerInfo(apiTarget);
			relayReachable = Boolean(res.ok && res.data);
		});
		return () => {
			window.removeEventListener('keydown', handleChallengeKeydown);
		};
	});

	onDestroy(() => {
		store.destroy();
	});

	function handleChallengeKeydown(e: KeyboardEvent) {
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
		} else if (key === 'Escape') {
			e.preventDefault();
			store.cancel();
		}
	}

	function handleDigitInput(index: number, e: Event) {
		const target = e.currentTarget as HTMLInputElement;
		const cleaned = target.value.replace(/\D/g, '');
		if (!cleaned) {
			digits[index] = '';
			return;
		}
		if (cleaned.length > 1) {
			const chars = cleaned.slice(0, 6).split('');
			for (let i = 0; i < 6; i++) {
				digits[i] = chars[i] || '';
			}
			const nextFocus = Math.min(chars.length, 5);
			inputRefs[nextFocus]?.focus();
			return;
		}
		digits[index] = cleaned;
		if (index < 5) {
			inputRefs[index + 1]?.focus();
		}
	}

	function handleDigitKeydown(index: number, e: KeyboardEvent) {
		if (e.key === 'Backspace' && !digits[index] && index > 0) {
			e.preventDefault();
			digits[index - 1] = '';
			inputRefs[index - 1]?.focus();
		} else if (e.key === 'ArrowLeft' && index > 0) {
			e.preventDefault();
			inputRefs[index - 1]?.focus();
		} else if (e.key === 'ArrowRight' && index < 5) {
			e.preventDefault();
			inputRefs[index + 1]?.focus();
		} else if (e.key === 'Enter' && isPinComplete) {
			e.preventDefault();
			submitCode();
		}
	}

	function handlePaste(e: ClipboardEvent) {
		const pasted = e.clipboardData?.getData('text') || '';
		const nums = pasted.replace(/\D/g, '').slice(0, 6);
		if (!nums) return;
		e.preventDefault();
		for (let i = 0; i < 6; i++) {
			digits[i] = nums[i] || '';
		}
		inputRefs[Math.min(nums.length, 5)]?.focus();
	}

	function submitCode(e?: SubmitEvent) {
		e?.preventDefault();
		if (!isPinComplete) return;
		store.claimDeviceSession(fullPin);
	}

	function generateStandalonePreview() {
		const code = issueStandaloneEvalCode();
		evalPreviewCode = code;
		const chars = code.split('');
		for (let i = 0; i < 6; i++) {
			digits[i] = chars[i] || '';
		}
	}

	async function generateWasmDemoCode() {
		wasmIssuing = true;
		wasmIssueError = null;
		try {
			const res = await wasmEnclave.issueDemoSession<{
				session_id: string;
				device_code?: string;
			}>('', 60);
			if (!res.ok || !res.data?.device_code) {
				wasmIssueError = res.error || 'Could not issue Rust WASM demo code';
				return;
			}
			wasmPinCode = res.data.device_code;
			const chars = res.data.device_code.split('');
			for (let i = 0; i < 6; i++) {
				digits[i] = chars[i] || '';
			}
			void deviceStore.refreshWasmSnapshot();
		} finally {
			wasmIssuing = false;
		}
	}

	const formattedEntered = $derived(
		store.deviceCode.length === 6
			? `${store.deviceCode.slice(0, 3)}-${store.deviceCode.slice(3)}`
			: store.deviceCode || codeParam
	);
</script>

<svelte:head>
	<title>Humbled — 1P* Device Authorization</title>
</svelte:head>

<WindowFrame title="1P*Auth.app" subtitle="Device Authorization" focused>
<div class="py-2 sm:py-4">
	{#if store.status === 'Idle'}
		<!-- Clean Enterprise Device Code Entry (OpenAI Codex / OAuth 2.0 Device Auth Style) -->
		<div class="max-w-md mx-auto space-y-6">
			<div class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 sm:p-8 shadow-2xl space-y-6">
				<div class="text-center space-y-3">
					<div class="inline-flex h-12 w-12 items-center justify-center rounded-xl bg-primary/20 text-primary border border-primary/40 mx-auto">
						<Icon name="lock" class="w-6 h-6" />
					</div>
					<div class="space-y-1">
						<p class="text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
							Device Authorization
						</p>
						<h2 class="text-xl font-semibold tracking-tight text-on-surface">
							{prefilledCode ? 'Confirm terminal connection' : 'Authorize terminal session'}
						</h2>
						<p class="text-sm text-on-surface-variant leading-relaxed">
							{#if prefilledCode}
								Your SSH terminal pre-filled code <strong class="font-mono text-primary">{prefilledCode.slice(0, 3)}-{prefilledCode.slice(3)}</strong>. Confirm this code matches your nearby SSH terminal (Apple AirDrop / iCloud-style proximity check) to defeat phishing or session hijacking, then click <strong class="text-on-surface">Connect &amp; Authorize</strong> to claim and burn this single-use PIN.
							{:else}
								Ensure your Humbled hardware is within close USB or BLE proximity, then enter the 6-digit one-time code displayed in your terminal when running <code class="font-mono text-xs text-primary">ssh</code> to prevent phishing or remote hijacking.
							{/if}
						</p>
					</div>
				</div>

				{#if prefilledCode}
					<div class="rounded-xl border border-primary/35 bg-primary/10 px-3.5 py-2.5 text-xs text-on-surface-variant flex items-center gap-2.5">
						<Icon name="verified" class="w-4 h-4 text-primary shrink-0" />
						<span>Single-use protection active: this PIN is not consumed until you explicitly click <strong class="text-on-surface">Connect &amp; Authorize</strong>.</span>
					</div>
				{/if}

				<form onsubmit={submitCode} class="space-y-5">
					<div class="flex items-center justify-center gap-1.5 sm:gap-2" onpaste={handlePaste}>
						{#each [0, 1, 2] as idx}
							<input
								bind:this={inputRefs[idx]}
								type="text"
								inputmode="numeric"
								autocomplete="one-time-code"
								maxlength={6}
								aria-label="Device code digit {idx + 1}"
								value={digits[idx]}
								oninput={(e) => handleDigitInput(idx, e)}
								onkeydown={(e) => handleDigitKeydown(idx, e)}
								class="w-11 h-14 sm:w-12 sm:h-15 text-center font-mono text-xl font-bold rounded-lg bg-surface-container-lowest border border-outline-variant/70 text-on-surface focus:border-primary focus:ring-1 focus:ring-primary/50 transition-all"
							/>
						{/each}
						<span class="text-outline font-mono text-lg px-0.5 select-none">-</span>
						{#each [3, 4, 5] as idx}
							<input
								bind:this={inputRefs[idx]}
								type="text"
								inputmode="numeric"
								autocomplete="one-time-code"
								maxlength={6}
								aria-label="Device code digit {idx + 1}"
								value={digits[idx]}
								oninput={(e) => handleDigitInput(idx, e)}
								onkeydown={(e) => handleDigitKeydown(idx, e)}
								class="w-11 h-14 sm:w-12 sm:h-15 text-center font-mono text-xl font-bold rounded-lg bg-surface-container-lowest border border-outline-variant/70 text-on-surface focus:border-primary focus:ring-1 focus:ring-primary/50 transition-all"
							/>
						{/each}
					</div>

					<button
						type="submit"
						disabled={!isPinComplete}
						class="w-full py-3 px-4 rounded-lg font-semibold text-sm transition-all cursor-pointer flex items-center justify-center gap-2
						{isPinComplete
							? 'bg-primary-container hover:bg-primary text-on-primary-container shadow-[0_0_24px_rgba(34,229,139,0.25)]'
							: 'bg-surface-container border border-outline-variant/40 text-outline cursor-not-allowed'}"
					>
						<span>Connect &amp; Authorize</span>
						<Icon name="arrow_right" class="w-4 h-4" />
					</button>
				</form>

				<div class="pt-4 border-t border-outline-variant/40 text-center space-y-2">
					<p class="text-xs text-on-surface-variant">
						Verification codes are single-use and expire automatically after 60 seconds.
					</p>
					<div class="text-[11px] font-mono text-outline">
						Terminal command: <code class="text-on-surface">humbled ssh &lt;host&gt;</code>
					</div>
				</div>
			</div>

			{#if !codeParam && !sessionParam && relayReachable === false && deviceStore.mode !== 'wasm'}
				<div class="rounded-xl border border-outline-variant/50 bg-surface-container-lowest p-4 space-y-3 text-xs">
					<div class="flex items-start justify-between gap-3">
						<div class="space-y-1">
							<p class="font-mono font-semibold text-on-surface">
								Standalone Preview Mode
							</p>
							<p class="text-on-surface-variant leading-relaxed">
								No local or ESP32 hardware relay is reachable at <code class="font-mono text-on-surface">{relayStore.displayEndpoint}</code>.
							</p>
						</div>
						{#if onboardingLocked}
							<span class="px-2.5 py-1.5 rounded border border-outline-variant/50 bg-surface-container text-outline font-mono text-[11px] shrink-0">
								Onboarding Completed
							</span>
						{:else}
							<a
								href="/onboarding"
								class="px-2.5 py-1.5 rounded border border-outline-variant/60 bg-surface-container text-on-surface hover:border-primary/40 hover:text-primary font-mono text-[11px] shrink-0 transition-colors"
							>
								Setup &amp; Onboarding
							</a>
						{/if}
					</div>

					<div class="flex flex-wrap items-center justify-between gap-2 pt-2 border-t border-outline-variant/30">
						<button
							type="button"
							onclick={generateStandalonePreview}
							class="px-3 py-1.5 rounded bg-primary/10 hover:bg-primary/20 border border-primary/30 text-primary font-mono text-[11px] font-semibold cursor-pointer transition-colors"
						>
							Issue Single-Use Preview Code
						</button>
						{#if evalPreviewCode}
							<span class="font-mono text-[11px] text-on-surface-variant">
								Preview PIN: <strong class="text-primary">{evalPreviewCode.slice(0, 3)}-{evalPreviewCode.slice(3)}</strong>
							</span>
						{/if}
					</div>
				</div>
			{:else if !codeParam && !sessionParam && deviceStore.mode === 'wasm'}
				<div class="rounded-xl border border-[var(--color-wasm-border)] bg-[var(--color-wasm-bg)] p-4 space-y-3 text-xs">
					<div class="flex items-start justify-between gap-3">
						<div class="space-y-1">
							<p class="font-mono font-semibold text-[var(--color-wasm)]">
								SIMULATED / SANDBOX ONLY · RUST WASM
							</p>
							<p class="text-on-surface-variant leading-relaxed">
								{#if onboardingLocked}
									Issue an authentic 6-digit single-use OAuth code verified against your active WASM 1P* enclave configuration.
								{:else}
									Issue an authentic 6-digit single-use OAuth code inside the browser Rust enclave (default 1P* demo passphrase: <strong class="text-on-surface">ha</strong>).
								{/if}
							</p>
						</div>
						{#if onboardingLocked}
							<span class="px-2.5 py-1.5 rounded border border-[var(--color-wasm-border)]/60 bg-surface-container text-outline font-mono text-[11px] shrink-0">
								1P* Sealed
							</span>
						{:else}
							<a
								href="/onboarding"
								class="px-2.5 py-1.5 rounded border border-[var(--color-wasm-border)] bg-surface-container text-[var(--color-wasm)] hover:opacity-90 font-mono text-[11px] shrink-0 transition-colors"
							>
								Customize 1P*
							</a>
						{/if}
					</div>

					<div class="flex flex-wrap items-center justify-between gap-2 pt-2 border-t border-[var(--color-wasm-border)]/40">
						<button
							type="button"
							onclick={generateWasmDemoCode}
							disabled={wasmIssuing}
							class="px-3 py-1.5 rounded bg-surface-container hover:bg-surface-container-high border border-[var(--color-wasm-border)] text-[var(--color-wasm)] font-mono text-[11px] font-semibold cursor-pointer transition-colors disabled:opacity-50"
						>
							{wasmIssuing ? 'Generating...' : 'Issue Rust WASM Demo Code'}
						</button>
						{#if wasmPinCode}
							<span class="font-mono text-[11px] text-on-surface-variant">
								WASM PIN: <strong class="text-[var(--color-wasm)]">{wasmPinCode.slice(0, 3)}-{wasmPinCode.slice(3)}</strong>
							</span>
						{/if}
					</div>
					{#if wasmIssueError}
						<p class="font-mono text-[11px] text-error">{wasmIssueError}</p>
					{/if}
				</div>
			{/if}
		</div>
	{:else if store.status === 'Loading'}
		<div class="max-w-md mx-auto rounded-2xl border border-outline-variant/60 bg-surface-container-low p-10 text-center space-y-4 shadow-2xl">
			<svg
				class="animate-spin h-8 w-8 text-primary mx-auto"
				xmlns="http://www.w3.org/2000/svg"
				fill="none"
				viewBox="0 0 24 24"
			>
				<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
				<path
					class="opacity-75"
					fill="currentColor"
					d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
				></path>
			</svg>
			<div class="space-y-1">
				<p class="text-sm font-semibold text-on-surface">
					Verifying one-time device code...
				</p>
				<p class="text-xs font-mono text-outline">
					{formattedEntered}
				</p>
			</div>
		</div>
	{:else if store.status === 'Challenging'}
		<!-- Clean Hardware Visual Verification Flow -->
		<div class="max-w-3xl mx-auto space-y-5">
			<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2 border-b border-outline-variant/40 pb-3">
				<div class="flex items-center gap-2.5">
					<span class="inline-flex h-2 w-2 rounded-full bg-primary animate-pulse"></span>
					<span class="text-xs font-mono font-semibold uppercase tracking-wider text-primary">
						Hardware Verification Required
					</span>
				</div>
				<div class="flex items-center gap-2.5">
					<span class="text-[11px] font-mono text-on-surface-variant">
						Single-Use Authorization • Key Protected
					</span>
					<span class="px-2 py-0.5 rounded-md bg-primary/15 border border-primary/40 font-mono text-[11px] font-bold text-primary">
						Round {store.round}{store.totalRounds > 1 ? ` of ${store.totalRounds}` : ''}
					</span>
				</div>
			</div>

			{#if store.isMock}
				<div class="rounded-lg border border-primary/30 bg-primary/10 px-4 py-2.5 text-xs font-mono text-primary flex items-center justify-between">
					<span>Standalone Preview • Multi-Round 1P* Passphrase</span>
					<span class="text-on-surface-variant">Round {store.round} of {store.totalRounds}</span>
				</div>
			{/if}

			<SessionCard
				sessionId={store.sessionId || sessionParam}
				fingerprint={store.fingerprint}
				digest={store.digest}
				remainingSeconds={store.remainingSeconds}
				urgency={store.timerUrgency}
				round={store.round}
				totalRounds={store.totalRounds}
				status={store.status}
				deviceCode={store.deviceCode}
			/>

			<ChallengeGrid
				buckets={store.buckets}
				colorBuckets={store.colorBuckets}
				grid={store.grid}
				colors={store.colors}
			/>

			{#if store.errorMessage}
				<div class="rounded-lg border border-[var(--color-wasm-border)] bg-[var(--color-wasm-bg)] px-4 py-2.5 text-xs font-mono text-[var(--color-wasm)]">
					{store.errorMessage}
				</div>
			{/if}

			<DirectionPad
				selectedDirection={store.selectedDirection}
				canSubmit={store.canSubmit}
				isSubmitting={store.isSubmitting}
				onSelect={(dir) => store.selectDirection(dir)}
				onSubmit={() => store.submit()}
				onCancel={() => store.cancel()}
			/>

			<PassphraseRoundHint round={store.round} totalRounds={store.totalRounds} />
		</div>
	{:else if store.status === 'Error'}
		<!-- Strictly Single-Use Rejection Screen (No Try Again / Reset) -->
		<div class="max-w-md mx-auto rounded-2xl border border-error/40 bg-surface-container-low p-7 sm:p-8 text-center space-y-5 shadow-2xl" role="alert">
			<div class="inline-flex h-12 w-12 items-center justify-center rounded-xl bg-error/20 text-error border border-error/40 mx-auto">
				<Icon name="warning" class="w-6 h-6" />
			</div>

			<div class="space-y-1.5">
				<div class="text-[11px] font-mono font-bold uppercase tracking-[0.2em] text-error">
					{#if store.deviceCodeErrorReason === 'consumed'}
						ONE-TIME CODE ALREADY USED
					{:else if store.deviceCodeErrorReason === 'offline'}
						HARDWARE RELAY UNREACHABLE
					{:else}
						INVALID VERIFICATION CODE
					{/if}
				</div>
				<h2 class="text-lg font-semibold text-on-surface">
					{#if store.deviceCodeErrorReason === 'consumed'}
						Code is no longer valid
					{:else if store.deviceCodeErrorReason === 'offline'}
						Unable to connect to hardware relay
					{:else}
						Device authorization not found
					{/if}
				</h2>
				<p class="text-xs text-on-surface-variant leading-relaxed">
					{store.errorMessage || 'This verification code is invalid or has already been consumed.'}
				</p>
			</div>

			{#if store.deviceCodeErrorReason === 'offline'}
				<div class="pt-1 flex justify-center gap-3">
					<a
						href="/settings"
						class="px-4 py-2 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container text-xs font-mono font-semibold transition-colors"
					>
						Configure Relay
					</a>
					<a
						href="/"
						class="px-4 py-2 rounded-lg bg-surface-container border border-outline-variant/60 text-on-surface text-xs font-mono font-semibold hover:border-primary/40 transition-colors"
					>
						Overview
					</a>
				</div>
			{:else}
				<div class="pt-2 border-t border-outline-variant/40 text-xs font-mono text-outline">
					Run <code class="text-on-surface">ssh</code> in your terminal to issue a fresh 6-digit code.
				</div>
			{/if}
		</div>
	{:else}
		<div class="max-w-xl mx-auto">
			<StatusBanner
				status={store.status}
				errorMessage={store.errorMessage}
				adminToken={store.adminToken}
				allowReset={false}
			/>
		</div>
	{/if}
</div>
</WindowFrame>
