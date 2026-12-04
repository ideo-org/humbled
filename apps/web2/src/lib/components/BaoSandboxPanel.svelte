<script lang="ts">
	import { onMount } from 'svelte';
	import { fade, fly } from 'svelte/transition';
	import type { BleTelemetryInfo } from '../ble/transport.js';
	import { deviceStore } from '../stores/device.svelte.js';
	import AttackConsole from './AttackConsole.svelte';
	import CorrelatedEventTimeline from './CorrelatedEventTimeline.svelte';
	import DabaoTelemetryCard from './DabaoTelemetryCard.svelte';
	import Icon from './Icon.svelte';

	let localTab = $state<'telemetry' | 'attacks' | 'events'>('telemetry');
	let bleTelemetry = $state<BleTelemetryInfo | null>(null);
	let blePingOk = $state<boolean | null>(null);
	let bleProbing = $state(false);
	let bleError = $state<string | null>(null);
	let lastProbeAt = $state<string | null>(null);

	async function runBleProbe() {
		if (deviceStore.mode !== 'ble' || !deviceStore.bleSession) return;
		bleProbing = true;
		bleError = null;
		try {
			const pingRes = await deviceStore.bleSession.ping?.();
			blePingOk = Boolean(pingRes?.ok && pingRes?.dabao_online);
			const tel = await deviceStore.probeBleTelemetry();
			if (tel) {
				bleTelemetry = tel;
				lastProbeAt = new Date().toLocaleTimeString();
			} else if (deviceStore.error) {
				bleError = deviceStore.error;
			}
		} catch (err) {
			bleError = err instanceof Error ? err.message : 'BLE telemetry probe failed';
		} finally {
			bleProbing = false;
		}
	}

	onMount(() => {
		if (deviceStore.mode === 'ble') {
			void runBleProbe();
		}
	});
</script>

