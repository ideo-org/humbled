<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import Icon from '#lib/components/Icon.svelte';
	import KeyInfoModal from '#lib/components/KeyInfoModal.svelte';
	import SettingsFrame from '#lib/components/SettingsFrame.svelte';
	// SOFT-DISABLED: Multi-key CRUD and ongoing host settings are hidden in the enterprise single-key flow
	// in favor of one-time /onboarding. Kept intact here for potential future multi-key expansion.
	// import SSHKeyManager from '#lib/components/SSHKeyManager.svelte';
	import SetupWizard from '#lib/components/SetupWizard.svelte';
	import {
		fetchAdminInfo,
		fetchAuthPolicy,
		fetchSignerInfo,
		fetchTransportConfig,
		logoutAdminSession,
		startAdminSession,
		updateAuthPolicy,
		updateTransportMode,
		validateAdminSession
	} from '#lib/stores/api.js';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import { paletteStore } from '#lib/stores/palette.svelte.js';
	import { relayStore } from '#lib/stores/relay.svelte.js';
	import type { AuthPolicyInfo, SignerInfo, TransportConfigInfo, TransportMode } from '#lib/types/protocol.js';

	const onboardingLocked = $derived(
		deviceStore.mode === 'ble' || deviceStore.mode === 'local'
			? deviceStore.backendOnboarded
			: paletteStore.wasmOnboarded || Boolean(paletteStore.onboardingSeal?.sealed)
	);

	let relayInput = $state(relayStore.apiBase);
	let relaySavedFeedback = $state<string | null>(null);
	let isCheckingRelay = $state(false);
	let signerInfo = $state<SignerInfo | null>(null);
	let transportConfig = $state<TransportConfigInfo | null>(null);
	let transportFeedback = $state<string | null>(null);
	let isSavingTransport = $state(false);
	let isRelayOnline = $state(false);
	let showKeyModal = $state(false);
	let customIdleMinutes = $state(desktopStore.screensaverIdleMinutes);
	const screensaverPresets = [
		{ label: 'Off', minutes: 0 },
		{ label: '1m', minutes: 1 },
		{ label: '3m', minutes: 3 },
		{ label: '5m (Default)', minutes: 5 },
		{ label: '10m', minutes: 10 },
		{ label: '15m', minutes: 15 }
	];

	function selectScreensaverIdle(minutes: number) {
		desktopStore.setScreensaverIdleMinutes(minutes);
		customIdleMinutes = desktopStore.screensaverIdleMinutes;
	}

	function handleCustomIdleSubmit(e: SubmitEvent) {
		e.preventDefault();
		desktopStore.setScreensaverIdleMinutes(Number(customIdleMinutes));
		customIdleMinutes = desktopStore.screensaverIdleMinutes;
	}

	let adminToken = $state<string>('');
	let adminValid = $state(false);
	let adminMeta = $state<{
		mode: string;
		provider: string;
		totp_configured: boolean;
		redacted_summary: string;
	} | null>(null);
	let adminActionError = $state<string | null>(null);
	let adminActionStatus = $state<string | null>(null);
	let isStartingAdmin = $state(false);
	let authPolicy = $state<AuthPolicyInfo | null>(null);
	let policySshRounds = $state<number>(3);
	let policyAdminRounds = $state<number>(6);
	let policyDecoysEnabled = $state<boolean>(true);
	let policyNewPassword = $state<string>('');
	let isSavingPolicy = $state<boolean>(false);
	let policyFeedback = $state<string | null>(null);
	let policyError = $state<string | null>(null);

	async function probeRelay() {
		isCheckingRelay = true;
		const [infoRes, adminInfoRes, transportRes, policyRes] = await Promise.all([
			fetchSignerInfo(relayStore.apiBase),
			fetchAdminInfo(relayStore.apiBase),
			fetchTransportConfig(relayStore.apiBase),
			fetchAuthPolicy(relayStore.apiBase)
		]);
		isCheckingRelay = false;

		if (infoRes.ok && infoRes.data) {
			signerInfo = infoRes.data;
			isRelayOnline = true;
			if (infoRes.data.transport) {
				transportConfig = infoRes.data.transport;
				relayStore.setTransportMode(infoRes.data.transport.mode);
			}
		} else {
			signerInfo = null;
			isRelayOnline = false;
		}

		if (transportRes.ok && transportRes.data) {
			transportConfig = transportRes.data;
			relayStore.setTransportMode(transportRes.data.mode);
		}

		if (adminInfoRes.ok && adminInfoRes.data?.admin) {
			adminMeta = adminInfoRes.data.admin;
		} else {
			adminMeta = null;
		}

		const loadedPolicy = policyRes.ok && policyRes.data ? policyRes.data : adminInfoRes.data?.policy ?? null;
		if (loadedPolicy) {
			authPolicy = loadedPolicy;
			policySshRounds = loadedPolicy.ssh_min_rounds;
			policyAdminRounds = loadedPolicy.admin_min_rounds;
			policyDecoysEnabled = loadedPolicy.decoy_rounds_enabled;
		}
	}

	async function handleSavePolicy(e: SubmitEvent) {
		e.preventDefault();
		policyFeedback = null;
		policyError = null;
		if (!adminValid || !adminToken.trim()) {
			policyError = 'Authorize a privileged admin session above (6+ 1P* rounds) before modifying protocol settings.';
			return;
		}
		isSavingPolicy = true;
		const res = await updateAuthPolicy(
			{
				token: adminToken.trim(),
				ssh_min_rounds: policySshRounds,
				admin_min_rounds: policyAdminRounds,
				decoy_rounds_enabled: policyDecoysEnabled,
				new_password: policyNewPassword.trim() ? policyNewPassword.trim() : undefined
			},
			relayStore.apiBase
		);
		isSavingPolicy = false;
		if (res.ok && res.data) {
			authPolicy = res.data;
			policyNewPassword = '';
			policyFeedback = `1P* policy updated (SSH min=${res.data.ssh_min_rounds}, Admin min=${res.data.admin_min_rounds}).`;
		} else {
			policyError = res.error || 'Failed to update 1P* policy (admin token required).';
		}
	}

	async function handleSelectTransport(mode: TransportMode) {
		isSavingTransport = true;
		transportFeedback = null;
		relayStore.setTransportMode(mode);
		const res = await updateTransportMode(mode, relayStore.apiBase);
		isSavingTransport = false;
		if (res.ok && res.data) {
			transportConfig = res.data;
			transportFeedback =
				mode === 'usb'
					? 'USB-only policy enforced: /usb active, /esp32 disabled.'
					: mode === 'esp32'
						? 'ESP32-only policy active: /esp32 active, /usb disabled.'
						: 'Hybrid mode active: both /esp32 and /usb enabled.';
		} else if (!isRelayOnline) {
			transportFeedback = `Saved "${mode}" preference locally (start agent with --transport ${mode} to enforce on host).`;
		} else {
			transportFeedback = res.error || 'Failed to update host transport mode.';
		}
	}

	async function handleSaveRelay(e: SubmitEvent) {
		e.preventDefault();
		relayStore.setRelayUrl(relayInput);
		relayInput = relayStore.apiBase;
		relaySavedFeedback = `Endpoint set to ${relayStore.displayEndpoint}`;
		await probeRelay();
		setTimeout(() => {
			relaySavedFeedback = null;
		}, 3000);
	}

	async function applyPreset(url: string) {
		relayInput = url;
		relayStore.setRelayUrl(url);
		relaySavedFeedback = `Endpoint switched to ${relayStore.displayEndpoint}`;
		await probeRelay();
		setTimeout(() => {
			relaySavedFeedback = null;
		}, 3000);
	}

	async function handleStartAdminSession() {
		isStartingAdmin = true;
		adminActionError = null;
		adminActionStatus = null;
		const res = await startAdminSession(900, relayStore.apiBase);
		isStartingAdmin = false;
		if (res.ok && res.data) {
			if (res.data.device_code) {
				await goto(`/oauth/device?code=${encodeURIComponent(res.data.device_code)}`);
				return;
			}
			if (res.data.session_id) {
				await goto(`/oauth/device?session=${encodeURIComponent(res.data.session_id)}`);
				return;
			}
		}
		adminActionError = res.error || 'Failed to initiate hardware admin authorization.';
	}

	async function handleValidateToken() {
		adminActionError = null;
		adminActionStatus = null;
		if (!adminToken.trim()) {
			adminValid = false;
			return;
		}
		const res = await validateAdminSession(adminToken.trim(), relayStore.apiBase);
		if (res.ok && res.data?.valid) {
			adminValid = true;
			adminActionStatus = res.data.message || 'Admin session validated.';
		} else {
			adminValid = false;
			adminActionError = res.error || res.data?.message || 'Admin token invalid or expired.';
		}
	}

	async function handleLogoutAdmin() {
		if (!adminToken.trim()) return;
		await logoutAdminSession(adminToken.trim(), relayStore.apiBase);
		adminToken = '';
		adminValid = false;
		adminActionStatus = 'Admin session revoked.';
	}

	onMount(async () => {
		await deviceStore.whenReady();
		if (deviceStore.mode === 'disconnected' && !relayStore.apiBase) {
			isRelayOnline = false;
			return;
		}
		void probeRelay();
	});
