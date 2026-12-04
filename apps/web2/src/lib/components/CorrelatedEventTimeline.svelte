<script lang="ts">
	import { onMount } from 'svelte';
	import type { EventRecord, GetEventLogResponse } from '../types/protocol.js';
	import { fetchEventLog } from '../stores/api.js';
	import { relayStore } from '../stores/relay.svelte.js';
	import { WASM_OP, wasmEnclave } from '../stores/wasm.svelte.js';
	import Icon from './Icon.svelte';

	interface Props {
		source?: 'auto' | 'wasm' | 'relay';
	}

	let { source = 'auto' }: Props = $props();

	let events = $state<EventRecord[]>([]);
	let isLoading = $state(false);
	let error = $state<string | null>(null);
	let correlationFilter = $state('');
	let categoryFilter = $state('ALL');
	let expandedEventId = $state<number | null>(null);

	const categories = ['ALL', 'SIGNING', 'HARDWARE', 'TAMPER', 'ROLLBACK', 'ADMIN'];

	async function loadEvents() {
		isLoading = true;
		error = null;
		const res =
			source === 'wasm'
				? await wasmEnclave.callOpcode<GetEventLogResponse>(WASM_OP.GET_EVENT_LOG, {
						correlation_id: correlationFilter.trim() || undefined,
						limit: 100
					})
				: await fetchEventLog(
						correlationFilter.trim(),
						100,
						relayStore.apiBase || undefined,
						source === 'auto'
					);
		isLoading = false;
		if (res.ok && res.data) {
			events = res.data.events || [];
		} else {
			error = res.error || 'Failed to fetch event log from microkernel';
		}
	}

	function toggleExpand(id: number) {
		expandedEventId = expandedEventId === id ? null : id;
	}

	function setCorrelationFilter(cid: string) {
		correlationFilter = cid;
		loadEvents();
	}

	function formatTimestamp(ts: number): string {
		if (!ts) return '00:00:00';
		const date = new Date(ts * 1000);
		return date.toTimeString().split(' ')[0];
	}

	function getProvenanceBadgeClass(provenance: string): string {
		if (provenance.includes('APPLICATION')) {
			return 'bg-primary-container/15 text-primary border-primary/40';
		}
		if (provenance.includes('HARDWARE')) {
			return 'bg-[var(--color-wasm-bg)] text-[var(--color-wasm)] border-[var(--color-wasm-border)]';
		}
		return 'bg-surface-container-high text-secondary border-outline-variant/60';
	}

	const filteredEvents = $derived(
		events.filter((e) => {
			if (categoryFilter === 'ALL') return true;
			if (categoryFilter === 'SIGNING') return e.category.includes('SIGN');
			if (categoryFilter === 'HARDWARE')
				return e.category.includes('TRNG') || e.category.includes('DPA') || e.category.includes('OWC');
			if (categoryFilter === 'TAMPER') return e.category.includes('TAMPER');
			if (categoryFilter === 'ROLLBACK') return e.category.includes('ROLLBACK');
			if (categoryFilter === 'ADMIN') return e.category.includes('ADMIN');
			return true;
		})
	);

	onMount(() => {
		loadEvents();
		const interval = setInterval(loadEvents, 3000);
		return () => clearInterval(interval);
	});

	$effect(() => {
		const _endpoint = relayStore.apiBase;
		void _endpoint;
		loadEvents();
	});
</script>

