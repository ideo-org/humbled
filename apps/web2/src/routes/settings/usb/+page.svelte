<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '#lib/components/Icon.svelte';
	import SettingsFrame from '#lib/components/SettingsFrame.svelte';
	import {
		fetchDiagnostics,
		fetchSignerInfo,
		fetchTransportConfig,
		updateTransportMode
	} from '#lib/stores/api.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import { relayStore } from '#lib/stores/relay.svelte.js';
	import type { DiagnosticsResponse, SignerInfo, TransportConfigInfo, TransportMode } from '#lib/types/protocol.js';

	let signerInfo = $state<SignerInfo | null>(null);
	let transport = $state<TransportConfigInfo | null>(null);
	let diagnostics = $state<DiagnosticsResponse | null>(null);
	let isRelayOnline = $state<boolean | null>(null);
	let isUpdatingMode = $state(false);
	let modeStatusMsg = $state<string | null>(null);
	let copiedCmd = $state<string | null>(null);

	async function loadUsbStatus() {
		const [infoRes, tRes, diagRes] = await Promise.all([
			fetchSignerInfo(relayStore.apiBase),
			fetchTransportConfig(relayStore.apiBase),
			fetchDiagnostics(relayStore.apiBase)
		]);

		if (infoRes.ok && infoRes.data) {
			signerInfo = infoRes.data;
			isRelayOnline = true;
			if (infoRes.data.transport) {
				transport = infoRes.data.transport;
				relayStore.setTransportMode(infoRes.data.transport.mode);
			}
		} else {
			signerInfo = null;
			isRelayOnline = false;
		}

		if (tRes.ok && tRes.data) {
			transport = tRes.data;
			relayStore.setTransportMode(tRes.data.mode);
		}
		if (diagRes.ok && diagRes.data) {
			diagnostics = diagRes.data;
		}
	}

	async function switchMode(nextMode: TransportMode) {
		isUpdatingMode = true;
		modeStatusMsg = null;
		relayStore.setTransportMode(nextMode);
		const res = await updateTransportMode(nextMode, relayStore.apiBase);
		isUpdatingMode = false;
		if (res.ok && res.data) {
			transport = res.data;
			modeStatusMsg =
				nextMode === 'usb'
					? 'Enforced Strict USB-Only communication policy (ESP32 network relay disabled).'
					: 'Hybrid transport active (/settings/usb and /settings/esp32 both enabled).';
		} else if (!isRelayOnline) {
			modeStatusMsg = `Saved "${nextMode}" preference locally (apply --transport ${nextMode} when starting humbled-agent).`;
		} else {
			modeStatusMsg = res.error || 'Could not update daemon transport mode.';
		}
	}

	function copySnippet(text: string, id: string) {
		navigator.clipboard.writeText(text);
		copiedCmd = id;
		setTimeout(() => {
			if (copiedCmd === id) copiedCmd = null;
		}, 1800);
	}

	onMount(async () => {
		await deviceStore.whenReady();
		if (deviceStore.mode === 'disconnected' && !relayStore.apiBase) {
			isRelayOnline = false;
			return;
		}
		void loadUsbStatus();
	});

	const usbCmdSigner = 'humbled-signer --listen 127.0.0.1:44555 --hardware';
	const usbCmdAgent =
		'humbled-agent --signer 127.0.0.1:44555 --http-listen 127.0.0.1:9999 --transport usb';
	const usbCmdSsh = 'humbled ssh user@your-server';
</script>

<svelte:head>
	<title>Humbled — Direct USB Serial Enclave (/settings/usb)</title>
</svelte:head>

