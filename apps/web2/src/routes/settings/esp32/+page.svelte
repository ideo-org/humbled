<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '#lib/components/Icon.svelte';
	import SettingsFrame from '#lib/components/SettingsFrame.svelte';
	import {
		fetchSignerInfo,
		fetchTransportConfig,
		updateTransportMode
	} from '#lib/stores/api.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import { relayStore } from '#lib/stores/relay.svelte.js';
	import type { SignerInfo, TransportConfigInfo } from '#lib/types/protocol.js';

	let transport = $state<TransportConfigInfo | null>(null);
	let signerInfo = $state<SignerInfo | null>(null);
	let esp32Url = $state(relayStore.apiBase || 'http://127.0.0.1:8080');
	let statusNote = $state<string | null>(null);
	let isTesting = $state(false);
	let isEsp32Reachable = $state<boolean | null>(null);

	const esp32Disabled = $derived(
		transport ? !transport.esp32_enabled : !relayStore.esp32Enabled
	);

	async function refreshState() {
		const [tRes, infoRes] = await Promise.all([
			fetchTransportConfig(relayStore.apiBase),
			fetchSignerInfo(relayStore.apiBase)
		]);
		if (tRes.ok && tRes.data) {
			transport = tRes.data;
			relayStore.setTransportMode(tRes.data.mode);
		}
		if (infoRes.ok && infoRes.data) {
			signerInfo = infoRes.data;
		}
	}

	async function enableHybridMode() {
		relayStore.setTransportMode('both');
		const res = await updateTransportMode('both', relayStore.apiBase);
		if (res.ok && res.data) {
			transport = res.data;
		}
		statusNote = 'Enabled Hybrid mode (ESP32 and USB-C both active).';
	}

	async function connectEsp32Endpoint(e: SubmitEvent) {
		e.preventDefault();
		isTesting = true;
		statusNote = null;
		relayStore.setRelayUrl(esp32Url);
		const res = await fetchSignerInfo(relayStore.apiBase);
		isTesting = false;
		if (res.ok && res.data) {
			signerInfo = res.data;
			isEsp32Reachable = true;
			statusNote = `Connected to ESP32 relay at ${relayStore.displayEndpoint}.`;
		} else {
			isEsp32Reachable = false;
			statusNote = res.error || 'Could not reach ESP32 bridge at the specified address.';
		}
	}

	onMount(async () => {
		await deviceStore.whenReady();
		if (deviceStore.mode === 'disconnected' && !relayStore.apiBase) {
			return;
		}
		void refreshState();
	});
</script>

<svelte:head>
	<title>Humbled — ESP32 SPIFFS Bridge (/settings/esp32)</title>
</svelte:head>

