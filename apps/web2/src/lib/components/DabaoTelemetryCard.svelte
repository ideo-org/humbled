<script lang="ts">
	import { onMount } from 'svelte';
	import type { DabaoSiliconTelemetry } from '../types/protocol.js';
	import { fetchDabaoTelemetry, triggerTamperSimulation } from '../stores/api.js';

	interface Props {
		adminToken?: string;
		onStatusChanged?: () => void;
	}

	let { adminToken = '', onStatusChanged }: Props = $props();

	let telemetry = $state<DabaoSiliconTelemetry | null>(null);
	let isLoading = $state(false);
	let error = $state<string | null>(null);
	let isSimulatingTamper = $state(false);
	let tamperSuccessMessage = $state<string | null>(null);

	async function loadTelemetry() {
		isLoading = true;
		error = null;
		const res = await fetchDabaoTelemetry();
		isLoading = false;
		if (res.ok && res.data) {
			telemetry = res.data;
		} else {
			error = res.error || 'Failed to read Dabao silicon telemetry';
		}
	}

	async function handleSimulateTamper() {
		if (!confirm('Simulate hardware fault-injection? This will trigger Dabao silicon active mesh zeroization and wipe in-memory private key material.')) {
			return;
		}
		isSimulatingTamper = true;
		tamperSuccessMessage = null;
		error = null;
		const res = await triggerTamperSimulation('Voltage glitch and top-layer active mesh breach simulation', adminToken);
		isSimulatingTamper = false;
		if (res.ok) {
			tamperSuccessMessage = res.data?.message || 'Silicon zeroization completed. Enclave locked down.';
			await loadTelemetry();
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
</script>

<div class="rounded-3xl border border-white/[0.08] bg-[#0c0e15]/90 p-5 sm:p-6 backdrop-blur-xl shadow-2xl space-y-4">
	<!-- Header -->
	<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2 border-b border-white/[0.06] pb-4">
		<div class="space-y-1">
			<div class="flex items-center gap-2">
				<span class="text-[10px] font-mono uppercase tracking-[0.2em] text-cyan-400">
					Silicon Security Telemetry
				</span>
				<span class="text-zinc-700">•</span>
				<span class="text-[10px] font-mono px-2 py-0.5 rounded bg-cyan-500/10 text-cyan-300 border border-cyan-500/20">
					Baochip-1x Evaluation Target
				</span>
			</div>
			<h3 class="text-base font-bold text-white tracking-tight flex items-center gap-2">
				Dabao On-Chip Hardware Security Features
			</h3>
		</div>

		<div class="flex items-center gap-2">
			<button
				type="button"
				onclick={loadTelemetry}
				disabled={isLoading}
				class="px-2.5 py-1 rounded-xl border border-white/[0.08] bg-white/[0.02] hover:bg-white/[0.08] text-zinc-300 text-xs font-mono transition-colors cursor-pointer"
			>
				{isLoading ? 'Reading...' : 'Refresh ⟳'}
			</button>
		</div>
	</div>

	{#if error}
		<div class="p-3 rounded-xl bg-red-500/10 border border-red-500/20 text-red-300 text-xs font-mono">
			{error}
		</div>
	{/if}

	{#if tamperSuccessMessage}
		<div class="p-3 rounded-xl bg-amber-500/10 border border-amber-500/20 text-amber-300 text-xs font-mono">
			⚠️ {tamperSuccessMessage}
		</div>
	{/if}

	<!-- Telemetry Grid -->
	<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
		<!-- TRNG Block -->
		<div class="p-3.5 rounded-2xl bg-black/40 border border-white/[0.06] space-y-1">
			<div class="text-[10px] font-mono uppercase tracking-wider text-zinc-400">
				Ring-Oscillator TRNG
			</div>
			<div class="font-mono text-xs font-bold {telemetry?.trng_health_status.includes('HEALTHY') ? 'text-emerald-400' : 'text-amber-400'}">
				{telemetry?.trng_health_status ?? 'Initializing...'}
			</div>
			<div class="text-[10px] font-mono text-zinc-500">
				Reseeds: {telemetry?.trng_reseed_count ?? 0} ({telemetry?.trng_bytes_drawn ?? 0} B drawn)
			</div>
		</div>

		<!-- DPA Chaff Keys Block -->
		<div class="p-3.5 rounded-2xl bg-black/40 border border-white/[0.06] space-y-1">
			<div class="text-[10px] font-mono uppercase tracking-wider text-zinc-400">
				DPA Side-Channel Masking
			</div>
			<div class="font-mono text-xs font-bold text-cyan-400">
				Chaff Keys Shuffled
			</div>
			<div class="text-[10px] font-mono text-zinc-500">
				{telemetry?.dpa_chaff_passes ?? 0} DPA mitigation passes executed
			</div>
		</div>

		<!-- Monotonic OWC Block -->
		<div class="p-3.5 rounded-2xl bg-black/40 border border-white/[0.06] space-y-1">
			<div class="text-[10px] font-mono uppercase tracking-wider text-zinc-400">
				Monotonic One-Way Counter
			</div>
			<div class="font-mono text-xs font-bold text-purple-400">
				Step #{telemetry?.owc_monotonic_counter ?? 0}
			</div>
			<div class="text-[10px] font-mono text-zinc-500">
				Hardware anti-rollback fuse active
			</div>
		</div>

		<!-- Tamper Mesh Block -->
		<div class="p-3.5 rounded-2xl bg-black/40 border border-white/[0.06] space-y-1">
			<div class="text-[10px] font-mono uppercase tracking-wider text-zinc-400">
				Active Mesh & Glitch Sensor
			</div>
			<div class="font-mono text-xs font-bold {telemetry?.tamper_mesh_status.includes('SECURE') ? 'text-emerald-400' : 'text-red-400'}">
				{telemetry?.tamper_mesh_status ?? 'Nominal'}
			</div>
			<div class="text-[10px] font-mono text-zinc-500">
				Tamper events: {telemetry?.tamper_event_count ?? 0}
			</div>
		</div>
	</div>

	<!-- Bottom Action Bar / Tamper Fault-Injection Demo -->
	<div class="pt-2 flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-t border-white/[0.06]">
		<div class="text-xs text-zinc-400 leading-relaxed">
			<span class="text-white font-medium">Silicon Zeroization Invariant:</span> Private keys never leave on-chip RRAM slots. Any physical breach, clock glitch, or tamper zeroizes secrets instantly.
		</div>

		<div class="flex items-center gap-2 self-end sm:self-auto shrink-0">
			<button
				type="button"
				onclick={handleSimulateTamper}
				disabled={isSimulatingTamper || (telemetry?.tamper_event_count ?? 0) > 0}
				class="px-3.5 py-1.5 rounded-xl border border-red-500/30 bg-red-500/10 hover:bg-red-500/20 text-red-300 text-xs font-mono transition-all cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed"
				title="Trigger simulated glitch/tamper attack to demonstrate silicon zeroization"
			>
				{isSimulatingTamper ? 'Simulating Fault...' : (telemetry?.tamper_event_count ?? 0) > 0 ? 'Enclave Zeroized (Locked)' : '⚡ Simulate Glitch Attack'}
			</button>
		</div>
	</div>
</div>
