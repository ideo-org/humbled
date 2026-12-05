<script lang="ts">
	import { onMount } from 'svelte';
	import type { DabaoSiliconTelemetry } from '../types/protocol.js';
	import { fetchDabaoTelemetry, triggerTamperSimulation } from '../stores/api.js';
	import { deviceStore } from '../stores/device.svelte.js';
	import { relayStore } from '../stores/relay.svelte.js';
	import { WASM_OP, wasmEnclave } from '../stores/wasm.svelte.js';
	import Icon from './Icon.svelte';

	interface Props {
		adminToken?: string;
		source?: 'auto' | 'wasm' | 'relay';
		onStatusChanged?: () => void;
	}

	let { adminToken = '', source = 'auto', onStatusChanged }: Props = $props();

	let telemetry = $state<DabaoSiliconTelemetry | null>(null);
	let isLoading = $state(false);
	let error = $state<string | null>(null);
	let isSimulatingTamper = $state(false);
	let tamperSuccessMessage = $state<string | null>(null);

	async function loadTelemetry() {
		isLoading = true;
		error = null;
		const res =
			source === 'wasm'
				? await wasmEnclave.callOpcode<DabaoSiliconTelemetry>(WASM_OP.GET_DABAO_TELEMETRY)
				: await fetchDabaoTelemetry(relayStore.apiBase || undefined, source === 'auto');
		isLoading = false;
		if (res.ok && res.data) {
			telemetry = res.data;
		} else {
			error = res.error || 'Failed to read Dabao silicon telemetry';
		}
	}

	async function handleSimulateTamper() {
		isSimulatingTamper = true;
		tamperSuccessMessage = null;
		error = null;
		const reason = 'Voltage glitch and top-layer active mesh breach simulation';
		const res =
			source === 'wasm'
				? await wasmEnclave.callOpcode<{ tampered: boolean; message: string }>(
						WASM_OP.TRIGGER_TAMPER,
						{ reason, token: adminToken || undefined }
					)
				: await triggerTamperSimulation(
						reason,
						adminToken,
						relayStore.apiBase || undefined,
						source === 'auto'
					);
		isSimulatingTamper = false;
		if (res.ok) {
			tamperSuccessMessage =
				res.data?.message || 'Silicon zeroization completed. Enclave locked down.';
			await loadTelemetry();
			void deviceStore.refreshWasmSnapshot();
			onStatusChanged?.();
		} else {
			error = res.error || 'Tamper simulation failed';
		}
	}

	onMount(() => {
		loadTelemetry();
		const interval = setInterval(loadTelemetry, 5000);
		return () => clearInterval(interval);
	});

	$effect(() => {
		const _endpoint = relayStore.apiBase;
		void _endpoint;
		loadTelemetry();
	});
</script>