</script>

<svelte:head>
	<title>Humbled — Settings & Relay Configuration</title>
</svelte:head>

<SettingsFrame subtitle="Policy & Relay">
<div class="space-y-6">
	<!-- Page Header -->
	<div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 border-b border-outline-variant/40 pb-5">
		<div class="space-y-1.5">
			<div class="inline-flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
				<Icon name="settings" class="w-3.5 h-3.5" />
				<span>Workstation & Enclave Configuration</span>
			</div>
			<h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-on-surface">
				Settings
			</h2>
			<p class="text-xs sm:text-sm text-on-surface-variant max-w-2xl">
				Configure your hardware coordinator endpoint, manage on-chip Ed25519 SSH keys, audit host diagnostics, and administer enclave access policies.
			</p>
		</div>

		<div class="flex items-center gap-2.5">
			{#if signerInfo}
				<button
					type="button"
					onclick={() => {
						showKeyModal = true;
					}}
					class="px-3.5 py-2 rounded-lg border border-outline-variant/60 bg-surface-container-low hover:bg-surface-container text-xs font-mono text-on-surface flex items-center gap-2 transition-colors cursor-pointer"
				>
					<Icon name="key" class="w-3.5 h-3.5 text-primary" />
					<span>Inspect Active Identity</span>
				</button>
			{/if}
			<a
				href="/oauth/device"
				class="px-3.5 py-2 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container text-xs font-mono font-semibold flex items-center gap-2 transition-colors whitespace-nowrap shrink-0"
			>
				<span>Device Auth</span>
				<Icon name="arrow_right" class="w-3.5 h-3.5" />
			</a>
		</div>
	</div>

	<!-- Top Grid: Hardware Relay Configuration + Admin Policy -->
	<div class="grid grid-cols-1 lg:grid-cols-12 gap-6">
		<!-- Hardware Relay Endpoint Configurator -->
		<section class="lg:col-span-7 rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-xl space-y-5">
			<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-outline-variant/40 pb-4">
				<div class="space-y-1">
					<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
						Relay Connection
					</span>
					<h3 class="text-base font-bold text-on-surface">Hardware Coordinator Endpoint</h3>
				</div>

				<div class="flex items-center gap-2">
					<span
						class="inline-flex items-center gap-2 px-3 py-1 rounded-full text-xs font-mono border {isRelayOnline
							? 'bg-primary-container/15 text-primary border-primary/40'
							: 'bg-surface-container text-on-surface-variant border-outline-variant/60'}"
					>
						<span class="h-2 w-2 rounded-full {isRelayOnline ? 'bg-primary' : 'bg-outline'}"></span>
						<span>{isCheckingRelay ? 'Checking...' : isRelayOnline ? 'Relay Online' : 'Unreachable'}</span>
					</span>
				</div>
			</div>

			<p class="text-xs text-on-surface-variant leading-relaxed">
				Point this console at your local <code class="text-on-surface font-mono">humbled-agent</code> HTTP relay
				(<code class="text-primary font-mono">http://127.0.0.1:9999</code>) or an ESP32 wireless bridge IP when operating from a cloud-hosted dashboard.
			</p>

			<form onsubmit={handleSaveRelay} class="space-y-3">
				<label for="relay-url-input" class="block text-[11px] font-mono uppercase tracking-wider text-on-surface-variant">
					Coordinator Base URL (Leave blank for Same-Origin)
				</label>
				<div class="flex flex-col sm:flex-row gap-2">
					<input
						id="relay-url-input"
						type="text"
						bind:value={relayInput}
						placeholder="http://127.0.0.1:9999"
						class="min-w-0 flex-1 px-3.5 py-2.5 bg-surface-container-lowest border border-outline-variant/60 rounded-lg text-xs font-mono text-on-surface placeholder:text-outline focus:outline-none focus:border-primary"
					/>
					<button
						type="submit"
						disabled={isCheckingRelay}
						class="px-4 py-2.5 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold transition-colors cursor-pointer whitespace-nowrap"
					>
						{isCheckingRelay ? 'Testing...' : 'Save & Test'}
					</button>
				</div>
			</form>

			<!-- Presets -->
			<div class="flex flex-wrap items-center gap-2">
				<span class="text-[11px] font-mono text-on-surface-variant">Quick Presets:</span>
				<button
					type="button"
					onclick={() => applyPreset('')}
					class="px-2.5 py-1 rounded-md border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-[11px] font-mono text-on-surface transition-colors cursor-pointer"
				>
					Same-Origin
				</button>
				<button
					type="button"
					onclick={() => applyPreset('http://127.0.0.1:9999')}
					class="px-2.5 py-1 rounded-md border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-[11px] font-mono text-on-surface transition-colors cursor-pointer"
				>
					Local Agent (127.0.0.1:9999)
				</button>
				<button
					type="button"
					onclick={() => applyPreset('http://127.0.0.1:8080')}
					class="px-2.5 py-1 rounded-md border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-[11px] font-mono text-on-surface transition-colors cursor-pointer"
				>
					Local Bridge (127.0.0.1:8080)
				</button>
			</div>

			{#if relaySavedFeedback}
				<div class="p-3 rounded-xl bg-primary-container/10 border border-primary/40 text-primary text-xs font-mono flex items-center gap-2">
					<Icon name="check" class="w-4 h-4 shrink-0" />
					<span>{relaySavedFeedback}</span>
				</div>
			{/if}

			<!-- Live Enclave Summary -->
			<div class="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-2">
				<div class="sm:col-span-2 p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
					<span class="text-[10px] font-mono uppercase text-on-surface-variant">Active Endpoint</span>
					<p class="font-mono text-xs text-primary break-all" title={relayStore.displayEndpoint}>
						{relayStore.displayEndpoint}
					</p>
				</div>
				<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
					<span class="text-[10px] font-mono uppercase text-on-surface-variant">Protocol / Firmware</span>
					<p class="font-mono text-xs text-on-surface truncate">
						{signerInfo?.version?.implementation || (isRelayOnline ? 'HMBL v1' : 'Offline')}
					</p>
				</div>
				<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
					<span class="text-[10px] font-mono uppercase text-on-surface-variant">Key Fingerprint</span>
					<p class="font-mono text-xs text-on-surface truncate" title={signerInfo?.public_key?.fingerprint}>
						{signerInfo?.public_key?.fingerprint || 'Unavailable'}
					</p>
				</div>
			</div>
		</section>

		<!-- Admin & TOTP Authorization Policy -->
		<section class="lg:col-span-5 rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-xl space-y-5 flex flex-col justify-between">
			<div class="space-y-4">
				<div class="flex items-center justify-between border-b border-outline-variant/40 pb-4">
					<div class="space-y-1">
						<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
							Administrative Access
						</span>
						<h3 class="text-base font-bold text-on-surface">TOTP & Privileged Session</h3>
					</div>
					<span class="px-2.5 py-0.5 rounded-full text-[10px] font-mono border {adminValid ? 'bg-primary-container/15 text-primary border-primary/40' : 'bg-surface-container text-on-surface-variant border-outline-variant/60'}">
						{adminValid ? 'Admin Active' : 'Standard Scope'}
					</span>
				</div>

				<div class="grid grid-cols-2 gap-2.5 font-mono text-xs">
					<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
						<span class="text-[10px] uppercase text-on-surface-variant">Auth Mode</span>
						<p class="text-on-surface truncate">{adminMeta?.mode || signerInfo?.auth?.mode || 'visual-1p'}</p>
					</div>
					<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
						<span class="text-[10px] uppercase text-on-surface-variant">Second Factor</span>
						<p class="text-primary">
							{adminMeta?.totp_configured || signerInfo?.auth?.totp_augmented ? 'TOTP Enforced' : 'Visual Matrix'}
						</p>
					</div>
				</div>

				<p class="text-xs text-on-surface-variant leading-relaxed">
					Privileged keystore changes on hardware enclaves can require an interactive admin challenge. Initiate a 15-minute hardware admin approval window below.
				</p>

				{#if adminActionError}
					<div class="p-3 rounded-xl bg-error-container/30 border border-error/40 text-error text-xs font-mono">
						{adminActionError}
					</div>
				{/if}

				{#if adminActionStatus}
					<div class="p-3 rounded-xl bg-primary-container/10 border border-primary/40 text-primary text-xs font-mono">
						{adminActionStatus}
					</div>
				{/if}
			</div>

			<div class="space-y-3 pt-2 border-t border-outline-variant/40">
				<button
					type="button"
					onclick={handleStartAdminSession}
					disabled={!isRelayOnline || isStartingAdmin}
					class="w-full py-2.5 px-4 rounded-lg bg-primary-container hover:bg-primary disabled:opacity-45 text-on-primary-container font-mono text-xs font-semibold transition-colors cursor-pointer flex items-center justify-center gap-2 whitespace-nowrap"
				>
					<Icon name="lock" class="w-4 h-4 shrink-0" />
					<span>{isStartingAdmin ? 'Requesting Admin Code...' : 'Authorize Privileged Session'}</span>
				</button>

				<div class="flex flex-col sm:flex-row sm:items-center gap-2">
					<input
						type="password"
						bind:value={adminToken}
						placeholder="Admin token"
						class="min-w-0 flex-1 px-3 py-2 bg-surface-container-lowest border border-outline-variant/60 rounded-lg text-xs font-mono text-on-surface placeholder:text-outline focus:outline-none focus:border-primary"
					/>
					<div class="flex items-center gap-2 shrink-0">
						<button
							type="button"
							onclick={handleValidateToken}
							disabled={!isRelayOnline || !adminToken.trim()}
							class="px-3 py-2 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high disabled:opacity-45 text-xs font-mono text-on-surface cursor-pointer"
						>
							Verify
						</button>
						{#if adminValid}
							<button
								type="button"
								onclick={handleLogoutAdmin}
								class="px-3 py-2 rounded-lg border border-error/40 bg-error-container/30 text-xs font-mono text-error cursor-pointer"
							>
								Revoke
							</button>
						{/if}
					</div>
				</div>
			</div>
		</section>
	</div>

	<!-- 1P* Protocol & Adaptive Difficulty Authorization -->
	<section class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-xl space-y-5">
		<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-outline-variant/40 pb-4">
			<div class="space-y-1">
				<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
					1P* Hardened Protocol
				</span>
				<h3 class="text-base font-bold text-on-surface">
					Adaptive Difficulty, Enclave-Sealed Legend &amp; Config Authorization
				</h3>
			</div>
			<span class="px-2.5 py-1 rounded-full text-[11px] font-mono border {adminValid ? 'bg-primary-container/15 text-primary border-primary/40' : 'bg-surface-container text-on-surface-variant border-outline-variant/60'}">
				{adminValid ? 'Config Unlocked (Admin)' : 'Config Locked (Requires Admin 1P*)'}
			</span>
		</div>

		{#if !isRelayOnline}
			<div class="p-3 rounded-xl border border-outline-variant/60 bg-surface-container text-xs font-mono text-on-surface-variant">
				Note: Host policy configuration &amp; admin sessions require a running <code class="text-on-surface">humbled-agent</code> over USB-C / local HTTP ({relayStore.displayEndpoint}). Read-only in WASM / BLE modes.
			</div>
		{/if}

		{#if (authPolicy?.ssh_recent_failures ?? 0) > 0 || (authPolicy?.ssh_lockout_remaining_secs ?? 0) > 0}
			<div
				role="alert"
				class="p-3.5 rounded-xl border border-error/50 bg-error-container/25 text-xs font-mono flex flex-wrap items-center justify-between gap-2"
			>
				<span class="text-error font-bold">
					⚠ Brute-Force Alert: +{authPolicy?.ssh_recent_failures ?? 0} persistent failure penalty latched (never resets with time; steps down exponentially per cleared login) — variadic difficulty escalated to {authPolicy?.ssh_effective_rounds} rounds{authPolicy?.ssh_lockout_remaining_secs ? ` (${authPolicy.ssh_lockout_remaining_secs}s lockout remaining)` : ''}.
				</span>
			</div>
		{/if}

		<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3 font-mono text-xs">
			<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
				<span class="text-[10px] uppercase text-on-surface-variant">Protocol &amp; Legend</span>
				<p class="text-primary font-semibold">
					{authPolicy?.protocol || '1P*'} • {authPolicy?.legend_rotation === 'enclave-sealed' ? 'Enclave-Sealed Legend' : 'One-Time Sealed'}
				</p>
			</div>
			<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
				<span class="text-[10px] uppercase text-on-surface-variant">SSH Effective Rounds</span>
				<p class="text-on-surface font-semibold">
					{authPolicy?.ssh_effective_rounds ?? 2} rounds
					{#if (authPolicy?.ssh_recent_failures ?? 0) > 0}
						<span class="text-amber-400 ml-1">(+{authPolicy?.ssh_recent_failures} escalated)</span>
					{/if}
				</p>
			</div>
			<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
				<span class="text-[10px] uppercase text-on-surface-variant">Admin / Config Rounds</span>
				<p class="text-primary font-semibold">
					{authPolicy?.admin_effective_rounds ?? 6} rounds (Hardened)
				</p>
			</div>
			<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
				<span class="text-[10px] uppercase text-on-surface-variant">Decoy Skip Rounds</span>
				<p class="text-on-surface font-semibold">
					{authPolicy ? (authPolicy.decoy_rounds_enabled ? 'Active (Length Masked)' : 'Disabled') : 'Active'}
				</p>
			</div>
		</div>

		<form onsubmit={handleSavePolicy} class="space-y-4 pt-2 border-t border-outline-variant/40">
			<div class="grid grid-cols-1 sm:grid-cols-3 gap-3 font-mono text-xs">
				<div class="space-y-1">
					<label for="ssh-rounds-input" class="block text-[10px] uppercase text-on-surface-variant">
						SSH Min Rounds (1–30)
					</label>
					<input
						id="ssh-rounds-input"
						type="number"
						min={1}
						max={30}
						disabled={!adminValid || isSavingPolicy}
						bind:value={policySshRounds}
						class="w-full px-3 py-2 rounded-lg bg-surface-container-lowest border border-outline-variant/60 text-on-surface disabled:opacity-50"
					/>
				</div>
				<div class="space-y-1">
					<label for="admin-rounds-input" class="block text-[10px] uppercase text-on-surface-variant">
						Admin Min Rounds (3–30)
					</label>
					<input
						id="admin-rounds-input"
						type="number"
						min={3}
						max={30}
						disabled={!adminValid || isSavingPolicy}
						bind:value={policyAdminRounds}
						class="w-full px-3 py-2 rounded-lg bg-surface-container-lowest border border-outline-variant/60 text-on-surface disabled:opacity-50"
					/>
				</div>
				<div class="space-y-1">
					<label for="new-1p-password" class="block text-[10px] uppercase text-on-surface-variant">
						Rotate 1P* Password (Optional)
					</label>
					<input
						id="new-1p-password"
						type="password"
						maxlength={64}
						disabled={!adminValid || isSavingPolicy}
						bind:value={policyNewPassword}
						placeholder="1–64 UTF-8 chars"
						class="w-full px-3 py-2 rounded-lg bg-surface-container-lowest border border-outline-variant/60 text-on-surface placeholder:text-outline disabled:opacity-50"
					/>
				</div>
			</div>

			<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
				<label class="inline-flex items-center gap-2 text-xs font-mono text-on-surface-variant cursor-pointer">
					<input
						type="checkbox"
						disabled={!adminValid || isSavingPolicy}
						bind:checked={policyDecoysEnabled}
						class="rounded border-outline-variant/60 bg-surface-container-lowest text-primary"
					/>
					<span>Insert cyclic decoy Skip rounds to conceal password length</span>
				</label>

				<button
					type="submit"
					disabled={!adminValid || isSavingPolicy || !isRelayOnline}
					class="px-4 py-2 rounded-lg bg-primary-container hover:bg-primary disabled:opacity-45 text-on-primary-container font-mono text-xs font-semibold transition-colors cursor-pointer"
				>
					{isSavingPolicy ? 'Updating 1P* Policy...' : 'Save 1P* Configuration'}
				</button>
			</div>

			{#if policyError}
				<div class="p-3 rounded-xl bg-error-container/30 border border-error/40 text-error text-xs font-mono">
					{policyError}
				</div>
			{/if}
			{#if policyFeedback}
				<div class="p-3 rounded-xl bg-primary-container/10 border border-primary/40 text-primary text-xs font-mono">
					{policyFeedback}
				</div>
			{/if}
		</form>
	</section>

	<!-- Communication Channels & Security Policy (/usb & /esp32) -->
	<section class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-xl space-y-4">
		<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-outline-variant/40 pb-4">
			<div class="space-y-1">
				<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
					Hardware Transport Policy
				</span>
				<h3 class="text-base font-bold text-on-surface">
					USB Serial &amp; ESP32 Communication Channels
				</h3>
			</div>

			<div class="flex items-center gap-2 font-mono text-xs">
				<a href="/settings/usb" class="px-2.5 py-1 rounded border border-outline-variant/60 bg-surface-container hover:border-primary/40 text-on-surface whitespace-nowrap">
					/settings/usb
				</a>
				<a href="/settings/esp32" class="px-2.5 py-1 rounded border border-outline-variant/60 bg-surface-container hover:border-primary/40 text-on-surface whitespace-nowrap">
					/settings/esp32
				</a>
			</div>
		</div>

		<p class="text-xs text-on-surface-variant leading-relaxed">
			Both direct USB serial (<code class="font-mono text-on-surface">/settings/usb</code> — ideal for MacBook/Linux USB-C without an ESP32 LCD) and ESP32 bridge (<code class="font-mono text-on-surface">/settings/esp32</code>) are enabled by default. Restrict to <strong class="text-on-surface">USB Direct Only</strong> when operating purely over physical USB cable for tightened surface isolation.
		</p>

		<div class="grid grid-cols-1 md:grid-cols-3 gap-3">
			<button
				type="button"
				disabled={isSavingTransport || transportConfig?.locked}
				onclick={() => handleSelectTransport('both')}
				class="p-4 rounded-xl border text-left transition-colors cursor-pointer disabled:opacity-50 {relayStore.transportMode === 'both'
					? 'border-primary bg-primary-container/15'
					: 'border-outline-variant/60 bg-surface-container-lowest hover:border-outline-variant'}"
			>
				<div class="font-mono text-xs font-bold text-on-surface">Hybrid: ESP32 + USB (Default)</div>
				<p class="text-[11px] text-on-surface-variant mt-1">Both <code class="font-mono">/esp32</code> and <code class="font-mono">/usb</code> enabled</p>
			</button>

			<button
				type="button"
				disabled={isSavingTransport || transportConfig?.locked}
				onclick={() => handleSelectTransport('usb')}
				class="p-4 rounded-xl border text-left transition-colors cursor-pointer disabled:opacity-50 {relayStore.transportMode === 'usb'
					? 'border-primary bg-primary-container/15'
					: 'border-outline-variant/60 bg-surface-container-lowest hover:border-outline-variant'}"
			>
				<div class="font-mono text-xs font-bold text-primary">USB Direct Only (Hardened)</div>
				<p class="text-[11px] text-on-surface-variant mt-1">Strictly local USB serial; disables <code class="font-mono">/esp32</code></p>
			</button>

			<button
				type="button"
				disabled={isSavingTransport || transportConfig?.locked}
				onclick={() => handleSelectTransport('esp32')}
				class="p-4 rounded-xl border text-left transition-colors cursor-pointer disabled:opacity-50 {relayStore.transportMode === 'esp32'
					? 'border-primary bg-primary-container/15'
					: 'border-outline-variant/60 bg-surface-container-lowest hover:border-outline-variant'}"
			>
				<div class="font-mono text-xs font-bold text-on-surface">ESP32 Bridge Only</div>
				<p class="text-[11px] text-on-surface-variant mt-1">Routes relay over embedded ESP32 bridge</p>
			</button>
		</div>

		{#if transportFeedback}
			<div class="p-3 rounded-xl bg-primary-container/10 border border-primary/40 text-primary text-xs font-mono">
				{transportFeedback}
			</div>
		{/if}
	</section>

	<!-- SOFT-DISABLED: Enterprise policy uses one immutable hardware Ed25519 key provisioned during
	     one-time /onboarding rather than ongoing multi-key creation/switching/deletion.
	     Kept commented out for potential future multi-key support.
	<SSHKeyManager
		adminToken={adminValid ? adminToken.trim() : null}
		isSignerOnline={isRelayOnline}
		onKeyChanged={probeRelay}
	/>
	-->
	<section class="rounded-2xl border border-outline-variant/50 bg-surface-container-lowest p-5 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
		<div class="space-y-1">
			<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">Single Immutable Identity Active</span>
			<h3 class="text-sm font-bold text-on-surface">Multi-Key Management Disabled</h3>
			<p class="text-xs text-on-surface-variant">
				Humbled provisions one immutable Ed25519 SSH key during one-time onboarding for clean enterprise compliance.
			</p>
		</div>
		{#if onboardingLocked}
			<button
				type="button"
				disabled
				aria-disabled="true"
				class="px-4 py-2 rounded-lg bg-surface-container text-on-surface-variant border border-outline-variant/40 font-mono text-xs font-semibold shrink-0 cursor-not-allowed opacity-75"
			>
				Onboarding Already Completed
			</button>
		{:else}
			<a
				href="/onboarding"
				class="px-4 py-2 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold shrink-0 transition-colors"
			>
				Open /onboarding →
			</a>
		{/if}
	</section>

	<!-- Screensaver & Idle Timeout -->
	<section class="rounded-2xl border border-outline-variant/50 bg-surface-container-lowest p-5 space-y-4">
		<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
			<div class="space-y-1">
				<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">Origin.app Screensaver</span>
				<h3 class="text-sm font-bold text-on-surface">Idle Screensaver Timeout</h3>
				<p class="text-xs text-on-surface-variant">
					{#if desktopStore.screensaverIdleMinutes === 0}
						Screensaver is currently disabled.
					{:else}
						Launches the Episode I* crawl screensaver after {desktopStore.screensaverIdleMinutes} minute{desktopStore.screensaverIdleMinutes === 1 ? '' : 's'} of inactivity.
					{/if}
				</p>
			</div>
			<button
				type="button"
				onclick={() => desktopStore.openScreensaver()}
				class="px-3.5 py-2 rounded-lg border border-outline-variant/70 bg-surface-container hover:border-primary/50 font-mono text-xs text-on-surface cursor-pointer transition-colors shrink-0"
			>
				Preview Screensaver ▶
			</button>
		</div>

		<div class="flex flex-wrap items-center gap-2">
			{#each screensaverPresets as preset (preset.minutes)}
				{@const active = desktopStore.screensaverIdleMinutes === preset.minutes}
				<button
					type="button"
					onclick={() => selectScreensaverIdle(preset.minutes)}
					class="px-3 py-1.5 rounded-lg border font-mono text-xs transition-colors cursor-pointer {active
						? 'border-primary bg-primary-container/20 text-primary font-semibold'
						: 'border-outline-variant/60 bg-surface-container hover:border-outline-variant text-on-surface-variant hover:text-on-surface'}"
				>
					{preset.label}
				</button>
			{/each}

			<form onsubmit={handleCustomIdleSubmit} class="flex items-center gap-1.5 ml-auto">
				<label for="screensaver-idle-custom" class="text-[11px] font-mono text-on-surface-variant">
					Custom (min):
				</label>
				<input
					id="screensaver-idle-custom"
					type="number"
					min="0"
					max="120"
					step="1"
					bind:value={customIdleMinutes}
					class="w-16 px-2 py-1 rounded-lg border border-outline-variant/70 bg-surface-container text-xs font-mono text-on-surface focus:outline-none focus:border-primary"
				/>
				<button
					type="submit"
					class="px-2.5 py-1 rounded-lg border border-outline-variant/70 bg-surface-container hover:border-primary/50 text-xs font-mono text-on-surface cursor-pointer transition-colors"
				>
					Set
				</button>
			</form>
		</div>
	</section>

	<!-- Guided Setup & Diagnostics Wizard -->
	<SetupWizard />
</div>
</SettingsFrame>

<KeyInfoModal
	isOpen={showKeyModal}
	info={signerInfo}
	onClose={() => {
		showKeyModal = false;
	}}
/>
