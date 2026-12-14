<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import AppIcon, { type AppIconKind } from '#lib/components/AppIcon.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import KeyInfoModal from '#lib/components/KeyInfoModal.svelte';
	import { fetchAuthPolicy, fetchSignerInfo } from '#lib/stores/api.js';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import { paletteStore } from '#lib/stores/palette.svelte.js';
	import { relayStore } from '#lib/stores/relay.svelte.js';
	import type { AuthPolicyInfo, SignerInfo } from '#lib/types/protocol.js';

	let signerInfo = $state<SignerInfo | null>(null);
	let authPolicy = $state<AuthPolicyInfo | null>(null);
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
			authPolicy = null;
			isRelayOnline = false;
			if (paletteStore.onboardingSeal?.sealed) {
				isOnboarded = true;
			}
			return;
		}

		// Do not probe live relay info for WASM simulator as if it were physical hardware
		if (deviceStore.mode === 'wasm') {
			signerInfo = null;
			isRelayOnline = false;
			if (paletteStore.onboardingSeal?.sealed) {
				isOnboarded = true;
			}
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
			signerInfo = null;
			isRelayOnline = false;
		}
		if (policyRes.ok && policyRes.data) {
			authPolicy = policyRes.data;
			if (policyRes.data.onboarded) {
				isOnboarded = true;
			}
		} else {
			authPolicy = null;
			if (paletteStore.onboardingSeal?.sealed) {
				isOnboarded = true;
			}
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

	const isPhysicalConnected = $derived(deviceStore.isHardwareOrSimulator);
	const hasPhysicalPeripheral = $derived(
		(deviceStore.mode === 'ble' && deviceStore.dabaoOnline) ||
			(deviceStore.mode === 'local' && deviceStore.hardwareAttached)
	);
	const rememberedHw = $derived(deviceStore.rememberedHardware);
	const hasHardwareIdentity = $derived(
		isPhysicalConnected || Boolean(rememberedHw) || Boolean(paletteStore.onboardingSeal?.sealed)
	);
	const isReturningUser = $derived(hasHardwareIdentity || Boolean(desktopStore.lastRoute));

	// Never show ephemeral WASM sim keys in place of a user's real hardware SSH key
	const hardwarePubLine = $derived(
		isPhysicalConnected
			? deviceStore.authorizedKeysLine || signerInfo?.public_key?.authorized_keys_line || ''
			: rememberedHw?.authorizedKeysLine || paletteStore.onboardingSeal?.authorizedKeysLine || ''
	);

	const hardwareFingerprint = $derived(
		isPhysicalConnected
			? deviceStore.fingerprint || signerInfo?.public_key?.fingerprint || ''
			: rememberedHw?.fingerprint || paletteStore.onboardingSeal?.fingerprint || ''
	);

	const hardwareDeviceTitle = $derived(
		isPhysicalConnected
			? deviceStore.deviceName || 'Humbled Hardware'
			: rememberedHw
				? `${rememberedHw.deviceName} (Offline — Reconnect to Sign)`
				: paletteStore.onboardingSeal?.sealed
					? 'Sealed Humbled Key (Reconnect Hardware)'
					: ''
	);

	const baoForbidden = $derived(!deviceStore.isLocalRelay);
	const activityForbidden = $derived(deviceStore.mode === 'wasm' || deviceStore.mode === 'disconnected');
	const activityReasonShort = $derived(
		deviceStore.mode === 'wasm' ? 'Disabled in Sim' : 'Connect Hardware'
	);
	const onboardingLocked = $derived(
		isPhysicalConnected
			? isOnboarded || deviceStore.backendOnboarded
			: paletteStore.wasmOnboarded || Boolean(paletteStore.onboardingSeal?.sealed)
	);
	const onboardingDisabledReason = $derived(
		onboardingLocked
			? 'Already completed'
			: deviceStore.mode === 'ble'
				? '⊘ USB-C required'
				: null
	);
	const baoReasonShort = $derived(
		deviceStore.mode === 'ble'
			? 'USB-C / Sim req.'
			: deviceStore.mode === 'wasm'
				? 'WASM only (use CLI sim)'
				: baoForbidden
					? 'Connect Bao / Sim'
					: deviceStore.mode === 'local'
						? 'USB-C Ready'
						: 'Dev Bao Sim'
	);

	const desktopFolders: {
		href?: string;
		label: string;
		sub: string;
		icon: AppIconKind;
		isBao?: boolean;
		isActivity?: boolean;
		isOnboarding?: boolean;
		action?: () => void;
	}[] = [
		{ href: '/home', label: 'Humbled Home', sub: 'ideomind.org', icon: 'folder' },
		{ href: '/github', label: 'GitHub Repo', sub: 'ideo-org/humbled', icon: 'github' },
		{ href: '/mission', label: 'Mission & Docs', sub: 'Episode I*', icon: 'folder' },
		{ href: '/onboarding', label: 'Onboarding.app', sub: 'Setup Key', icon: 'onboarding', isOnboarding: true },
		{ href: '/terminal', label: 'Terminal.app', sub: 'ssh -vv Test', icon: 'terminal' },
		{ href: '/sandbox', label: 'Sandbox.app', sub: 'WASM Demo', icon: 'sandbox' },
		{ href: '/sandbox-bao', label: 'Sandbox-Bao.app', sub: 'Baochip Lab', icon: 'sandbox-bao', isBao: true },
		{ href: '/activity', label: 'Activity Monitor.app', sub: 'Year Stats', icon: 'activity', isActivity: true }
	];
</script>

<svelte:head>
	<title>Humbled OS — Hardware-Enforced SSH Desktop</title>
</svelte:head>

<div class="flex-1 md:min-h-0 md:overflow-y-auto flex flex-col justify-between gap-6 py-1">
	<!-- Traditional macOS Desktop Split: Quiet Left/Center Workspace + Classic Right Desktop Icons -->
	<div class="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
		<!-- Left / Center: Clean Contextual Welcome (New User) or Remembered Hardware Key (Existing User) + Quick PIN -->
		<div class="lg:col-span-8 space-y-5">
			{#if (authPolicy?.ssh_recent_failures ?? 0) > 0 || (authPolicy?.ssh_lockout_remaining_secs ?? 0) > 0}
				<!-- Brute-Force Attempt & Escalation Alert -->
				<div
					role="alert"
					class="rounded-2xl border border-error/50 bg-error-container/25 px-4 py-3.5 flex flex-wrap items-center justify-between gap-3 shadow-lg"
				>
					<div class="flex items-start gap-2.5 text-xs font-mono">
						<Icon name="warning" class="w-4 h-4 text-error shrink-0 mt-0.5" />
						<div class="space-y-0.5">
							<p class="font-bold text-error uppercase tracking-wider">
								Brute-Force Attempt Alert
							</p>
							<p class="text-on-surface-variant">
								+{authPolicy?.ssh_recent_failures ?? 0} persistent escalation penalty latched — variadic difficulty raised to <strong class="text-on-surface">{authPolicy?.ssh_effective_rounds} rounds</strong> (steps down exponentially per cleared login{authPolicy?.ssh_lockout_remaining_secs ? ` · Lockout active (${authPolicy.ssh_lockout_remaining_secs}s)` : ''}).
							</p>
						</div>
					</div>
					<a
						href="/settings"
						class="px-3 py-1.5 rounded-lg border border-error/40 bg-error-container/40 hover:bg-error-container/60 text-error font-mono text-[11px] font-semibold transition-colors whitespace-nowrap"
					>
						Inspect Telemetry →
					</a>
				</div>
			{/if}

			{#if !hasPhysicalPeripheral}
				<div
					role="alert"
					data-testid="no-peripheral-alert"
					class="rounded-2xl border border-error/50 bg-error-container/25 px-4 py-3.5 flex flex-wrap items-center justify-between gap-3 shadow-lg"
				>
					<div class="flex items-start gap-2.5 text-xs font-mono">
						<Icon name="warning" class="w-4 h-4 text-error shrink-0 mt-0.5" />
						<div class="space-y-0.5">
							<p class="font-bold text-error uppercase tracking-wider">
								No Device Connected via Bluetooth or USB Peripheral
							</p>
							<p class="text-on-surface-variant">
								{#if deviceStore.mode === 'ble' && !deviceStore.dabaoOnline}
									Bluetooth BLE bridge is paired, but the Baochip UART peripheral is not responding (<code class="text-on-surface">DEVICE_ABSENT</code>).
								{:else if deviceStore.mode === 'simulator'}
									Connected to local dev Baochip simulator (<code class="text-on-surface">humbled simulator</code>) — no physical USB-C or Bluetooth hardware peripheral is attached.
								{:else if deviceStore.mode === 'wasm'}
									Running in browser WASM Simulation — no physical hardware device is connected via Bluetooth (BLE) or USB-C.
								{:else}
									No hardware device detected via Bluetooth (BLE) or USB-C peripheral. Connect Baochip over USB-C or pair via Bluetooth to authorize with real silicon.
								{/if}
							</p>
						</div>
					</div>
					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						class="px-3.5 py-1.5 rounded-lg border border-error/45 bg-error-container/40 hover:bg-error-container/65 text-error font-mono text-[11px] font-semibold cursor-pointer transition-colors whitespace-nowrap"
					>
						Connect Bluetooth / USB →
					</button>
				</div>
			{/if}

			{#if isReturningUser && desktopStore.lastRoute}
				<!-- Returning User Session Resume Bar -->
				<div class="rounded-2xl border border-primary/40 bg-surface-container-low/85 backdrop-blur-xl px-4 py-3 flex flex-wrap items-center justify-between gap-3 shadow-lg">
					<div class="flex items-center gap-2.5 text-xs font-mono">
						<span class="w-2 h-2 rounded-full bg-primary"></span>
						<span class="text-on-surface-variant">
							Welcome back · Last open app:
							<strong class="text-on-surface">{desktopStore.lastRoute}</strong>
						</span>
					</div>
					<a
						href={desktopStore.lastRoute}
						class="px-3.5 py-1.5 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold transition-colors whitespace-nowrap"
					>
						Resume Last Page →
					</a>
				</div>
			{/if}

			{#if hasHardwareIdentity}
				<!-- Existing User: Remembered or Active Physical Hardware SSH Key -->
				<section
					aria-label="Remembered Hardware SSH Key"
					class="rounded-2xl border border-outline-variant/70 bg-surface-container-low/90 backdrop-blur-xl p-5 sm:p-6 shadow-xl space-y-4"
				>
					<div class="flex flex-wrap items-start justify-between gap-3">
						<div class="space-y-1 min-w-0">
							<div class="flex items-center gap-2 text-[11px] font-mono uppercase tracking-wider {isPhysicalConnected ? 'text-primary' : 'text-on-surface-variant'}">
								<span class="w-2 h-2 rounded-full {isPhysicalConnected ? 'bg-primary animate-pulse' : 'bg-outline'}"></span>
								<span>{isPhysicalConnected ? `${deviceStore.transportBadge} Connected` : 'Remembered Hardware Key'}</span>
							</div>
							<h1 class="text-lg sm:text-xl font-bold text-on-surface tracking-tight break-words">
								{hardwareDeviceTitle}
							</h1>
							{#if hardwareFingerprint}
								<p class="text-xs font-mono text-primary break-all">
									{hardwareFingerprint}{isPhysicalConnected && deviceStore.owcCounter !== null ? ` • OWC #${deviceStore.owcCounter}` : ''}
								</p>
							{/if}
						</div>

						<div class="flex flex-wrap items-center gap-2 shrink-0 font-mono text-xs">
							{#if isPhysicalConnected}
								<button
									type="button"
									onclick={() => deviceStore.disconnect()}
									class="px-3 py-1.5 rounded-lg border border-error/40 bg-error-container/25 hover:bg-error-container/40 text-error cursor-pointer transition-colors"
								>
									Disconnect
								</button>
							{:else if rememberedHw}
								<button
									type="button"
									onclick={() => deviceStore.forgetRememberedHardware()}
									class="px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container hover:text-error text-on-surface-variant cursor-pointer transition-colors"
								>
									Forget
								</button>
							{/if}
							<button
								type="button"
								onclick={() => deviceStore.openConnectModal()}
								class="px-3.5 py-1.5 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-semibold cursor-pointer transition-colors"
							>
								{isPhysicalConnected ? 'Manage' : 'Reconnect Device'}
							</button>
						</div>
					</div>

					{#if hardwarePubLine}
						<div class="rounded-xl border border-outline-variant/50 bg-surface-container-lowest p-3.5 space-y-1.5 font-mono text-xs">
							<div class="flex items-center justify-between text-[10px] uppercase text-on-surface-variant">
								<span>Your SSH Public Key (authorized_keys)</span>
								<div class="flex items-center gap-3">
									<button
										type="button"
										onclick={() => copyValue(hardwarePubLine, 'pub')}
										class="text-primary hover:underline cursor-pointer"
									>
										{copiedField === 'pub' ? 'Copied!' : 'Copy SSH Key'}
									</button>
									{#if signerInfo}
										<button
											type="button"
											onclick={() => (showKeyModal = true)}
											class="text-on-surface-variant hover:text-on-surface cursor-pointer"
										>
											Key Info
										</button>
									{/if}
								</div>
							</div>
							<div class="text-[11px] text-on-surface break-all leading-relaxed select-all">
								{hardwarePubLine}
							</div>
						</div>
					{/if}
				</section>
			{:else}
				<!-- New User: Clean, Honest Intro + Curiosity-Driven Exploration -->
				<section
					aria-label="Welcome to Humbled"
					class="rounded-2xl border border-outline-variant/70 bg-surface-container-low/90 backdrop-blur-xl p-6 sm:p-8 shadow-xl space-y-5 die-pattern"
				>
					<div class="space-y-2.5 max-w-2xl">
						<div class="inline-flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
							<Icon name="verified" class="w-3.5 h-3.5 shrink-0" />
							<span>Humbled OS · Hardware SSH Enclave</span>
						</div>
						<h1 class="text-2xl sm:text-3xl font-bold tracking-tight text-on-surface leading-tight">
							Your laptop can ask. The chip decides.
						</h1>
						<p class="text-sm text-on-surface-variant leading-relaxed">
							Keep SSH private keys off your workstation inside Baochip silicon and approve logins with shoulder-surf-proof 1P* challenges. New here? Open <strong class="text-on-surface">Launchpad</strong> to explore all apps or try the interactive demo right away.
						</p>
					</div>

					<div class="flex flex-wrap items-center gap-3 pt-1 font-mono text-xs">
						<button
							type="button"
							onclick={() => desktopStore.openLaunchpad()}
							class="px-4 py-2.5 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-semibold inline-flex items-center gap-2 cursor-pointer transition-colors"
						>
							<span>Open Launchpad</span>
						</button>
						<button
							type="button"
							onclick={() => deviceStore.openConnectModal()}
							class="px-4 py-2.5 rounded-xl border border-outline-variant/70 bg-surface-container hover:border-primary/50 text-on-surface cursor-pointer transition-colors"
						>
							Connect Baochip Hardware
						</button>
						<a
							href="/sandbox"
							class="px-4 py-2.5 rounded-xl border border-outline-variant/70 bg-surface-container-lowest hover:border-primary/50 text-on-surface-variant hover:text-primary transition-colors"
						>
							Try Interactive 1P* Demo →
						</a>
					</div>
				</section>
			{/if}

			{#if isPhysicalConnected}
				<!-- Authorize SSH PIN Card (Single clean action strip for CLI logins) -->
				<section
					aria-label="Quick 6-Digit PIN Authorization"
					class="rounded-2xl border border-primary/35 bg-surface-container-low/90 backdrop-blur-xl p-5 shadow-lg space-y-3"
				>
					<div class="flex items-center justify-between gap-2">
						<div class="flex items-center gap-2">
							<Icon name="pin" class="w-4 h-4 text-primary shrink-0" />
							<h2 class="text-xs sm:text-sm font-bold uppercase tracking-wider font-mono text-on-surface">
								Authorize SSH Request
							</h2>
						</div>
						<span class="text-[11px] font-mono text-primary whitespace-nowrap">One-Time 6-Digit PIN</span>
					</div>

					<form onsubmit={handleOpenDeviceCode} class="space-y-2">
						<div class="flex flex-col sm:flex-row gap-2.5">
							<input
								type="text"
								inputmode="numeric"
								maxlength={7}
								bind:value={devicePinInput}
								placeholder="6-digit PIN (e.g. 482910)"
								aria-label="Enter 6-digit device authorization code"
								class="flex-1 px-3.5 py-2.5 bg-surface-container-lowest border border-outline-variant/60 rounded-xl text-xs sm:text-sm font-mono tracking-[0.18em] text-on-surface placeholder:tracking-normal placeholder:text-outline focus:outline-none focus:border-primary tabular-nums"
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
				</section>
			{/if}
		</div>

		<!-- Right Column: Traditional Unboxed macOS Desktop Folder & App Icons -->
		<aside
			aria-label="Live Desktop Applications"
			class="lg:col-span-4 lg:justify-self-end w-full lg:w-auto"
		>
			<div class="grid grid-cols-3 sm:grid-cols-6 lg:grid-cols-2 gap-3 sm:gap-4">
				{#each desktopFolders as item (item.label)}
					{@const isBaoForbidden = Boolean(item.isBao) && baoForbidden}
					{@const isActivityForbidden = Boolean(item.isActivity) && activityForbidden}
					{@const isOnboardingDisabled = Boolean(item.isOnboarding) && Boolean(onboardingDisabledReason)}
					{#if isOnboardingDisabled}
						<button
							type="button"
							disabled
							aria-disabled="true"
							title={`Onboarding.app — ${onboardingDisabledReason} (disabled)`}
							class="p-2.5 rounded-xl border border-transparent opacity-60 cursor-not-allowed flex flex-col items-center text-center gap-1.5 w-full lg:w-32"
						>
							<AppIcon kind={item.icon} size="lg" forbidden={true} class="shadow-md" />
							<span class="text-[11px] font-medium leading-tight drop-shadow-sm text-on-surface-variant">
								{item.label}
							</span>
							<span class="text-[9px] font-mono text-outline leading-tight whitespace-nowrap">
								{onboardingDisabledReason}
							</span>
						</button>
					{:else if isBaoForbidden}
						<button
							type="button"
							disabled
							aria-disabled="true"
							title="Sandbox-Bao.app — Disabled ({baoReasonShort}: glitch/tamper labs require USB-C)"
							class="p-2.5 rounded-xl border border-transparent opacity-60 cursor-not-allowed flex flex-col items-center text-center gap-1.5 w-full lg:w-32"
						>
							<AppIcon kind={item.icon} size="lg" forbidden={true} class="shadow-md" />
							<span class="text-[11px] font-medium leading-tight drop-shadow-sm text-on-surface-variant">
								{item.label}
							</span>
							<span class="text-[9px] font-mono text-outline leading-tight whitespace-nowrap">
								⊘ {baoReasonShort}
							</span>
						</button>
					{:else if isActivityForbidden}
						<button
							type="button"
							disabled
							aria-disabled="true"
							title="Activity Monitor.app — Disabled ({activityReasonShort}: hardware telemetry is unavailable in WASM Simulation)"
							class="p-2.5 rounded-xl border border-transparent opacity-60 cursor-not-allowed flex flex-col items-center text-center gap-1.5 w-full lg:w-32"
						>
							<AppIcon kind={item.icon} size="lg" forbidden={true} class="shadow-md" />
							<span class="text-[11px] font-medium leading-tight drop-shadow-sm text-on-surface-variant">
								{item.label}
							</span>
							<span class="text-[9px] font-mono text-outline leading-tight whitespace-nowrap">
								⊘ {activityReasonShort}
							</span>
						</button>
					{:else}
						<a
							href={item.href}
							title={item.label}
							class="p-2.5 rounded-xl hover:bg-white/6 border border-transparent hover:border-white/15 transition-all flex flex-col items-center text-center gap-1.5 group w-full lg:w-32"
						>
							<AppIcon kind={item.icon} size="lg" class="shadow-md" />
							<span class="text-[11px] font-medium leading-tight drop-shadow-sm text-on-surface group-hover:text-primary">
								{item.label}
							</span>
						</a>
					{/if}
				{/each}

				<button
					type="button"
					onclick={() => desktopStore.openLaunchpad()}
					class="p-2.5 rounded-xl hover:bg-white/6 border border-transparent hover:border-white/15 transition-all flex flex-col items-center text-center gap-1.5 group cursor-pointer w-full lg:w-32"
				>
					<AppIcon kind="launchpad" size="lg" class="shadow-md" />
					<span class="text-[11px] font-medium leading-tight text-on-surface group-hover:text-primary drop-shadow-sm">
						All Apps…
					</span>
				</button>
			</div>
		</aside>
	</div>
</div>

<KeyInfoModal
	isOpen={showKeyModal}
	info={signerInfo}
	onClose={() => {
		showKeyModal = false;
	}}
/>