<div class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-xl space-y-4">
	<!-- Header -->
	<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2 border-b border-outline-variant/40 pb-4">
		<div class="space-y-1">
			<div class="flex items-center gap-2">
				<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
					{source === 'relay' ? 'Physical Hardware Telemetry' : 'Silicon Security Telemetry'}
				</span>
				<span class="text-outline">•</span>
				<span class="text-[11px] font-mono px-2 py-0.5 rounded bg-surface-container text-on-surface-variant border border-outline-variant/50">
					{source === 'relay' ? 'Connected Enclave' : 'Baochip-1x Sensor Mesh'}
				</span>
			</div>
			<h3 class="text-base font-bold text-on-surface tracking-tight flex items-center gap-2">
				<Icon name="developer_board" class="w-4 h-4 text-primary" />
				<span>{source === 'relay' ? 'Baochip Live Silicon Telemetry' : 'Dabao Glitch Sensors & Hardware Telemetry'}</span>
			</h3>
		</div>

		<div class="flex items-center gap-2">
			<button
				type="button"
				onclick={loadTelemetry}
				disabled={isLoading}
				class="px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-on-surface text-xs font-mono transition-colors cursor-pointer flex items-center gap-1.5"
			>
				<Icon name="refresh" class="w-3.5 h-3.5 {isLoading ? 'animate-spin text-primary' : 'text-on-surface-variant'}" />
				<span>{isLoading ? 'Reading...' : 'Refresh'}</span>
			</button>
		</div>
	</div>

	{#if error}
		<div class="p-3 rounded-xl bg-error-container/30 border border-error/40 text-error text-xs font-mono">
			{error}
		</div>
	{/if}

	{#if tamperSuccessMessage}
		<div class="p-3 rounded-xl bg-[var(--color-wasm-bg)] border border-[var(--color-wasm-border)] text-[var(--color-wasm)] text-xs font-mono flex items-center gap-2">
			<Icon name="warning" class="w-4 h-4 shrink-0" />
			<span>{tamperSuccessMessage}</span>
		</div>
	{/if}

	<!-- Telemetry Grid -->
	<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
		<!-- TRNG Block -->
		<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
			<div class="text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
				Ring-Oscillator TRNG
			</div>
			<div class="font-mono text-xs font-bold {telemetry?.trng_health_status.includes('HEALTHY') ? 'text-primary' : 'text-[var(--color-wasm)]'}">
				{telemetry?.trng_health_status ?? 'Offline / Standby'}
			</div>
			<div class="text-[10px] font-mono text-on-surface-variant tabular-nums">
				Reseeds: {telemetry?.trng_reseed_count ?? 0} ({telemetry?.trng_bytes_drawn ?? 0} B drawn)
			</div>
		</div>

		<!-- DPA Chaff Keys Block -->
		<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
			<div class="text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
				DPA Side-Channel Masking
			</div>
			<div class="font-mono text-xs font-bold {telemetry ? 'text-primary' : 'text-on-surface-variant'}">
				{telemetry ? (telemetry.dpa_chaff_passes > 0 ? 'Chaff Keys Shuffled' : 'DPA Masking Armed') : 'Offline / Standby'}
			</div>
			<div class="text-[10px] font-mono text-on-surface-variant tabular-nums">
				{telemetry?.dpa_chaff_passes ?? 0} DPA mitigation passes
			</div>
		</div>

		<!-- Monotonic OWC Block -->
		<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
			<div class="text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
				Monotonic One-Way Counter
			</div>
			<div class="font-mono text-xs font-bold text-on-surface tabular-nums">
				Step #{telemetry?.owc_monotonic_counter ?? 0}
			</div>
			<div class="text-[10px] font-mono text-on-surface-variant">
				{telemetry?.silicon_target?.includes('Physical Silicon') ? 'Hardware anti-rollback fuse active' : 'Software OWC monotonic model'}
			</div>
		</div>

		<!-- Tamper Mesh Block -->
		<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
			<div class="text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
				Active Mesh & Glitch Sensor
			</div>
			<div class="font-mono text-xs font-bold {telemetry?.tamper_mesh_status.includes('BREACHED') ? 'text-error' : 'text-primary'}">
				{telemetry?.tamper_mesh_status ?? 'Nominal'}
			</div>
			<div class="text-[10px] font-mono text-on-surface-variant tabular-nums">
				Tamper events: {telemetry?.tamper_event_count ?? 0}
			</div>
		</div>
	</div>

	<!-- Bottom Action Bar / Tamper Fault-Injection Demo -->
	<div class="pt-3 flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-t border-outline-variant/40">
		<div class="text-xs text-on-surface-variant leading-relaxed">
			<span class="text-on-surface font-medium">Silicon Zeroization Invariant:</span> Private keys never leave on-chip RRAM slots. Voltage glitches, clock faults, or mesh breaches zeroize ephemeral secrets immediately.
		</div>

		<div class="flex items-center gap-2 self-end sm:self-auto shrink-0">
			<button
				type="button"
				onclick={handleSimulateTamper}
				disabled={isSimulatingTamper || (telemetry?.tamper_event_count ?? 0) > 0}
				class="px-3.5 py-2 rounded-lg border border-error/40 bg-error-container/30 hover:bg-error-container/50 text-error text-xs font-mono font-medium transition-colors cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed flex items-center gap-1.5"
				title={source === 'relay'
					? 'Trigger hardware tamper latch & key zeroization on attached Baochip'
					: 'Trigger tamper/glitch check'}
			>
				<Icon name="bolt" class="w-3.5 h-3.5" />
				<span>
					{isSimulatingTamper
						? 'Triggering Tamper...'
						: (telemetry?.tamper_event_count ?? 0) > 0
							? 'Enclave Zeroized (Locked)'
							: source === 'relay'
								? 'Trigger Tamper / Zeroize'
								: 'Simulate Glitch Attack'}
				</span>
			</button>
		</div>
	</div>
</div>