<SettingsFrame subtitle="ESP32 Bridge">
<div class="space-y-6">
	<!-- Header -->
	<div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 border-b border-outline-variant/40 pb-5">
		<div class="space-y-1.5">
			<div class="inline-flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
				<Icon name="developer_board" class="w-3.5 h-3.5" />
				<span>Embedded ESP32 SPIFFS Bridge (/settings/esp32)</span>
			</div>
			<h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-on-surface">
				ESP32 Wireless &amp; Display Bridge
			</h2>
			<p class="text-xs sm:text-sm text-on-surface-variant max-w-2xl">
				Connect to an ESP32-WROOM-32 SPIFFS bridge or desktop simulator (<code class="font-mono text-on-surface">sim/esp32/runner.py</code>). Prefer an ESP32-free setup? Switch to direct laptop USB-C in <a href="/settings/usb" class="text-primary underline font-mono">/settings/usb</a>.
			</p>
		</div>

		<a
			href="/settings/usb"
			class="px-4 py-2 rounded-lg border border-primary/40 bg-primary-container/10 hover:bg-primary-container/20 text-primary font-mono text-xs font-semibold flex items-center gap-2 transition-colors self-start sm:self-auto whitespace-nowrap"
		>
			<Icon name="usb" class="w-4 h-4" />
			<span>Use Direct USB Instead</span>
		</a>
	</div>

	{#if esp32Disabled}
		<!-- Policy Locked Notice -->
		<section class="rounded-2xl border border-[var(--color-wasm-border)] bg-surface-container-low p-6 shadow-xl space-y-4">
			<div class="flex items-start gap-3">
				<div class="p-2.5 rounded-xl bg-[var(--color-wasm-bg)] text-[var(--color-wasm)] border border-[var(--color-wasm-border)] shrink-0">
					<Icon name="lock" class="w-5 h-5" />
				</div>
				<div class="space-y-1.5">
					<h3 class="text-base font-bold text-on-surface">
						ESP32 Bridge Disabled Under USB-Only Security Policy
					</h3>
					<p class="text-xs text-on-surface-variant leading-relaxed">
						Your active communication policy is set to <code class="font-mono text-primary">usb</code> (Direct USB Serial Only), so ESP32 network bridge endpoints are blocked by policy.
					</p>
				</div>
			</div>

			<div class="flex flex-wrap items-center gap-3 pt-1">
				<a
					href="/settings/usb"
					class="px-4 py-2 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold transition-colors"
				>
					Open USB Direct Hub →
				</a>
				{#if !transport?.locked}
					<button
						type="button"
						onclick={enableHybridMode}
						class="px-4 py-2 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-on-surface font-mono text-xs cursor-pointer transition-colors"
					>
						Re-enable Hybrid (ESP32 + USB)
					</button>
				{/if}
			</div>
		</section>
	{:else}
		<div class="grid grid-cols-1 lg:grid-cols-12 gap-6">
			<section class="lg:col-span-7 rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl space-y-5">
				<div class="flex items-center justify-between border-b border-outline-variant/40 pb-3">
					<div class="space-y-0.5">
						<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
							ESP32 Bridge Endpoint
						</span>
						<h3 class="text-base font-bold text-on-surface">
							Connect to ESP32 Bridge or Simulator
						</h3>
					</div>
					<span class="text-xs font-mono px-2.5 py-0.5 rounded-full border {isEsp32Reachable ? 'bg-primary-container/15 text-primary border-primary/40' : 'bg-surface-container text-on-surface-variant border-outline-variant/60'}">
						{isEsp32Reachable === true ? 'Connected' : isEsp32Reachable === false ? 'Unreachable' : 'Standby'}
					</span>
				</div>

				<form onsubmit={connectEsp32Endpoint} class="space-y-3">
					<label for="esp32-url-input" class="block text-[11px] font-mono uppercase text-on-surface-variant">
						ESP32 Bridge / Simulator Base URL
					</label>
					<div class="flex flex-col sm:flex-row gap-2">
						<input
							id="esp32-url-input"
							type="text"
							bind:value={esp32Url}
							placeholder="http://192.168.1.50:8080"
							class="min-w-0 flex-1 px-3.5 py-2.5 bg-surface-container-lowest border border-outline-variant/60 rounded-lg text-xs font-mono text-on-surface focus:outline-none focus:border-primary"
						/>
						<button
							type="submit"
							disabled={isTesting}
							class="px-4 py-2.5 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold cursor-pointer whitespace-nowrap"
						>
							{isTesting ? 'Connecting...' : 'Connect & Test'}
						</button>
					</div>
				</form>

				{#if statusNote}
					<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/60 text-xs font-mono text-primary">
						{statusNote}
					</div>
				{/if}

				{#if signerInfo?.public_key?.fingerprint}
					<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 text-xs font-mono space-y-1">
						<span class="text-[10px] uppercase text-on-surface-variant">Relayed Enclave Key</span>
						<p class="text-primary truncate">{signerInfo.public_key.fingerprint}</p>
					</div>
				{/if}
			</section>

			<section class="lg:col-span-5 rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl space-y-4">
				<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
					Hardware Complexity Note
				</span>
				<h3 class="text-base font-bold text-on-surface">
					Skipping the ESP32 LCD?
				</h3>
				<p class="text-xs text-on-surface-variant leading-relaxed">
					Wiring an external ESP32 + SPI LCD display is optional. You can validate the complete end-to-end hardware SSH flow immediately using direct USB-C between your MacBook/Linux host and Baochip Dabao, with visual challenges rendered cleanly here on <code class="font-mono text-on-surface">/oauth/device</code>.
				</p>
				<div class="pt-2 space-y-2 font-mono text-xs">
					<a
						href="/settings/usb"
						class="block w-full text-center py-2.5 px-4 rounded-lg bg-surface-container border border-outline-variant/60 hover:border-primary/40 text-on-surface transition-colors whitespace-nowrap"
					>
						Direct USB Guide →
					</a>
					<a
						href="/settings"
						class="block w-full text-center py-2 px-4 rounded-lg border border-outline-variant/50 text-on-surface-variant hover:text-on-surface transition-colors"
					>
						Enforce USB-Only in Settings
					</a>
				</div>
			</section>
		</div>
	{/if}
</div>
</SettingsFrame>
