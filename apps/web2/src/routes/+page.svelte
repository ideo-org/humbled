<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import Icon from '#lib/components/Icon.svelte';
	import KeyInfoModal from '#lib/components/KeyInfoModal.svelte';
	import { fetchSignerInfo } from '#lib/stores/api.js';
	import { relayStore } from '#lib/stores/relay.svelte.js';
	import type { SignerInfo } from '#lib/types/protocol.js';

	let signerInfo = $state<SignerInfo | null>(null);
	let isRelayOnline = $state<boolean | null>(null);
	let devicePinInput = $state('');
	let sessionInput = $state('');
	let pinError = $state<string | null>(null);
	let copiedFingerprint = $state(false);
	let showKeyModal = $state(false);

	// Backward compatibility & direct param entry: route ?code= or ?session= cleanly to /oauth/device
	$effect(() => {
		const code = page.url.searchParams.get('code');
		const session = page.url.searchParams.get('session');
		if (code || session) {
			goto(`/oauth/device${page.url.search}`, { replaceState: true });
		}
	});

	onMount(async () => {
		const res = await fetchSignerInfo(relayStore.apiBase);
		if (res.ok && res.data) {
			signerInfo = res.data;
			isRelayOnline = true;
		} else {
			signerInfo = null;
			isRelayOnline = false;
		}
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

	function handleOpenLegacySession(e: SubmitEvent) {
		e.preventDefault();
		const id = sessionInput.trim();
		if (!id) return;
		goto(`/oauth/device?session=${encodeURIComponent(id)}`);
	}

	function copyFingerprint() {
		const fp = signerInfo?.public_key?.fingerprint;
		if (!fp) return;
		navigator.clipboard.writeText(fp);
		copiedFingerprint = true;
		setTimeout(() => {
			copiedFingerprint = false;
		}, 1800);
	}
</script>

<svelte:head>
	<title>Humbled — Enterprise Hardware Enclave Console</title>
</svelte:head>

<div class="space-y-8">
	<!-- Enterprise Hero Header -->
	<section class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 sm:p-8 shadow-2xl die-pattern">
		<div class="flex flex-col lg:flex-row lg:items-center justify-between gap-6">
			<div class="space-y-3 max-w-2xl">
				<div class="inline-flex items-center gap-2 px-3 py-1 rounded-full border border-primary/30 bg-primary-container/10 text-primary text-[11px] font-mono uppercase tracking-[0.18em]">
					<Icon name="verified" class="w-3.5 h-3.5" />
					<span>Humbled Hardware-Enforced SSH Signer</span>
				</div>
				<h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-on-surface leading-tight">
					Zero-Knowledge SSH Authorization anchored in Dabao Silicon.
				</h2>
				<p class="text-sm text-on-surface-variant leading-relaxed">
					Private Ed25519 keys never leave on-chip RRAM storage. Every SSH login issues a single-use 6-digit authorization PIN verified atomically by the hardware enclave.
				</p>
			</div>

			<div class="flex flex-wrap items-center gap-3 shrink-0">
				<a
					href="/oauth/device"
					class="px-5 py-2.5 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold flex items-center gap-2 transition-colors shadow-lg shadow-primary/10"
				>
					<Icon name="pin" class="w-4 h-4" />
					<span>Enter Device Code</span>
					<Icon name="arrow_right" class="w-3.5 h-3.5" />
				</a>
				<a
					href="/usb"
					class="px-4 py-2.5 rounded-xl border border-outline-variant/70 bg-surface-container hover:bg-surface-container-high text-on-surface font-mono text-xs font-medium flex items-center gap-2 transition-colors"
				>
					<Icon name="usb" class="w-4 h-4 text-primary" />
					<span>Direct USB Mode</span>
				</a>
				<a
					href="/settings"
					class="px-4 py-2.5 rounded-xl border border-outline-variant/70 bg-surface-container hover:bg-surface-container-high text-on-surface font-mono text-xs font-medium flex items-center gap-2 transition-colors"
				>
					<Icon name="settings" class="w-4 h-4 text-primary" />
					<span>Relay &amp; Key Settings</span>
				</a>
			</div>
		</div>
	</section>

	<!-- Core Action Cards Grid -->
	<div class="grid grid-cols-1 lg:grid-cols-12 gap-6">
		<!-- Quick Device Code Authorization Card -->
		<section class="lg:col-span-6 rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl flex flex-col justify-between space-y-5">
			<div class="space-y-4">
				<div class="flex items-center justify-between border-b border-outline-variant/40 pb-3">
					<div class="flex items-center gap-2">
						<Icon name="pin" class="w-4 h-4 text-primary" />
						<h3 class="text-sm font-bold uppercase tracking-wider font-mono text-on-surface">
							Authorize SSH Request
						</h3>
					</div>
					<span class="text-[11px] font-mono text-primary">Single-Use 6-Digit PIN</span>
				</div>

				<p class="text-xs text-on-surface-variant leading-relaxed">
					Run <code class="text-on-surface font-mono bg-surface-container px-1.5 py-0.5 rounded">humbled ssh user@host</code> in your terminal, then enter the 6-digit PIN below to claim the signing challenge once in hardware memory.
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

			<!-- Legacy / Direct Session ID lookup -->
			<div class="pt-4 border-t border-outline-variant/40 space-y-2">
				<span class="text-[11px] font-mono uppercase tracking-wider text-on-surface-variant">
					Inspect Direct Session ID
				</span>
				<form onsubmit={handleOpenLegacySession} class="flex gap-2">
					<input
						type="text"
						bind:value={sessionInput}
						placeholder="sess_..."
						aria-label="Enter session identifier"
						class="flex-1 px-3 py-2 bg-surface-container-lowest border border-outline-variant/60 rounded-lg text-xs font-mono text-on-surface placeholder:text-outline focus:outline-none focus:border-primary"
					/>
					<button
						type="submit"
						disabled={!sessionInput.trim()}
						class="px-3.5 py-2 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high disabled:opacity-40 text-xs font-mono text-on-surface transition-colors cursor-pointer"
					>
						Open →
					</button>
				</form>
			</div>
		</section>

		<!-- Hardware Enclave Status Card (Clean Enterprise Readout) -->
		<section class="lg:col-span-6 rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl flex flex-col justify-between space-y-5">
			<div class="space-y-4">
				<div class="flex items-center justify-between border-b border-outline-variant/40 pb-3">
					<div class="flex items-center gap-2">
						<Icon name="memory" class="w-4 h-4 text-primary" />
						<h3 class="text-sm font-bold uppercase tracking-wider font-mono text-on-surface">
							Hardware Enclave Status
						</h3>
					</div>
					<span
						class="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[11px] font-mono border {isRelayOnline
							? 'bg-primary-container/15 text-primary border-primary/40'
							: 'bg-surface-container text-on-surface-variant border-outline-variant/60'}"
					>
						<span class="h-1.5 w-1.5 rounded-full {isRelayOnline ? 'bg-primary' : 'bg-outline'}"></span>
						<span>{isRelayOnline === true ? 'Connected' : isRelayOnline === false ? 'Standalone' : 'Probing...'}</span>
					</span>
				</div>

				<div class="grid grid-cols-1 sm:grid-cols-2 gap-3 font-mono text-xs">
					<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
						<span class="text-[10px] uppercase text-on-surface-variant">Coordinator Relay</span>
						<p class="text-on-surface truncate" title={relayStore.displayEndpoint}>
							{relayStore.displayEndpoint}
						</p>
					</div>
					<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
						<span class="text-[10px] uppercase text-on-surface-variant">Signer Firmware</span>
						<p class="text-primary truncate">
							{signerInfo?.version?.implementation || (isRelayOnline ? 'HMBL v1' : 'No local relay detected')}
						</p>
					</div>
				</div>

				<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1.5 font-mono text-xs">
					<div class="flex items-center justify-between text-[10px] uppercase text-on-surface-variant">
						<span>Active Ed25519 Fingerprint</span>
						{#if signerInfo?.public_key?.fingerprint}
							<button
								type="button"
								onclick={copyFingerprint}
								class="text-primary hover:underline cursor-pointer"
							>
								{copiedFingerprint ? 'Copied' : 'Copy'}
							</button>
						{/if}
					</div>
					<div class="text-primary truncate select-all">
						{signerInfo?.public_key?.fingerprint || 'Configure a local or wireless relay in Settings'}
					</div>
				</div>
			</div>

			<div class="flex flex-wrap items-center justify-between gap-3 pt-2 border-t border-outline-variant/40">
				<span class="text-[11px] font-mono text-on-surface-variant">
					{signerInfo?.auth?.totp_augmented ? 'Auth Policy: Visual + TOTP' : 'Auth Policy: Hardware Visual Matrix'}
				</span>
				<div class="flex items-center gap-2">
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
						href="/settings"
						class="px-3 py-1.5 rounded-lg border border-primary/40 bg-primary-container/10 hover:bg-primary-container/20 text-xs font-mono text-primary"
					>
						Configure Relay →
					</a>
				</div>
			</div>
		</section>
	</div>

	<!-- Enterprise Workflow Steps & Secondary Destinations -->
	<section class="grid grid-cols-1 md:grid-cols-3 gap-4">
		<div class="rounded-2xl border border-outline-variant/50 bg-surface-container-low p-5 space-y-2">
			<div class="flex items-center justify-between">
				<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Step 01</span>
				<Icon name="terminal" class="w-4 h-4 text-on-surface-variant" />
			</div>
			<h4 class="text-sm font-bold text-on-surface">Initiate via Terminal</h4>
			<p class="text-xs text-on-surface-variant leading-relaxed">
				Execute <code class="font-mono text-on-surface">humbled ssh</code> or stock OpenSSH. Your terminal prints a 6-digit PIN and a direct verification link.
			</p>
		</div>

		<div class="rounded-2xl border border-outline-variant/50 bg-surface-container-low p-5 space-y-2">
			<div class="flex items-center justify-between">
				<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Step 02</span>
				<Icon name="lock" class="w-4 h-4 text-on-surface-variant" />
			</div>
			<h4 class="text-sm font-bold text-on-surface">Explicit Click-to-Burn Claim</h4>
			<p class="text-xs text-on-surface-variant leading-relaxed">
				Pre-filled <code class="font-mono text-on-surface">/oauth/device?code=...</code> links wait until you click <strong class="text-on-surface">Connect &amp; Authorize</strong>, then burn the PIN atomically in Dabao OWC memory.
			</p>
		</div>

		<a
			href="/sandbox"
			class="rounded-2xl border border-outline-variant/50 hover:border-primary/40 bg-surface-container-low p-5 space-y-2 transition-colors group block"
		>
			<div class="flex items-center justify-between">
				<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Evaluation Lab</span>
				<Icon name="developer_board" class="w-4 h-4 text-primary" />
			</div>
			<h4 class="text-sm font-bold text-on-surface group-hover:text-primary transition-colors">
				Hardware Sandbox & Playground →
			</h4>
			<p class="text-xs text-on-surface-variant leading-relaxed">
				Test visual matrix rounds, fault-injection glitch sensors, attack resistance, and live enclave telemetry in an isolated sandbox.
			</p>
		</a>
	</section>
</div>

<KeyInfoModal
	isOpen={showKeyModal}
	info={signerInfo}
	onClose={() => {
		showKeyModal = false;
	}}
/>
