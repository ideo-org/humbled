<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import Icon from '#lib/components/Icon.svelte';
	import KeyInfoModal from '#lib/components/KeyInfoModal.svelte';
	import { fetchAuthPolicy, fetchSignerInfo } from '#lib/stores/api.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import { paletteStore } from '#lib/stores/palette.svelte.js';
	import { relayStore } from '#lib/stores/relay.svelte.js';
	import type { SignerInfo } from '#lib/types/protocol.js';

	let signerInfo = $state<SignerInfo | null>(null);
	let isRelayOnline = $state<boolean | null>(null);
	let isOnboarded = $state<boolean>(false);
	let devicePinInput = $state('');
	let pinError = $state<string | null>(null);
	let copiedField = $state<'fp' | 'pub' | null>(null);
	let showKeyModal = $state(false);

	// Strictly OAuth 2.0 ?code= flow (legacy sess_ input intentionally removed)
	$effect(() => {
		const code = page.url.searchParams.get('code');
		if (code) {
			goto(`/oauth/device?code=${encodeURIComponent(code)}`, { replaceState: true });
		}
	});

	async function syncOverviewState() {
		await deviceStore.whenReady();
		if (deviceStore.mode === 'disconnected') {
			signerInfo = null;
			isRelayOnline = false;
			if (paletteStore.onboardingSeal?.sealed) {
				isOnboarded = true;
			}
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
			signerInfo = null;
			isRelayOnline = false;
		}
		if (policyRes.ok && policyRes.data?.onboarded) {
			isOnboarded = true;
		} else if (paletteStore.onboardingSeal?.sealed) {
			isOnboarded = true;
		}
	}

	onMount(() => {
		void syncOverviewState();
	});

	$effect(() => {
		const _mode = deviceStore.mode;
		const _fp = deviceStore.fingerprint;
		void _mode;
		void _fp;
		void syncOverviewState();
	});

	function handleOpenDeviceCode(e: SubmitEvent) {
		e.preventDefault();
		const cleaned = devicePinInput.replace(/\D/g, '');
		if (cleaned.length !== 6) {
			pinError = 'Enter the 6-digit PIN shown in your terminal.';
			return;
		}
		pinError = null;
		goto(`/oauth/device?code=${encodeURIComponent(cleaned)}`);
	}

	function copyValue(text: string | undefined, kind: 'fp' | 'pub') {
		if (!text) return;
		navigator.clipboard.writeText(text);
		copiedField = kind;
		setTimeout(() => {
			if (copiedField === kind) copiedField = null;
		}, 1800);
	}

	const displayPubLine = $derived(
		deviceStore.authorizedKeysLine ||
			signerInfo?.public_key?.authorized_keys_line ||
			paletteStore.onboardingSeal?.authorizedKeysLine ||
			''
	);

	const displayFingerprint = $derived(
		deviceStore.fingerprint ||
			signerInfo?.public_key?.fingerprint ||
			paletteStore.onboardingSeal?.fingerprint ||
			''
	);

	const activeStatusLabel = $derived(
		deviceStore.isConnected
			? `${deviceStore.transportBadge} (${deviceStore.statusText})`
			: isRelayOnline === true
				? 'Connected'
				: isRelayOnline === false
					? 'Disconnected'
					: 'Probing...'
	);
</script>

<svelte:head>
	<title>Humbled — Hardware-Enforced SSH Authenticator</title>
</svelte:head>