<SettingsFrame subtitle="USB-C Direct">
<div class="space-y-6">
	<!-- Header -->
	<div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 border-b border-outline-variant/40 pb-5">
		<div class="space-y-1.5">
			<div class="inline-flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
				<Icon name="usb" class="w-3.5 h-3.5" />
				<span>Direct USB CDC-ACM Enclave Channel (/settings/usb)</span>
			</div>
			<h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-on-surface">
				Direct USB Serial Mode
			</h2>
			<p class="text-xs sm:text-sm text-on-surface-variant max-w-2xl">
				Plug your Baochip-1x Dabao board directly into a MacBook or Linux workstation over USB-C — zero ESP32 wiring or LCD display required. Use local USB-only mode for maximum physical isolation.
			</p>
		</div>

		<div class="flex flex-wrap items-center gap-2.5">
			<a
				href="/oauth/device"
				class="px-4 py-2 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold flex items-center gap-2 transition-colors whitespace-nowrap"
			>
				<Icon name="pin" class="w-4 h-4" />
				<span>Authorize Session (/oauth/device)</span>
			</a>
			<a
				href="/settings/esp32"
				class="px-3.5 py-2 rounded-lg border border-outline-variant/60 bg-surface-container-low hover:bg-surface-container text-xs font-mono text-on-surface transition-colors whitespace-nowrap"
			>
				ESP32 Bridge
			</a>
		</div>
	</div>

	<!-- Status & Policy Grid -->
	<div class="grid grid-cols-1 lg:grid-cols-12 gap-6">
		<!-- USB Hardware Status Card -->
		<section class="lg:col-span-6 rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl space-y-5">
			<div class="flex items-center justify-between border-b border-outline-variant/40 pb-3">
				<div class="flex items-center gap-2">
					<Icon name="laptop_mac" class="w-4 h-4 text-primary" />
					<h3 class="text-sm font-bold uppercase tracking-wider font-mono text-on-surface">
						Host USB Serial Status
					</h3>
				</div>
				<span
					class="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[11px] font-mono border {isRelayOnline
						? 'bg-primary-container/15 text-primary border-primary/40'
						: 'bg-surface-container text-on-surface-variant border-outline-variant/60'}"
				>
					<span class="h-1.5 w-1.5 rounded-full {isRelayOnline ? 'bg-primary' : 'bg-outline'}"></span>
					<span>{isRelayOnline ? 'Coordinator Active' : 'Standalone / Offline'}</span>
				</span>
			</div>

			<div class="grid grid-cols-1 sm:grid-cols-2 gap-3 font-mono text-xs">
				<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
					<span class="text-[10px] uppercase text-on-surface-variant">Transport Policy</span>
					<p class="text-primary font-semibold">
						{relayStore.transportMode === 'usb'
							? 'USB Direct Only'
							: relayStore.transportMode === 'esp32'
								? 'ESP32 Only'
								: 'Hybrid (ESP32 + USB)'}
					</p>
				</div>

				<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
					<span class="text-[10px] uppercase text-on-surface-variant">USB Silicon Attachment</span>
					<p class="text-on-surface">
						{#if transport?.hardware_serial_attached}
							Physical Dabao CDC-ACM
						{:else if isRelayOnline}
							Hosted Signer Enclave
						{:else}
							Not Detected on Host
						{/if}
					</p>
				</div>

				<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
					<span class="text-[10px] uppercase text-on-surface-variant">macOS Device Port</span>
					<p class="text-on-surface flex flex-wrap items-baseline gap-x-1.5">
						<span class="whitespace-nowrap">/dev/cu.usbmodem*</span>
						<span class="text-[11px] text-on-surface-variant whitespace-nowrap">(1,000,000 baud)</span>
					</p>
				</div>

				<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
					<span class="text-[10px] uppercase text-on-surface-variant">Linux Device Port</span>
					<p class="text-on-surface flex flex-wrap items-baseline gap-x-1.5">
						<span class="whitespace-nowrap">/dev/ttyACM*</span>
						<span class="text-[11px] text-on-surface-variant whitespace-nowrap">(1,000,000 baud)</span>
					</p>
				</div>
			</div>

			{#if signerInfo?.public_key?.fingerprint}
				<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1 font-mono text-xs">
					<span class="text-[10px] uppercase text-on-surface-variant">Active Key Fingerprint</span>
					<p class="text-primary truncate select-all">{signerInfo.public_key.fingerprint}</p>
				</div>
			{/if}

			{#if diagnostics?.telemetry}
				<div class="text-xs font-mono text-on-surface-variant flex flex-wrap gap-4 pt-1">
					<span>OWC Counter: <strong class="text-on-surface">#{diagnostics.telemetry.owc_monotonic_counter}</strong></span>
					<span>Tamper Mesh: <strong class="text-primary">{diagnostics.telemetry.tamper_mesh_status}</strong></span>
				</div>
			{/if}
		</section>

		<!-- Security Policy Toggle -->
		<section class="lg:col-span-6 rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl space-y-5 flex flex-col justify-between">
			<div class="space-y-3">
				<div class="flex items-center justify-between border-b border-outline-variant/40 pb-3">
					<div class="flex items-center gap-2">
						<Icon name="lock" class="w-4 h-4 text-primary" />
						<h3 class="text-sm font-bold uppercase tracking-wider font-mono text-on-surface">
							Communication Surface Control
						</h3>
					</div>
					{#if transport?.locked}
						<span class="text-[10px] font-mono px-2 py-0.5 rounded bg-surface-container text-on-surface-variant border border-outline-variant/60">
							Locked by CLI
						</span>
					{/if}
				</div>

				<p class="text-xs text-on-surface-variant leading-relaxed">
					By default, both <code class="font-mono text-on-surface">ESP32</code> and <code class="font-mono text-on-surface">USB</code> channels are active so you can test flexibly. Switch to <strong class="text-on-surface">Strict USB-Only</strong> to close ESP32 relay routes completely and restrict all signing consent to your physically cabled USB session.
				</p>

				<div class="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1">
					<button
						type="button"
						disabled={isUpdatingMode || transport?.locked}
						onclick={() => switchMode('both')}
						class="p-3.5 rounded-xl border text-left transition-colors cursor-pointer disabled:opacity-50 {relayStore.transportMode === 'both'
							? 'border-primary bg-primary-container/15'
							: 'border-outline-variant/60 bg-surface-container-lowest hover:border-outline-variant'}"
					>
						<div class="font-mono text-xs font-bold text-on-surface">Hybrid (Default)</div>
						<div class="text-[11px] text-on-surface-variant mt-0.5">
							Both USB-C and ESP32 enabled
						</div>
					</button>

					<button
						type="button"
						disabled={isUpdatingMode || transport?.locked}
						onclick={() => switchMode('usb')}
						class="p-3.5 rounded-xl border text-left transition-colors cursor-pointer disabled:opacity-50 {relayStore.transportMode === 'usb'
							? 'border-primary bg-primary-container/15'
							: 'border-outline-variant/60 bg-surface-container-lowest hover:border-outline-variant'}"
					>
						<div class="font-mono text-xs font-bold text-primary">USB Direct Only</div>
						<div class="text-[11px] text-on-surface-variant mt-0.5">
							Max security — disables ESP32 routes
						</div>
					</button>
				</div>

				{#if modeStatusMsg}
					<div class="p-3 rounded-xl bg-primary-container/10 border border-primary/40 text-primary text-xs font-mono">
						{modeStatusMsg}
					</div>
				{/if}
			</div>

			<div class="pt-3 border-t border-outline-variant/40 flex flex-wrap items-center justify-between gap-2 text-xs font-mono">
				<span class="text-on-surface-variant">Need custom coordinator IP?</span>
				<a href="/settings" class="text-primary hover:underline whitespace-nowrap">Open Relay Settings →</a>
			</div>
		</section>
	</div>

	<!-- Beginner-Safe Direct USB Bring-up Guide -->
	<section class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl space-y-4">
		<div class="space-y-1 border-b border-outline-variant/40 pb-3">
			<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
				Hardware-Light Workflow (No ESP32 LCD Required)
			</span>
			<h3 class="text-base font-bold text-on-surface">
				MacBook / Linux Direct USB-C Connection to Baochip Dabao
			</h3>
			<p class="text-xs text-on-surface-variant">
				Run a reliable E2E hardware setup directly over USB CDC-ACM without soldering or wiring an ESP32 display:
			</p>
		</div>

		<div class="grid grid-cols-1 md:grid-cols-3 gap-4 font-mono text-xs">
			<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-2">
				<div class="flex items-center justify-between gap-2 text-[11px] text-on-surface-variant">
					<span>1. Attach Dabao USB Serial</span>
					<button
						type="button"
						onclick={() => copySnippet(usbCmdSigner, 's1')}
						class="text-primary hover:underline cursor-pointer shrink-0"
					>
						{copiedCmd === 's1' ? 'Copied' : 'Copy'}
					</button>
				</div>
				<pre class="text-on-surface overflow-x-auto pb-1 select-all">{usbCmdSigner}</pre>
			</div>

			<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-2">
				<div class="flex items-center justify-between gap-2 text-[11px] text-on-surface-variant">
					<span>2. Start USB-Only Agent</span>
					<button
						type="button"
						onclick={() => copySnippet(usbCmdAgent, 's2')}
						class="text-primary hover:underline cursor-pointer shrink-0"
					>
						{copiedCmd === 's2' ? 'Copied' : 'Copy'}
					</button>
				</div>
				<pre class="text-primary overflow-x-auto pb-1 select-all">{usbCmdAgent}</pre>
			</div>

			<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-2">
				<div class="flex items-center justify-between gap-2 text-[11px] text-on-surface-variant">
					<span>3. Authenticate via Device PIN</span>
					<button
						type="button"
						onclick={() => copySnippet(usbCmdSsh, 's3')}
						class="text-primary hover:underline cursor-pointer shrink-0"
					>
						{copiedCmd === 's3' ? 'Copied' : 'Copy'}
					</button>
				</div>
				<pre class="text-on-surface overflow-x-auto pb-1 select-all">{usbCmdSsh}</pre>
				<p class="font-sans text-[11px] text-on-surface-variant pt-1">
					Open the printed <code class="font-mono">/oauth/device?code=...</code> link and click <strong class="text-on-surface">Connect &amp; Authorize</strong> to burn the PIN once.
				</p>
			</div>
		</div>
	</section>
</div>
</SettingsFrame>