<div class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-xl space-y-4">
	<!-- Header -->
	<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-outline-variant/40 pb-4">
		<div class="space-y-1">
			<div class="flex items-center gap-2">
				<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
					Correlated Event Log
				</span>
				<span class="text-outline">•</span>
				<span class="text-[11px] font-mono text-on-surface-variant">
					Strict Provenance Attribution
				</span>
			</div>
			<h3 class="text-base font-bold text-on-surface tracking-tight flex items-center gap-2">
				<Icon name="query_stats" class="w-4 h-4 text-primary" />
				<span>Hardware & Microkernel Event Timeline</span>
			</h3>
		</div>

		<div class="flex items-center gap-2">
			<button
				type="button"
				onclick={loadEvents}
				disabled={isLoading}
				class="px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-on-surface text-xs font-mono transition-colors cursor-pointer flex items-center gap-1.5"
			>
				<Icon name="refresh" class="w-3.5 h-3.5 {isLoading ? 'animate-spin text-primary' : 'text-on-surface-variant'}" />
				<span>{isLoading ? 'Polling...' : 'Refresh'}</span>
			</button>
		</div>
	</div>

	<!-- Controls & Filters -->
	<div class="flex flex-col sm:flex-row items-stretch sm:items-center justify-between gap-3 pt-1">
		<!-- Category Pills -->
		<div class="flex flex-wrap items-center gap-1.5">
			{#each categories as cat}
				<button
					type="button"
					onclick={() => {
						categoryFilter = cat;
					}}
					class="px-2.5 py-1 rounded-lg text-xs font-mono transition-colors cursor-pointer {categoryFilter === cat ? 'bg-primary-container/20 text-primary border border-primary/40' : 'bg-surface-container text-on-surface-variant hover:text-on-surface border border-outline-variant/40'}"
				>
					{cat}
				</button>
			{/each}
		</div>

		<!-- Correlation ID Filter -->
		<div class="flex items-center gap-2">
			<input
				type="text"
				bind:value={correlationFilter}
				placeholder="Filter by req-..."
				onchange={loadEvents}
				class="px-3 py-1.5 bg-surface-container-lowest border border-outline-variant/60 rounded-lg text-xs font-mono text-on-surface placeholder:text-outline focus:outline-none focus:border-primary w-44"
			/>
			{#if correlationFilter}
				<button
					type="button"
					onclick={() => setCorrelationFilter('')}
					class="text-xs font-mono text-on-surface-variant hover:text-on-surface cursor-pointer"
					aria-label="Clear filter"
				>
					<Icon name="close" class="w-3.5 h-3.5" />
				</button>
			{/if}
		</div>
	</div>

	{#if error}
		<div class="p-3 rounded-xl bg-error-container/30 border border-error/40 text-error text-xs font-mono">
			{error}
		</div>
	{/if}

	<!-- Event Timeline List -->
	<div class="space-y-2 max-h-96 overflow-y-auto pr-1">
		{#if filteredEvents.length === 0}
			<div class="py-10 text-center font-mono text-xs text-on-surface-variant rounded-xl border border-dashed border-outline-variant/50 bg-surface-container-lowest">
				No events found matching current criteria. Initiate an SSH signing, device claim, or sandbox test to populate.
			</div>
		{:else}
			{#each filteredEvents as ev (ev.id)}
				<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 hover:border-outline-variant transition-colors space-y-1.5">
					<div class="flex flex-wrap items-center justify-between gap-2 text-xs font-mono">
						<div class="flex items-center gap-2 flex-wrap">
							<span class="text-on-surface-variant text-[11px] tabular-nums">{formatTimestamp(ev.timestamp)}</span>
							<span class="px-2 py-0.5 rounded text-[10px] font-semibold border {getProvenanceBadgeClass(ev.provenance)}">
								{ev.provenance}
							</span>
							<span class="px-1.5 py-0.5 rounded bg-surface-container text-on-surface text-[10px]">
								{ev.category}
							</span>
							{#if ev.correlation_id}
								<button
									type="button"
									onclick={() => setCorrelationFilter(ev.correlation_id)}
									class="px-1.5 py-0.5 rounded bg-surface-container-high text-primary text-[10px] border border-outline-variant/60 hover:border-primary/40 transition-colors cursor-pointer"
									title="Filter by this correlation ID"
								>
									#{ev.correlation_id}
								</button>
							{/if}
						</div>

						{#if ev.details}
							<button
								type="button"
								onclick={() => toggleExpand(ev.id)}
								class="text-[11px] text-on-surface-variant hover:text-on-surface transition-colors cursor-pointer"
							>
								{expandedEventId === ev.id ? 'Hide Details' : 'Details'}
							</button>
						{/if}
					</div>

					<div class="text-xs text-on-surface leading-relaxed">
						{ev.summary}
					</div>

					{#if expandedEventId === ev.id && ev.details}
						<div class="mt-2 p-2.5 rounded-lg bg-background border border-outline-variant/40 font-mono text-[11px] text-on-surface-variant break-all">
							{ev.details}
						</div>
					{/if}
				</div>
			{/each}
		{/if}
	</div>
</div>