{#if deviceStore.mode === 'ble' || (deviceStore.mode === 'local' && deviceStore.hardwareAttached)}
	<section
		data-testid="bao-sandbox-section"
		in:fly={{ y: 10, duration: 220 }}
		class="rounded-2xl border border-primary/45 bg-surface-container-low p-5 sm:p-6 shadow-2xl space-y-5"
	>
		<!-- Hardware Lab Header -->
		<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-outline-variant/40 pb-4">
			<div class="space-y-1">
				<div class="inline-flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
					<span class="h-2 w-2 rounded-full bg-primary animate-pulse"></span>
					<span>BaoSandbox · Connected Hardware Lab</span>
				</div>
				<h3 class="text-xl font-bold tracking-tight text-on-surface">
					{deviceStore.mode === 'ble'
						? 'Wireless BLE GATT -> Baochip Dabao Probe'
						: 'Physical USB-C / Local Agent Enclave Lab'}
				</h3>
				<p class="text-xs text-on-surface-variant">
					{deviceStore.mode === 'ble'
						? 'Direct Web Bluetooth GATT link to ESP32 -> Baochip Dabao UART2 (read-only telemetry & OWC status).'
						: 'Connected directly to your attached local enclave / USB-C bridge with full hardware fault & sensor controls.'}
				</p>
			</div>

			<div class="flex flex-wrap items-center gap-2 self-start sm:self-auto font-mono text-[11px]">
				<span class="px-2.5 py-1 rounded-full border border-primary/40 bg-primary/10 text-primary font-semibold">
					{deviceStore.transportBadge}
				</span>
				{#if deviceStore.shortFingerprint}
					<span class="px-2.5 py-1 rounded-full border border-outline-variant/60 bg-surface-container text-on-surface">
						{deviceStore.shortFingerprint}
					</span>
				{/if}
				{#if deviceStore.owcCounter !== null}
					<span class="px-2.5 py-1 rounded-full border border-outline-variant/60 bg-surface-container text-on-surface-variant">
						OWC #{deviceStore.owcCounter}
					</span>
				{/if}
			</div>
		</div>

		{#if deviceStore.mode === 'ble'}
			<!-- Wireless BLE Real Hardware Telemetry -->
			<div class="space-y-4">
				<div class="flex flex-wrap items-center justify-between gap-3">
					<div class="text-xs font-mono text-on-surface-variant">
						Device: <strong class="text-on-surface">{deviceStore.deviceName}</strong>
						{#if lastProbeAt}
							<span class="ml-2 text-outline">Last probe {lastProbeAt}</span>
						{/if}
					</div>
					<button
						type="button"
						onclick={runBleProbe}
						disabled={bleProbing}
						data-testid="bao-ble-probe-btn"
						class="px-3.5 py-2 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold inline-flex items-center gap-2 cursor-pointer transition-colors disabled:opacity-50"
					>
						<Icon name="refresh" class="w-3.5 h-3.5 {bleProbing ? 'animate-spin' : ''}" />
						<span>{bleProbing ? 'Probing GATT...' : 'Probe Baochip (OP_PING / OP_18)'}</span>
					</button>
				</div>

				{#if bleError}
					<div
						transition:fade={{ duration: 150 }}
						class="rounded-xl border border-error/40 bg-error-container/20 px-4 py-3 text-xs font-mono text-error"
					>
						{bleError}
					</div>
				{/if}

				<div class="grid grid-cols-1 sm:grid-cols-3 gap-3 font-mono text-xs">
					<div class="rounded-xl border border-outline-variant/50 bg-surface-container-lowest p-4 space-y-1">
						<span class="text-[10px] uppercase tracking-wider text-on-surface-variant">Dabao UART2 Link</span>
						<div class="font-bold {deviceStore.dabaoOnline ? 'text-primary' : 'text-error'}">
							{bleTelemetry?.status || deviceStore.statusText}
							{#if blePingOk !== null}
								<span class="ml-1 text-[10px] text-on-surface-variant">
									({blePingOk ? 'PING OK' : 'NO REPLY'})
								</span>
							{/if}
						</div>
					</div>
					<div class="rounded-xl border border-outline-variant/50 bg-surface-container-lowest p-4 space-y-1">
						<span class="text-[10px] uppercase tracking-wider text-on-surface-variant">Hardware OWC Counter</span>
						<div class="font-bold text-on-surface tabular-nums">
							#{bleTelemetry?.owc ?? deviceStore.owcCounter ?? 0}
						</div>
					</div>
					<div class="rounded-xl border border-outline-variant/50 bg-surface-container-lowest p-4 space-y-1">
						<span class="text-[10px] uppercase tracking-wider text-on-surface-variant">Raw Ed25519 PubHex</span>
						<div class="text-[11px] text-primary break-all">
							{bleTelemetry?.pubHex || deviceStore.bleSession?.publicKeyInfo?.pubHex || 'Pending probe'}
						</div>
					</div>
				</div>

				{#if bleTelemetry?.raw}
					<div class="rounded-xl border border-outline-variant/40 bg-surface-container-lowest p-3.5 text-[11px] font-mono space-y-1">
						<span class="text-[10px] uppercase tracking-wider text-on-surface-variant">Raw Dabao Response Frame</span>
						<div class="text-on-surface break-all">{bleTelemetry.raw}</div>
					</div>
				{/if}

				<div class="rounded-xl border border-outline-variant/40 bg-surface-container-lowest px-4 py-3 text-[11px] font-mono text-on-surface-variant">
					<strong class="text-on-surface">Security Boundary:</strong> Over ESP32 BLE (<code class="text-on-surface">firmware/esp32-ble-bridge</code>), only read-only hardware diagnostics (<code class="text-on-surface">OP_PING</code>, <code class="text-on-surface">OP_GET_PUBLIC_KEY</code>, <code class="text-on-surface">OP_GET_DABAO_TELEMETRY</code>) and <code class="text-on-surface">OP_SIGN</code> are exposed — destructive tamper/zeroization faults remain disabled over BLE radio.
				</div>
			</div>
		{:else}
			<!-- USB-C / Local Agent Hardware Controls (Strict relay source, never WASM) -->
			<div class="space-y-4">
				<div class="flex flex-wrap items-center gap-1.5 font-mono text-xs" role="tablist" aria-label="BaoSandbox hardware panels">
					<button
						type="button"
						role="tab"
						aria-selected={localTab === 'telemetry'}
						onclick={() => (localTab = 'telemetry')}
						class="px-3 py-1.5 rounded-lg border transition-colors cursor-pointer {localTab === 'telemetry'
							? 'bg-primary-container/20 text-primary border-primary/50 font-semibold'
							: 'bg-surface-container-lowest text-on-surface-variant border-outline-variant/60 hover:text-on-surface'}"
					>
						Hardware Telemetry
					</button>
					<button
						type="button"
						role="tab"
						aria-selected={localTab === 'attacks'}
						onclick={() => (localTab = 'attacks')}
						class="px-3 py-1.5 rounded-lg border transition-colors cursor-pointer {localTab === 'attacks'
							? 'bg-error-container/35 text-error border-error/40 font-semibold'
							: 'bg-surface-container-lowest text-on-surface-variant border-outline-variant/60 hover:text-on-surface'}"
					>
						Baochip Attack Lab
					</button>
					<button
						type="button"
						role="tab"
						aria-selected={localTab === 'events'}
						onclick={() => (localTab = 'events')}
						class="px-3 py-1.5 rounded-lg border transition-colors cursor-pointer {localTab === 'events'
							? 'bg-primary-container/20 text-primary border-primary/50 font-semibold'
							: 'bg-surface-container-lowest text-on-surface-variant border-outline-variant/60 hover:text-on-surface'}"
					>
						Hardware Event Timeline
					</button>
				</div>

				{#if localTab === 'telemetry'}
					<DabaoTelemetryCard source="relay" onStatusChanged={() => void deviceStore.refresh()} />
				{:else if localTab === 'attacks'}
					<AttackConsole source="relay" onStatusChanged={() => void deviceStore.refresh()} />
				{:else}
					<CorrelatedEventTimeline source="relay" />
				{/if}
			</div>
		{/if}
	</section>
{/if}
