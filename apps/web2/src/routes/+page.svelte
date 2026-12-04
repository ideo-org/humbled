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

	const baoForbidden = $derived(deviceStore.mode !== 'ble' && deviceStore.mode !== 'local');
	const baoReasonShort = $derived(
		deviceStore.mode === 'wasm'
			? 'Unsupported device'
			: baoForbidden
				? 'Connect device'
				: 'Hardware Ready'
	);

	const desktopEntries: {
		href: string;
		label: string;
		desc: string;
		icon: AppIconKind;
		isBao?: boolean;
	}[] = [
		{
			href: '/home',
			label: 'Home.app',
			desc: 'humbled.ideomind.org',
			icon: 'home'
		},
		{
			href: '/mission',
			label: 'Mission.app',
			desc: 'Episode I* & Origin',
			icon: 'mission'
		},
		{
			href: '/github',
			label: 'GitHub.app',
			desc: 'ideo-org/humbled',
			icon: 'github'
		},
		{
			href: '/onboarding',
			label: 'Onboarding.app',
			desc: '1P* Palette & Seal',
			icon: 'onboarding'
		},
		{
			href: '/oauth/device',
			label: '1P* Auth.app',
			desc: '6-Digit PIN Flow',
			icon: 'auth'
		},
		{
			href: '/sandbox',
			label: 'Sandbox.app',
			desc: 'WASM Enclave Sim',
			icon: 'sandbox'
		},
		{
			href: '/sandbox-bao',
			label: 'Sandbox-Bao.app',
			desc: 'Baochip Hardware',
			icon: 'sandbox-bao',
			isBao: true
		},
		{
			href: '/settings',
			label: 'Settings.app',
			desc: 'USB, BLE & Policy',
			icon: 'settings'
		},
		{
			href: '/settings/about',
			label: 'About.app',
			desc: '1P/1P* Whitepapers',
			icon: 'about'
		}
	];
</script>

<svelte:head>
	<title>Humbled OS — Live Hardware-Enforced SSH Desktop</title>
</svelte:head>

