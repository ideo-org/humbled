<script lang="ts">
	import { onMount } from 'svelte';
	import type { EventRecord } from '../types/protocol.js';
	import { fetchEventLog } from '../stores/api.js';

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
		const res = await fetchEventLog(correlationFilter.trim(), 100);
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
			return 'bg-cyan-500/10 text-cyan-400 border-cyan-500/20';
		}
		if (provenance.includes('HARDWARE')) {
			return 'bg-amber-500/10 text-amber-400 border-amber-500/20';
		}
		return 'bg-purple-500/10 text-purple-400 border-purple-500/20';
	}

	const filteredEvents = $derived(
		events.filter((e) => {
			if (categoryFilter === 'ALL') return true;
			if (categoryFilter === 'SIGNING') return e.category.includes('SIGN');
			if (categoryFilter === 'HARDWARE') return e.category.includes('TRNG') || e.category.includes('DPA') || e.category.includes('OWC');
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
</script>

<div class="rounded-3xl border border-white/[0.08] bg-[#0c0e15]/90 p-5 sm:p-6 backdrop-blur-xl shadow-2xl space-y-4">
	<!-- Header -->
	<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-white/[0.06] pb-4">
		<div class="space-y-1">
			<div class="flex items-center gap-2">
				<span class="text-[10px] font-mono uppercase tracking-[0.2em] text-cyan-400">
					Correlated Event Log
				</span>
				<span class="text-zinc-700">•</span>
				<span class="text-[10px] font-mono text-zinc-400">
					Strict Provenance Attribution
				</span>
			</div>
			<h3 class="text-base font-bold text-white tracking-tight flex items-center gap-2">
				Hardware & Microkernel Event Timeline
			</h3>
		</div>

		<div class="flex items-center gap-2">
			<button
				type="button"
				onclick={loadEvents}
				disabled={isLoading}
				class="px-2.5 py-1 rounded-xl border border-white/[0.08] bg-white/[0.02] hover:bg-white/[0.08] text-zinc-300 text-xs font-mono transition-colors cursor-pointer"
			>
				{isLoading ? 'Polling...' : 'Refresh ⟳'}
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
					onclick={() => { categoryFilter = cat; }}
					class="px-2.5 py-1 rounded-lg text-xs font-mono transition-colors cursor-pointer {categoryFilter === cat ? 'bg-cyan-500/20 text-cyan-300 border border-cyan-500/30' : 'bg-white/[0.03] text-zinc-400 hover:text-white border border-transparent'}"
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
				class="px-3 py-1 bg-black/50 border border-white/[0.08] rounded-xl text-xs font-mono text-zinc-200 placeholder:text-zinc-600 focus:outline-none focus:border-white/20 w-40"
			/>
			{#if correlationFilter}
				<button
					type="button"
					onclick={() => setCorrelationFilter('')}
					class="text-xs font-mono text-zinc-500 hover:text-zinc-300 cursor-pointer"
				>
					✕
				</button>
			{/if}
		</div>
	</div>

	{#if error}
		<div class="p-3 rounded-xl bg-red-500/10 border border-red-500/20 text-red-300 text-xs font-mono">
			{error}
		</div>
	{/if}

	<!-- Event Timeline List -->
	<div class="space-y-2 max-h-96 overflow-y-auto pr-1">
		{#if filteredEvents.length === 0}
			<div class="py-10 text-center font-mono text-xs text-zinc-500">
				No events found matching current criteria. Initiate an SSH signing or admin challenge to populate.
			</div>
		{:else}
			{#each filteredEvents as ev (ev.id)}
				<div class="p-3 rounded-2xl bg-black/40 border border-white/[0.06] hover:border-white/[0.12] transition-colors space-y-1.5">
					<div class="flex flex-wrap items-center justify-between gap-2 text-xs font-mono">
						<div class="flex items-center gap-2 flex-wrap">
							<span class="text-zinc-500 text-[11px]">{formatTimestamp(ev.timestamp)}</span>
							<span class="px-2 py-0.5 rounded text-[10px] font-semibold border {getProvenanceBadgeClass(ev.provenance)}">
								{ev.provenance}
							</span>
							<span class="px-1.5 py-0.5 rounded bg-zinc-800/60 text-zinc-300 text-[10px]">
								{ev.category}
							</span>
							{#if ev.correlation_id}
								<button
									type="button"
									onclick={() => setCorrelationFilter(ev.correlation_id)}
									class="px-1.5 py-0.5 rounded bg-indigo-500/10 text-indigo-300 text-[10px] border border-indigo-500/20 hover:bg-indigo-500/20 transition-colors cursor-pointer"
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
								class="text-[11px] text-zinc-400 hover:text-white transition-colors cursor-pointer"
							>
								{expandedEventId === ev.id ? 'Hide Details ▲' : 'Details ▼'}
							</button>
						{/if}
					</div>

					<div class="text-xs text-zinc-200 font-sans leading-relaxed">
						{ev.summary}
					</div>

					{#if expandedEventId === ev.id && ev.details}
						<div class="mt-2 p-2.5 rounded-xl bg-black/60 border border-white/[0.04] font-mono text-[11px] text-zinc-400 break-all">
							{ev.details}
						</div>
					{/if}
				</div>
			{/each}
		{/if}
	</div>
</div>