<div class="space-y-8">
	<!-- Hero Header -->
	<section
		in:fly={{ y: 10, duration: 240 }}
		class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 sm:p-8 shadow-2xl die-pattern"
	>
		<div class="flex flex-col lg:flex-row lg:items-center justify-between gap-6">
			<div class="space-y-3 max-w-2xl">
				<div class="inline-flex items-center gap-2 px-3 py-1 rounded-full border border-primary/30 bg-primary-container/10 text-primary text-[11px] font-mono uppercase tracking-[0.18em] sm:whitespace-nowrap">
					<Icon name="verified" class="w-3.5 h-3.5 shrink-0" />
					<span>Humbled Hardware-Enforced SSH Signer</span>
				</div>
				<h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-on-surface leading-tight">
					Zero-Knowledge 1P* SSH Authorization anchored in Dabao Silicon.
				</h2>
				<p class="text-sm text-on-surface-variant leading-relaxed">
					Pair your Humbled device wirelessly via <strong class="text-primary font-mono">BLE</strong>, attach over <strong class="text-on-surface font-mono">USB-C</strong>, or explore the full Rust enclave in-browser via <strong class="text-amber-300 font-mono">WASM Sandbox</strong>.
				</p>
			</div>

			<div class="flex flex-wrap items-center gap-3 shrink-0">
				<button
					type="button"
					onclick={() => deviceStore.openConnectModal()}
					class="px-5 py-2.5 rounded-xl font-mono text-xs font-semibold flex items-center gap-2 transition-all cursor-pointer {deviceStore.isConnected
						? 'border border-primary/50 bg-primary/15 hover:bg-primary/25 text-primary'
						: 'bg-primary-container hover:bg-primary text-on-primary-container shadow-lg shadow-primary/20'}"
				>
					<Icon name={deviceStore.mode === 'ble' ? 'bluetooth' : 'usb'} class="w-4 h-4" />
					<span>
						{deviceStore.isConnected
							? `${deviceStore.transportBadge} Connected`
							: 'Connect Humbled Device'}
					</span>
				</button>

				<a
					href={isOnboarded ? '/oauth/device' : '/onboarding'}
					class="px-4 py-2.5 rounded-xl border border-outline-variant/70 bg-surface-container hover:bg-surface-container-high text-on-surface font-mono text-xs font-medium flex items-center gap-2 transition-colors"
				>
					<Icon name={isOnboarded ? 'pin' : 'verified'} class="w-4 h-4 text-primary" />
					<span>{isOnboarded ? 'Enter Device Code' : 'Start Onboarding'}</span>
				</a>

				<a
					href="https://humbled.ideomind.org"
					target="_blank"
					rel="noopener noreferrer"
					class="px-4 py-2.5 rounded-xl border border-outline-variant/70 bg-surface-container hover:bg-surface-container-high text-on-surface font-mono text-xs font-medium flex items-center gap-2 transition-colors"
				>
					<span>humbled.ideomind.org ↗</span>
				</a>
			</div>
		</div>
	</section>

	<!-- Core Cards Grid -->
	<div class="grid grid-cols-1 lg:grid-cols-12 gap-6">
		<!-- Strictly ?code= OAuth Device Authorization Card -->
		<section class="lg:col-span-6 rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl flex flex-col justify-between space-y-5">
			<div class="space-y-4">
				<div class="flex items-center justify-between border-b border-outline-variant/40 pb-3">
					<div class="flex items-center gap-2">
						<Icon name="pin" class="w-4 h-4 text-primary" />
						<h3 class="text-sm font-bold uppercase tracking-wider font-mono text-on-surface">
							Authorize SSH Request
						</h3>
					</div>
					<span class="text-[11px] font-mono text-primary whitespace-nowrap shrink-0">One-Time 6-Digit PIN</span>
				</div>

				<p class="text-xs text-on-surface-variant leading-relaxed">
					Run <code class="text-on-surface font-mono bg-surface-container px-1.5 py-0.5 rounded">humbled ssh user@host</code> in your terminal, then enter the 6-digit verification PIN to claim and solve your <strong class="text-on-surface font-mono">1P*</strong> hardware challenge.
				</p>

				<form onsubmit={handleOpenDeviceCode} class="space-y-3">
					<div class="flex flex-col sm:flex-row gap-2.5">
						<input
							type="text"
							inputmode="numeric"
							maxlength={7}
							bind:value={devicePinInput}
							placeholder="6-digit PIN (e.g. 482910)"
							aria-label="Enter 6-digit device authorization code"
							class="flex-1 px-4 py-2.5 bg-surface-container-lowest border border-outline-variant/60 rounded-xl text-sm font-mono tracking-[0.2em] text-on-surface placeholder:tracking-normal placeholder:text-outline focus:outline-none focus:border-primary tabular-nums"
						/>
						<button
							type="submit"
							class="px-5 py-2.5 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold transition-colors cursor-pointer whitespace-nowrap"
						>
							Authorize PIN →
						</button>
					</div>
					{#if pinError}
						<p class="text-xs font-mono text-error">{pinError}</p>
					{/if}
				</form>
			</div>

			<div class="pt-4 border-t border-outline-variant/40 flex flex-wrap items-center justify-between gap-2 text-[11px] font-mono text-on-surface-variant">
				<span>OAuth 2.0 Device Flow • Strictly Single-Use</span>
				<a href="/onboarding" class="text-primary hover:underline">
					{isOnboarded ? 'View Sealed Onboarding →' : 'Setup Palette & Key →'}
				</a>
			</div>
		</section>

		<!-- Single Immutable SSH Public Key & Enclave Connection Card -->
		<section class="lg:col-span-6 rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl flex flex-col justify-between space-y-5">
			<div class="space-y-4">
				<div class="flex items-center justify-between border-b border-outline-variant/40 pb-3">
					<div class="flex items-center gap-2">
						<Icon name="memory" class="w-4 h-4 text-primary" />
						<h3 class="text-sm font-bold uppercase tracking-wider font-mono text-on-surface">
							Hardware Enclave Status
						</h3>
					</div>
					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						class="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[11px] font-mono border cursor-pointer transition-colors {deviceStore.isConnected || isRelayOnline
							? deviceStore.mode === 'wasm'
								? 'bg-amber-500/10 text-amber-300 border-amber-500/40'
								: 'bg-primary-container/15 text-primary border-primary/40'
							: 'bg-surface-container text-on-surface-variant border-outline-variant/60 hover:border-primary/40'}"
					>
						<span
							class="h-1.5 w-1.5 rounded-full {deviceStore.isConnected || isRelayOnline
								? deviceStore.mode === 'wasm'
									? 'bg-amber-400'
									: 'bg-primary'
								: 'bg-outline'}"
						></span>
						<span>{activeStatusLabel}</span>
					</button>
				</div>

				<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1.5 font-mono text-xs">
					<div class="flex items-center justify-between text-[10px] uppercase text-on-surface-variant">
						<span>{deviceStore.isSimulated ? 'Simulated WASM Ed25519 Fingerprint' : 'Single Ed25519 Fingerprint'}</span>
						{#if displayFingerprint}
							<button
								type="button"
								onclick={() => copyValue(displayFingerprint, 'fp')}
								class="text-primary hover:underline cursor-pointer"
							>
								{copiedField === 'fp' ? 'Copied' : 'Copy'}
							</button>
						{/if}
					</div>
					<div class="text-primary truncate select-all">
						{displayFingerprint || 'Connect your BLE/USB device or launch WASM Sandbox'}
					</div>
				</div>

				<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1.5 font-mono text-xs">
					<div class="flex items-center justify-between text-[10px] uppercase text-on-surface-variant">
						<span>SSH Public Key (authorized_keys)</span>
						{#if displayPubLine}
							<button
								type="button"
								onclick={() => copyValue(displayPubLine, 'pub')}
								class="text-primary hover:underline cursor-pointer"
							>
								{copiedField === 'pub' ? 'Copied!' : 'Copy Public Key'}
							</button>
						{/if}
					</div>
					<div class="text-on-surface break-all text-[11px] leading-relaxed select-all">
						{displayPubLine || 'No device connected yet — click Connect Humbled Device above.'}
					</div>
				</div>
			</div>

			<div class="flex flex-wrap items-center justify-between gap-3 pt-2 border-t border-outline-variant/40">
				<span class="text-[11px] font-mono text-on-surface-variant">
					{#if deviceStore.isConnected}
						{deviceStore.deviceName}{deviceStore.owcCounter !== null ? ` • OWC #${deviceStore.owcCounter}` : ''}
					{:else if signerInfo?.auth?.totp_augmented}
						Auth Policy: 1P* + TOTP
					{:else}
						Auth Policy: 1P* Rotating Legend
					{/if}
				</span>
				<div class="flex items-center gap-2">
					{#if deviceStore.isConnected}
						<button
							type="button"
							onclick={() => deviceStore.disconnect()}
							class="px-3 py-1.5 rounded-lg border border-error/40 bg-error-container/25 hover:bg-error-container/40 text-xs font-mono text-error cursor-pointer"
						>
							Disconnect
						</button>
					{/if}
					{#if signerInfo}
						<button
							type="button"
							onclick={() => {
								showKeyModal = true;
							}}
							class="px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-xs font-mono text-on-surface cursor-pointer"
						>
							Public Key Info
						</button>
					{/if}
					<a
						href="/onboarding"
						class="px-3 py-1.5 rounded-lg border border-primary/40 bg-primary-container/10 hover:bg-primary-container/20 text-xs font-mono text-primary"
					>
						{isOnboarded ? 'Sealed Profile →' : 'Onboard Device →'}
					</a>
				</div>
			</div>
		</section>
	</div>

	<!-- Product & Official Sandbox Destinations -->
	<section class="grid grid-cols-1 md:grid-cols-3 gap-4">
		<a
			href="/onboarding"
			class="rounded-2xl border border-outline-variant/50 hover:border-primary/40 bg-surface-container-low p-5 space-y-2 transition-colors group block"
		>
			<div class="flex items-center justify-between">
				<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Step 01 • One-Time</span>
				<Icon name="verified" class="w-4 h-4 text-primary" />
			</div>
			<h4 class="text-sm font-bold text-on-surface group-hover:text-primary transition-colors">
				Guided Onboarding &amp; Accessible <span class="whitespace-nowrap">Palette →</span>
			</h4>
			<p class="text-xs text-on-surface-variant leading-relaxed">
				Pick colorblind-safe colors, test dynamic TRNG legend rotation, set your cyclic 1P* passphrase, and seal one permanent SSH identity.
			</p>
		</a>

		<a
			href="https://humbled.ideomind.org"
			target="_blank"
			rel="noopener noreferrer"
			class="rounded-2xl border border-outline-variant/50 hover:border-primary/40 bg-surface-container-low p-5 space-y-2 transition-colors group block"
		>
			<div class="flex items-center justify-between">
				<span class="text-[11px] font-mono uppercase tracking-wider text-primary">About Humbled</span>
				<Icon name="lock" class="w-4 h-4 text-on-surface-variant group-hover:text-primary" />
			</div>
			<h4 class="text-sm font-bold text-on-surface group-hover:text-primary transition-colors">
				Hardware Spec &amp; Architecture ↗
			</h4>
			<p class="text-xs text-on-surface-variant leading-relaxed">
				Explore Baochip Dabao silicon integration, the 1P* anti-CCTV challenge whitepaper, and full security audits at humbled.ideomind.org.
			</p>
		</a>

		<div class="rounded-2xl border border-outline-variant/50 bg-surface-container-low p-5 space-y-3 flex flex-col justify-between">
			<div class="space-y-2">
				<div class="flex items-center justify-between">
					<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Rust WASM Lab</span>
					<Icon name="developer_board" class="w-4 h-4 text-primary" />
				</div>
				<h4 class="text-sm font-bold text-on-surface">
					Hardware Sandbox &amp; Playground
				</h4>
				<p class="text-xs text-on-surface-variant leading-relaxed">
					Exercise the real Rust enclave in WebAssembly — visual 1P* rounds, glitch-sensor telemetry, tamper zeroization, and OWC rollback defense.
				</p>
			</div>
			<div class="flex items-center gap-2 pt-1 font-mono text-xs">
				<a
					href="/sandbox"
					class="px-3 py-1.5 rounded-lg bg-primary/15 border border-primary/40 text-primary hover:bg-primary/25 transition-colors"
				>
					Open /sandbox →
				</a>
				<a
					href="/playground"
					class="px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container text-on-surface hover:border-primary/40 transition-colors"
				>
					/playground
				</a>
			</div>
		</div>
	</section>
</div>

<KeyInfoModal
	isOpen={showKeyModal}
	info={signerInfo}
	onClose={() => {
		showKeyModal = false;
	}}
/>
