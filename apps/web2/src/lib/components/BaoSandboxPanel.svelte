<script lang="ts">
	import { fly } from 'svelte/transition';
	import { deviceStore } from '../stores/device.svelte.js';
	import AttackConsole from './AttackConsole.svelte';
	import CorrelatedEventTimeline from './CorrelatedEventTimeline.svelte';
	import DabaoTelemetryCard from './DabaoTelemetryCard.svelte';

	let localTab = $state<'telemetry' | 'attacks' | 'events'>('telemetry');
</script>

{#if deviceStore.isLocalRelay}
	<section
		data-testid="bao-sandbox-section"
		in:fly={{ y: 10, duration: 220 }}
		class="rounded-2xl border border-primary/45 bg-surface-container-low p-5 sm:p-6 shadow-2xl space-y-5"
	>
		<!-- Hardware Lab Header (Direct USB-C Only) -->
		<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-outline-variant/40 pb-4">
			<div class="space-y-1">
				<div class="inline-flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
					<span class="h-2 w-2 rounded-full bg-primary animate-pulse"></span>
					<span>
						{deviceStore.hardwareAttached
							? 'BaoSandbox · USB-C Silicon Hardware Lab'
							: 'BaoSandbox · Dev Baochip Simulator (DabaoEnclave)'}
					</span>
				</div>
				<h3 class="text-xl font-bold tracking-tight text-on-surface">
					{deviceStore.hardwareAttached
						? 'Physical USB-C / Local Agent Enclave Lab'
						: 'Dev Baochip Simulator Enclave Lab'}
				</h3>
				<p class="text-xs text-on-surface-variant">
					{#if deviceStore.hardwareAttached}
						Connected directly over USB-C serial (<code class="font-mono text-on-surface">humbled-signer --hardware</code>) with hardware fault &amp; sensor controls.
					{:else}
						Connected to local <code class="font-mono text-on-surface">humbled simulator</code> (<code class="font-mono text-on-surface">DabaoEnclave</code>): OWC anti-rollback, tamper mesh, TRNG telemetry, and event logs active for rapid prototyping.
					{/if}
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

		<!-- USB-C Hardware Controls (Strict relay source, never WASM/BLE) -->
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
	</section>
{/if}