<div class="space-y-4">
	<!-- Ubuntu-Live Top Hardware & Quick-PIN Widgets -->
	<div class="grid grid-cols-1 lg:grid-cols-12 gap-4 items-stretch">
		<aside
			aria-label="Dabao Silicon Desktop Widget"
			class="lg:col-span-6 rounded-2xl bg-surface-container-low/90 backdrop-blur-xl border border-outline-variant/70 p-4 sm:p-5 flex flex-col justify-between gap-3 shadow-lg"
		>
			<div class="flex items-start justify-between gap-3">
				<div class="space-y-0.5 min-w-0">
					<div class="flex items-center gap-1.5 text-[11px] font-mono uppercase tracking-wider text-primary">
						<Icon name="memory" class="w-3.5 h-3.5 shrink-0" />
						<span>Dabao Silicon · {activeStatusLabel}</span>
					</div>
					<div class="text-base font-mono font-bold text-on-surface tabular-nums break-words">
						{deviceStore.isConnected
							? deviceStore.deviceName || deviceStore.shortFingerprint || deviceStore.transportBadge
							: isOnboarded
								? 'Sealed Key Ready'
								: 'No Chip Paired — Try WASM Live'}
					</div>
					<div class="flex flex-wrap items-center gap-x-2 gap-y-0.5 text-[11px] font-mono text-on-surface-variant">
						<span class="truncate max-w-[260px] sm:max-w-xs">
							{displayFingerprint || 'Hardware Ed25519 Enclave'}
						</span>
						{#if deviceStore.owcCounter !== null}
							<span class="shrink-0 text-primary">• OWC #{deviceStore.owcCounter}</span>
						{/if}
					</div>
				</div>

				<div class="flex items-center gap-2 shrink-0">
					{#if deviceStore.isConnected}
						<button
							type="button"
							onclick={() => deviceStore.disconnect()}
							class="px-3 py-1.5 rounded-lg border border-error/40 bg-error-container/25 hover:bg-error-container/40 text-[11px] font-mono text-error cursor-pointer transition-colors"
						>
							Disconnect
						</button>
					{/if}
					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						class="px-3 py-1.5 rounded-lg border border-outline-variant/70 bg-surface-container hover:border-primary/50 text-[11px] font-mono font-medium text-on-surface cursor-pointer transition-colors"
					>
						{deviceStore.isConnected ? 'Manage' : 'Pair / WASM'}
					</button>
				</div>
			</div>

			{#if displayPubLine}
				<div class="flex flex-wrap items-center justify-between gap-2 pt-2 border-t border-outline-variant/40 text-[11px] font-mono">
					<span class="text-on-surface-variant truncate max-w-full sm:max-w-[70%] select-all">{displayPubLine}</span>
					<div class="flex items-center gap-3 shrink-0">
						<button
							type="button"
							onclick={() => copyValue(displayPubLine, 'pub')}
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
								Info
							</button>
						{/if}
					</div>
				</div>
			{/if}
		</aside>

		<section
			aria-label="Quick 6-Digit PIN Authorization"
			class="lg:col-span-6 rounded-2xl bg-surface-container-low/90 backdrop-blur-xl border border-primary/35 p-4 sm:p-5 flex flex-col justify-between gap-3 shadow-lg"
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
				<div class="flex flex-col sm:flex-row gap-2">
					<input
						type="text"
						inputmode="numeric"
						maxlength={7}
						bind:value={devicePinInput}
						placeholder="Enter 6-digit PIN (e.g. 482910)"
						aria-label="Enter 6-digit device authorization code"
						class="flex-1 px-3.5 py-2 bg-surface-container-lowest border border-outline-variant/60 rounded-xl text-xs sm:text-sm font-mono tracking-[0.18em] text-on-surface placeholder:tracking-normal placeholder:text-outline focus:outline-none focus:border-primary tabular-nums"
					/>
					<button
						type="submit"
						class="px-4 py-2 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold transition-colors cursor-pointer whitespace-nowrap"
					>
						Authorize PIN →
					</button>
				</div>
				{#if pinError}
					<p class="text-xs font-mono text-error">{pinError}</p>
				{/if}
			</form>
		</section>
	</div>

	<!-- Ubuntu-Live Desktop App Grid -->
	<section
		aria-label="Humbled OS Live Desktop"
		class="rounded-2xl border border-outline-variant/60 bg-surface-container-lowest/55 backdrop-blur-sm p-5 sm:p-8 space-y-6 shadow-xl"
	>
		<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-outline-variant/40 pb-4">
			<div class="space-y-1">
				<div class="inline-flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
					<span class="w-2 h-2 rounded-full bg-primary animate-pulse"></span>
					<span>Humbled OS · Live Session</span>
				</div>
				<h2 class="text-xl sm:text-2xl font-bold tracking-tight text-on-surface">
					Try Humbled OS Applications
				</h2>
				<p class="text-xs text-on-surface-variant">
					<span class="font-mono text-primary/90">Your laptop can ask. The chip decides.</span>
					Launch any app right from the desktop or bottom Dock — test the Rust enclave live in <strong class="text-on-surface font-mono">Sandbox.app</strong>, or attach Baochip hardware for <strong class="text-on-surface font-mono">Sandbox-Bao.app</strong>.
				</p>
			</div>

			<div class="flex flex-wrap items-center gap-2 shrink-0 font-mono text-xs">
				<a
					href="/sandbox"
					class="px-3.5 py-2 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-semibold transition-colors whitespace-nowrap"
				>
					Try Sandbox.app →
				</a>
				<button
					type="button"
					onclick={() => desktopStore.openGuide()}
					class="px-3.5 py-2 rounded-xl border border-outline-variant/70 bg-surface-container hover:border-primary/50 text-on-surface cursor-pointer transition-colors whitespace-nowrap"
				>
					How 1P* Works
				</button>
			</div>
		</div>

		<div
			aria-label="Live Desktop Applications"
			class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-5 gap-3.5 sm:gap-4"
		>
			{#each desktopEntries as app (app.href)}
				{@const isBaoForbidden = Boolean(app.isBao) && baoForbidden}
				<a
					href={app.href}
					title={isBaoForbidden ? `Sandbox-Bao.app — ${baoReasonShort}` : `${app.label} — ${app.desc}`}
					class="p-4 sm:p-5 rounded-2xl border transition-all flex flex-col items-center text-center gap-2.5 group {isBaoForbidden
						? 'bg-surface-container-low/65 border-outline-variant/45 hover:border-outline-variant hover:bg-surface-container-low'
						: 'bg-surface-container-low/85 border-outline-variant/60 hover:border-primary/55 hover:bg-surface-container'}"
				>
					<AppIcon kind={app.icon} size="lg" forbidden={isBaoForbidden} />
					<div class="space-y-0.5">
						<div class="text-xs font-semibold {isBaoForbidden ? 'text-on-surface-variant' : 'text-on-surface group-hover:text-primary'}">
							{app.label}
						</div>
						<div class="text-[10px] font-mono {isBaoForbidden ? 'text-outline' : 'text-on-surface-variant'}">
							{isBaoForbidden ? `⊘ ${baoReasonShort}` : app.desc}
						</div>
					</div>
				</a>
			{/each}

			<button
				type="button"
				onclick={() => desktopStore.openGuide()}
				class="p-4 sm:p-5 rounded-2xl border bg-surface-container-low/85 border-outline-variant/60 hover:border-primary/55 hover:bg-surface-container transition-all flex flex-col items-center text-center gap-2.5 group cursor-pointer"
			>
				<AppIcon kind="guide" size="lg" active={desktopStore.guideOpen} />
				<div class="space-y-0.5">
					<div class="text-xs font-semibold text-on-surface group-hover:text-primary">
						1P* Guide
					</div>
					<div class="text-[10px] font-mono text-on-surface-variant">
						Protocol Quick-Look
					</div>
				</div>
			</button>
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
