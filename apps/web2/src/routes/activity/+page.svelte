<script lang="ts">
	import WindowFrame from '#lib/components/WindowFrame.svelte';
	import AppIcon from '#lib/components/AppIcon.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import { fetchActivityStats } from '#lib/stores/api.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import type { ActivityDayEntry, ActivityStatsResponse, DifficultyPoint } from '#lib/types/protocol.js';

	const isHardwareConnected = $derived(
		deviceStore.mode === 'local' || deviceStore.mode === 'simulator' || deviceStore.mode === 'ble'
	);
	const isSimulation = $derived(deviceStore.mode === 'wasm');

	let stats = $state<ActivityStatsResponse | null>(null);
	let loading = $state(false);
	let error = $state<string | null>(null);
	let lastFetchedAt = $state<string | null>(null);
	let selectedDay = $state<HeatmapCell | null>(null);
	let selectedPoint = $state<DifficultyPoint | null>(null);

	interface HeatmapCell {
		date: string;
		dayOfWeek: number;
		weekIndex: number;
		success: number;
		failed: number;
		maxRounds: number;
		inRange: boolean;
		color: string;
		label: string;
	}

	const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

	function utcDateKey(d: Date): string {
		const y = d.getUTCFullYear();
		const m = String(d.getUTCMonth() + 1).padStart(2, '0');
		const day = String(d.getUTCDate()).padStart(2, '0');
		return `${y}-${m}-${day}`;
	}

	function cellColor(entry: ActivityDayEntry | undefined, inRange: boolean): string {
		if (!inRange) return 'transparent';
		if (!entry || (entry.success_count === 0 && entry.failed_count === 0)) {
			return '#e2e8f0';
		}
		if (entry.success_count > 0 && entry.failed_count > 0) {
			return '#f59e0b';
		}
		if (entry.failed_count > 0) {
			if (entry.failed_count >= 4) return '#b91c1c';
			if (entry.failed_count >= 2) return '#ef4444';
			return '#f87171';
		}
		if (entry.success_count >= 5) return '#047857';
		if (entry.success_count >= 2) return '#10b981';
		return '#34d399';
	}

	const heatmapData = $derived.by(() => {
		const dayMap: Record<string, ActivityDayEntry> = {};
		for (const d of stats?.days ?? []) {
			dayMap[d.date] = d;
		}

		const now = new Date();
		const endUtc = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate()));
		const startRangeUtc = new Date(endUtc.getTime() - 364 * 86_400_000);
		// Align grid start back to Sunday for clean 7-row GitHub-style calendar columns
		const gridStartUtc = new Date(startRangeUtc.getTime() - startRangeUtc.getUTCDay() * 86_400_000);

		const cells: HeatmapCell[] = [];
		const monthLabels: { weekIndex: number; label: string }[] = [];
		let lastSeenMonth = -1;

		const totalDays = Math.round((endUtc.getTime() - gridStartUtc.getTime()) / 86_400_000) + 1;
		for (let i = 0; i < totalDays; i++) {
			const cur = new Date(gridStartUtc.getTime() + i * 86_400_000);
			const weekIndex = Math.floor(i / 7);
			const dayOfWeek = cur.getUTCDay();
			const inRange = cur.getTime() >= startRangeUtc.getTime() && cur.getTime() <= endUtc.getTime();
			const key = utcDateKey(cur);
			const entry = dayMap[key];
			const success = entry?.success_count ?? 0;
			const failed = entry?.failed_count ?? 0;
			const maxRounds = entry?.max_difficulty_rounds ?? 0;

			if (inRange && dayOfWeek === 0) {
				const m = cur.getUTCMonth();
				if (m !== lastSeenMonth) {
					monthLabels.push({ weekIndex, label: MONTHS[m] });
					lastSeenMonth = m;
				}
			}

			cells.push({
				date: key,
				dayOfWeek,
				weekIndex,
				success,
				failed,
				maxRounds,
				inRange,
				color: cellColor(entry, inRange),
				label: `${key}: ${success} valid, ${failed} failed${maxRounds ? ` (peak ${maxRounds} rounds)` : ''}`
			});
		}

		const numWeeks = Math.ceil(totalDays / 7);
		return { cells, monthLabels, numWeeks };
	});

	const difficultyChart = $derived.by(() => {
		const raw = stats?.difficulty_history ?? [];
		const currentRounds = stats?.current_ssh_rounds ?? 2;
		const points: (DifficultyPoint & { x: number; y: number; color: string })[] = [];

		const width = 760;
		const height = 210;
		const padLeft = 42;
		const padRight = 18;
		const padTop = 18;
		const padBottom = 30;
		const plotW = width - padLeft - padRight;
		const plotH = height - padTop - padBottom;

		const maxRoundsInData = raw.reduce(
			(acc, pt) => Math.max(acc, pt.ssh_effective_rounds),
			currentRounds
		);
		const yMax = Math.min(30, Math.max(10, Math.ceil((maxRoundsInData + 2) / 2) * 2));
		const yMin = 2;

		const yFor = (rounds: number) => {
			const clamped = Math.max(yMin, Math.min(yMax, rounds));
			const ratio = (clamped - yMin) / Math.max(1, yMax - yMin);
			return padTop + plotH - ratio * plotH;
		};

		const source: DifficultyPoint[] =
			raw.length > 0
				? raw
				: [
						{
							timestamp: Math.floor(Date.now() / 1000),
							ssh_effective_rounds: currentRounds,
							outcome: 'success'
						}
					];

		const n = source.length;
		for (let i = 0; i < n; i++) {
			const pt = source[i];
			const x = n === 1 ? padLeft + plotW * 0.5 : padLeft + (i / (n - 1)) * plotW;
			const y = yFor(pt.ssh_effective_rounds);
			const color =
				pt.outcome === 'lockout'
					? '#9333ea'
					: pt.outcome === 'failed'
						? '#ef4444'
						: '#10b981';
			points.push({ ...pt, x, y, color });
		}

		let linePath = '';
		let areaPath = '';
		if (points.length === 1) {
			const y = points[0].y;
			linePath = `M ${padLeft} ${y} L ${width - padRight} ${y}`;
			areaPath = `M ${padLeft} ${y} L ${width - padRight} ${y} L ${width - padRight} ${padTop + plotH} L ${padLeft} ${padTop + plotH} Z`;
		} else if (points.length > 1) {
			linePath = points
				.map((pt, idx) => `${idx === 0 ? 'M' : 'L'} ${pt.x.toFixed(1)} ${pt.y.toFixed(1)}`)
				.join(' ');
			const last = points[points.length - 1];
			const first = points[0];
			areaPath = `${linePath} L ${last.x.toFixed(1)} ${(padTop + plotH).toFixed(1)} L ${first.x.toFixed(1)} ${(padTop + plotH).toFixed(1)} Z`;
		}

		const gridTicks: number[] = [];
		const step = yMax >= 24 ? 6 : yMax >= 16 ? 4 : 2;
		for (let r = 2; r <= yMax; r += step) {
			gridTicks.push(r);
		}
		if (gridTicks[gridTicks.length - 1] !== yMax) {
			gridTicks.push(yMax);
		}

		return {
			width,
			height,
			padLeft,
			padRight,
			padTop,
			padBottom,
			plotW,
			plotH,
			yMax,
			yFor,
			points,
			linePath,
			areaPath,
			gridTicks,
			hasRealHistory: raw.length > 0
		};
	});

	const recentHistory = $derived(
		[...(stats?.difficulty_history ?? [])].reverse().slice(0, 10)
	);

	const effectiveRounds = $derived(stats?.current_ssh_rounds ?? 2);
	const effectiveOwc = $derived(stats?.current_owc ?? deviceStore.owcCounter);

	async function loadStats() {
		if (!isHardwareConnected) return;
		loading = true;
		error = null;
		try {
			const res = await fetchActivityStats();
			if (!res.ok || !res.data) {
				error = res.error || 'Activity telemetry unavailable';
				return;
			}
			stats = res.data;
			lastFetchedAt = new Date().toLocaleTimeString([], {
				hour: '2-digit',
				minute: '2-digit',
				second: '2-digit'
			});
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		if (isHardwareConnected) {
			void loadStats();
		} else {
			stats = null;
			error = null;
		}
	});

	function formatEpoch(ts: number): string {
		if (!ts) return '—';
		return new Date(ts * 1000).toLocaleString([], {
			month: 'short',
			day: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		});
	}
</script>

<svelte:head>
	<title>Activity Monitor.app — Humbled</title>
</svelte:head>

<WindowFrame
	title="Activity Monitor.app"
	subtitle={isHardwareConnected
		? '365-Day Signer Telemetry & 1P* Difficulty History (Read-Only)'
		: 'Hardware Telemetry Monitor'}
	badge={isHardwareConnected
		? deviceStore.mode === 'ble'
			? 'BLE TELEMETRY'
			: 'HARDWARE TELEMETRY'
		: 'DISABLED'}
>
	<div class="w-full h-full overflow-y-auto p-4 sm:p-6 space-y-5 bg-surface-container-low/60">
		{#if !isHardwareConnected}
			<section class="max-w-2xl mx-auto my-6 rounded-2xl border border-outline-variant/80 bg-surface-container-lowest p-6 sm:p-8 text-center space-y-5 shadow-sm">
				<div class="flex justify-center">
					<AppIcon kind="activity" size="lg" forbidden={true} class="scale-110" />
				</div>

				<div class="space-y-2">
					<div class="inline-flex items-center gap-1.5 rounded-full border border-error/30 bg-error/20 px-3 py-1 text-[11px] font-mono text-error">
						<Icon name="lock" class="w-3.5 h-3.5" />
						<span>{isSimulation ? '⊘ DISABLED IN WASM SIMULATION' : '⊘ HARDWARE REQUIRED'}</span>
					</div>
					<h1 class="text-xl font-bold text-on-surface tracking-tight">
						Activity Monitor.app is Hardware-Only
					</h1>
					<p class="text-sm text-on-surface-variant leading-relaxed">
						{#if isSimulation}
							You are currently running in <strong class="text-on-surface font-mono">WASM Simulation</strong>.
							The 365-day login heatmap and 1P* difficulty escalation history track real authentication events
							persisted by <strong class="text-on-surface font-mono">Baochip / Enclave Signer</strong> and are
							disabled in simulation mode.
						{:else}
							Connect to your humbled device over <strong class="text-on-surface font-mono">USB-C</strong> or
							<strong class="text-on-surface font-mono">Bluetooth LE</strong> to inspect the unauthenticated
							read-only telemetry logs and yearly attempt graph.
						{/if}
					</p>
				</div>

				<div class="flex flex-wrap items-center justify-center gap-3 pt-1 font-mono text-xs">
					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						class="px-5 py-2.5 rounded-xl bg-primary hover:brightness-110 text-on-primary font-semibold cursor-pointer transition-all whitespace-nowrap"
					>
						Connect USB-C or BLE Hardware
					</button>
					<a
						href="/sandbox"
						class="px-4 py-2.5 rounded-xl border border-outline-variant/80 bg-surface-container hover:bg-surface-container-high text-on-surface transition-colors whitespace-nowrap"
					>
						Open Sandbox.app (1P* Sim) →
					</a>
				</div>
			</section>
		{:else}
			<!-- Header Bar -->
			<div class="flex flex-wrap items-center justify-between gap-3">
				<div class="flex items-center gap-3">
					<AppIcon kind="activity" size="md" />
					<div>
						<div class="flex items-center gap-2 flex-wrap">
							<h1 class="text-lg sm:text-xl font-bold text-on-surface tracking-tight">
								Signer &amp; Baochip Activity Monitor
							</h1>
							<span class="inline-flex items-center gap-1 rounded-full bg-emerald-500/12 border border-emerald-500/35 px-2.5 py-0.5 text-[10px] font-mono text-emerald-700 font-semibold">
								NO AUTH REQUIRED (READ-ONLY)
							</span>
						</div>
						<p class="text-xs text-on-surface-variant">
							Connected via <strong class="text-on-surface font-mono">{deviceStore.deviceName || (deviceStore.mode === 'ble' ? 'BLE Bridge' : 'Local Enclave')}</strong>
							{#if lastFetchedAt}
								· Synced {lastFetchedAt}
							{/if}
						</p>
					</div>
				</div>

				<button
					type="button"
					onclick={() => void loadStats()}
					disabled={loading}
					class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-xl border border-outline-variant/80 bg-surface-container-lowest hover:bg-surface-container text-xs font-mono text-on-surface cursor-pointer disabled:opacity-50 transition-colors"
				>
					<Icon name="refresh" class="w-3.5 h-3.5 {loading ? 'animate-spin' : ''}" />
					<span>{loading ? 'Syncing…' : 'Refresh Stats'}</span>
				</button>
			</div>

			{#if error}
				<div class="rounded-xl border border-amber-500/50 bg-amber-500/20 px-4 py-3 text-xs text-amber-100 flex flex-wrap items-center justify-between gap-3">
					<div class="flex items-start gap-2.5">
						<Icon name="warning" class="w-4 h-4 text-amber-600 shrink-0 mt-0.5" />
						<div class="space-y-1">
							<div class="font-semibold">
								{#if deviceStore.mode === 'ble'}
									Activity Monitor Disabled in Pure BLE — `humbled daemon` Required
								{:else}
									Could not fetch `/api/activity` from local humbled agent
								{/if}
							</div>
							<p class="font-mono text-[11px] opacity-85">
								{error} — Turn on <code class="font-semibold">humbled daemon</code> or <code class="font-semibold">humbled start</code> (with USB-C Baochip or <code class="font-semibold">--ble --pubkey</code>) to view yearly activity telemetry.
							</p>
						</div>
					</div>
					<button
						type="button"
						onclick={() => deviceStore.openDaemonAssistant()}
						class="px-3.5 py-1.5 rounded-lg border border-amber-600/45 bg-amber-500/20 hover:bg-amber-500/35 text-amber-200 font-mono text-[11px] font-semibold cursor-pointer transition-colors whitespace-nowrap"
					>
						Turn On humbled daemon →
					</button>
				</div>
			{/if}

			<!-- Summary KPI Strip -->
			<div class="grid grid-cols-2 lg:grid-cols-4 gap-3">
				<div class="rounded-2xl border border-outline-variant/75 bg-surface-container-lowest p-4 space-y-1 shadow-xs">
					<div class="text-[11px] font-mono uppercase tracking-wider text-on-surface-variant">
						Valid Logins (365d)
					</div>
					<div class="text-2xl font-bold font-mono text-emerald-600 tabular-nums">
						{stats?.total_success_year ?? 0}
					</div>
					<div class="text-[11px] text-on-surface-variant">
						Verified 1P* hardware signatures
					</div>
				</div>

				<div class="rounded-2xl border border-outline-variant/75 bg-surface-container-lowest p-4 space-y-1 shadow-xs">
					<div class="text-[11px] font-mono uppercase tracking-wider text-on-surface-variant">
						Failed / Lockouts (365d)
					</div>
					<div class="text-2xl font-bold font-mono {(stats?.total_failed_year ?? 0) > 0 ? 'text-red-600' : 'text-on-surface'} tabular-nums">
						{stats?.total_failed_year ?? 0}
					</div>
					<div class="text-[11px] text-on-surface-variant">
						Wrong responses &amp; escalations
					</div>
				</div>

				<div class="rounded-2xl border border-outline-variant/75 bg-surface-container-lowest p-4 space-y-1 shadow-xs">
					<div class="text-[11px] font-mono uppercase tracking-wider text-on-surface-variant">
						Current Difficulty
					</div>
					<div class="text-2xl font-bold font-mono {effectiveRounds > 2 ? 'text-amber-600' : 'text-primary'} tabular-nums">
						{effectiveRounds} <span class="text-sm font-normal text-on-surface-variant">rounds</span>
					</div>
					<div class="text-[11px] text-on-surface-variant">
						{effectiveRounds === 2 ? 'Baseline (2/2) · Unescalated' : 'Escalated (+2/fail, ÷2/valid)'}
					</div>
				</div>

				<div class="rounded-2xl border border-outline-variant/75 bg-surface-container-lowest p-4 space-y-1 shadow-xs">
					<div class="text-[11px] font-mono uppercase tracking-wider text-on-surface-variant">
						Baochip OWC Counter
					</div>
					<div class="flex items-baseline gap-2">
						<span class="text-2xl font-bold font-mono text-on-surface tabular-nums">
							{effectiveOwc !== null && effectiveOwc !== undefined ? `#${effectiveOwc}` : '—'}
						</span>
						{#if stats?.tampered}
							<span class="text-[10px] font-mono px-2 py-0.5 rounded-full bg-red-500/15 text-red-700 border border-red-500/35">
								TAMPERED
							</span>
						{:else}
							<span class="text-[10px] font-mono px-2 py-0.5 rounded-full bg-emerald-500/12 text-emerald-700 border border-emerald-500/30">
								SEALED
							</span>
						{/if}
					</div>
					<div class="text-[11px] text-on-surface-variant">
						Monotonic anti-rollback fuse
					</div>
				</div>
			</div>

			<!-- 365-Day Yearly Heatmap -->
			<section class="rounded-2xl border border-outline-variant/75 bg-surface-container-lowest p-4 sm:p-5 space-y-4 shadow-xs">
				<div class="flex flex-wrap items-center justify-between gap-2">
					<div>
						<h2 class="text-sm sm:text-base font-bold text-on-surface">
							365-Day Authentication Attempt Heatmap
						</h2>
						<p class="text-xs text-on-surface-variant">
							Daily breakdown of valid SSH logins vs. failed attempts across the past year (UTC).
						</p>
					</div>

					<div class="flex flex-wrap items-center gap-3 text-[11px] font-mono text-on-surface-variant">
						<span class="inline-flex items-center gap-1.5">
							<span class="w-3 h-3 rounded-xs inline-block border border-black/10" style="background:#e2e8f0"></span>
							Idle
						</span>
						<span class="inline-flex items-center gap-1.5">
							<span class="w-3 h-3 rounded-xs inline-block border border-black/10" style="background:#10b981"></span>
							Valid Only
						</span>
						<span class="inline-flex items-center gap-1.5">
							<span class="w-3 h-3 rounded-xs inline-block border border-black/10" style="background:#f59e0b"></span>
							Mixed (Valid + Fail)
						</span>
						<span class="inline-flex items-center gap-1.5">
							<span class="w-3 h-3 rounded-xs inline-block border border-black/10" style="background:#ef4444"></span>
							Failed / Attack
						</span>
					</div>
				</div>

				<div class="overflow-x-auto pb-1">
					<div class="min-w-[680px]">
						<svg
							viewBox="0 0 {heatmapData.numWeeks * 13 + 34} {7 * 13 + 24}"
							class="w-full h-auto block select-none"
							role="img"
							aria-label="365-day authentication heatmap"
						>
							<!-- Month labels -->
							{#each heatmapData.monthLabels as m (m.weekIndex + '-' + m.label)}
								<text
									x={32 + m.weekIndex * 13}
									y={11}
									font-size="9"
									font-family="ui-monospace, monospace"
									fill="#64748b"
								>
									{m.label}
								</text>
							{/each}

							<!-- Weekday labels -->
							{#each [{ r: 1, t: 'Mon' }, { r: 3, t: 'Wed' }, { r: 5, t: 'Fri' }] as d (d.t)}
								<text
									x={0}
									y={20 + d.r * 13 + 8}
									font-size="9"
									font-family="ui-monospace, monospace"
									fill="#64748b"
								>
									{d.t}
								</text>
							{/each}

							<!-- Day cells -->
							{#each heatmapData.cells as cell (cell.date)}
								{#if cell.inRange}
									<rect
										x={32 + cell.weekIndex * 13}
										y={20 + cell.dayOfWeek * 13}
										width="10.5"
										height="10.5"
										rx="2.5"
										fill={cell.color}
										stroke={selectedDay?.date === cell.date ? '#0f172a' : 'rgba(15,23,42,0.08)'}
										stroke-width={selectedDay?.date === cell.date ? '1.5' : '0.6'}
										class="cursor-pointer transition-opacity hover:opacity-85"
										tabindex="0"
										role="button"
										aria-label={cell.label}
										onmouseenter={() => (selectedDay = cell)}
										onfocus={() => (selectedDay = cell)}
										onclick={() => (selectedDay = cell)}
										onkeydown={(e) => {
											if (e.key === 'Enter' || e.key === ' ') {
												e.preventDefault();
												selectedDay = cell;
											}
										}}
									>
										<title>{cell.label}</title>
									</rect>
								{/if}
							{/each}
						</svg>
					</div>
				</div>

				<div class="rounded-xl bg-surface-container px-3.5 py-2 text-xs font-mono flex flex-wrap items-center justify-between gap-2 text-on-surface-variant">
					{#if selectedDay}
						<span>
							<strong class="text-on-surface">{selectedDay.date}</strong>:
							<span class="text-emerald-700 font-semibold">{selectedDay.success} valid</span>,
							<span class="{selectedDay.failed > 0 ? 'text-red-600 font-semibold' : ''}">{selectedDay.failed} failed</span>
							{#if selectedDay.maxRounds > 0}
								· Peak difficulty <strong class="text-on-surface">{selectedDay.maxRounds} rounds</strong>
							{/if}
						</span>
					{:else}
						<span>Hover or click any day square to inspect daily login counts and peak 1P* difficulty.</span>
					{/if}
					<span class="text-[11px] opacity-80">365-day rolling enclave ring</span>
				</div>
			</section>

			<!-- Difficulty Over Time Chart -->
			<section class="rounded-2xl border border-outline-variant/75 bg-surface-container-lowest p-4 sm:p-5 space-y-4 shadow-xs">
				<div class="flex flex-wrap items-center justify-between gap-2">
					<div>
						<h2 class="text-sm sm:text-base font-bold text-on-surface">
							1P* Challenge Difficulty Over Time
						</h2>
						<p class="text-xs text-on-surface-variant">
							Tracks <code class="font-mono">ssh_effective_rounds</code> over login attempts (baseline 2, escalating on failures up to 30, halving back toward 2 on valid logins).
						</p>
					</div>

					<div class="flex flex-wrap items-center gap-3 text-[11px] font-mono text-on-surface-variant">
						<span class="inline-flex items-center gap-1.5">
							<span class="w-2.5 h-2.5 rounded-full inline-block bg-[#10b981]"></span>
							Success
						</span>
						<span class="inline-flex items-center gap-1.5">
							<span class="w-2.5 h-2.5 rounded-full inline-block bg-[#ef4444]"></span>
							Failed
						</span>
						<span class="inline-flex items-center gap-1.5">
							<span class="w-2.5 h-2.5 rounded-full inline-block bg-[#9333ea]"></span>
							Lockout
						</span>
					</div>
				</div>

				<div class="w-full overflow-x-auto">
					<svg
						viewBox="0 0 {difficultyChart.width} {difficultyChart.height}"
						class="w-full min-w-[520px] h-auto block select-none"
						role="img"
						aria-label="Challenge difficulty escalation over time"
					>
						<defs>
							<linearGradient id="difficultyArea" x1="0" y1="0" x2="0" y2="1">
								<stop offset="0%" stop-color="#2563eb" stop-opacity="0.22" />
								<stop offset="100%" stop-color="#2563eb" stop-opacity="0.02" />
							</linearGradient>
						</defs>

						<!-- Horizontal Gridlines -->
						{#each difficultyChart.gridTicks as tick (tick)}
							{@const gy = difficultyChart.yFor(tick)}
							<line
								x1={difficultyChart.padLeft}
								y1={gy}
								x2={difficultyChart.width - difficultyChart.padRight}
								y2={gy}
								stroke="#e2e8f0"
								stroke-dasharray={tick === 2 ? undefined : '4 4'}
								stroke-width="1"
							/>
							<text
								x={difficultyChart.padLeft - 8}
								y={gy + 3.5}
								text-anchor="end"
								font-size="10"
								font-family="ui-monospace, monospace"
								fill="#64748b"
							>
								{tick}r
							</text>
						{/each}

						<!-- Area & Line -->
						{#if difficultyChart.areaPath}
							<path d={difficultyChart.areaPath} fill="url(#difficultyArea)" />
						{/if}
						{#if difficultyChart.linePath}
							<path
								d={difficultyChart.linePath}
								fill="none"
								stroke="#2563eb"
								stroke-width="2.4"
								stroke-linejoin="round"
								stroke-linecap="round"
							/>
						{/if}

						<!-- Event Markers -->
						{#if difficultyChart.hasRealHistory}
							{#each difficultyChart.points as pt, idx (pt.timestamp + '-' + idx)}
								<circle
									cx={pt.x}
									cy={pt.y}
									r={selectedPoint?.timestamp === pt.timestamp && selectedPoint?.ssh_effective_rounds === pt.ssh_effective_rounds ? 6 : 4.2}
									fill={pt.color}
									stroke="#ffffff"
									stroke-width="1.5"
									class="cursor-pointer transition-all"
									tabindex="0"
									role="button"
									aria-label="{formatEpoch(pt.timestamp)} — {pt.outcome} ({pt.ssh_effective_rounds} rounds)"
									onmouseenter={() => (selectedPoint = pt)}
									onfocus={() => (selectedPoint = pt)}
									onclick={() => (selectedPoint = pt)}
									onkeydown={(e) => {
										if (e.key === 'Enter' || e.key === ' ') {
											e.preventDefault();
											selectedPoint = pt;
										}
									}}
								>
									<title>{formatEpoch(pt.timestamp)} · {pt.outcome.toUpperCase()} · {pt.ssh_effective_rounds} rounds</title>
								</circle>
							{/each}
						{:else}
							<text
								x={difficultyChart.width / 2}
								y={difficultyChart.yFor(effectiveRounds) - 12}
								text-anchor="middle"
								font-size="11"
								font-family="ui-monospace, monospace"
								fill="#64748b"
							>
								Baseline steady at {effectiveRounds} rounds · No SSH challenge events recorded yet
							</text>
						{/if}

						<!-- X-axis baseline -->
						<text
							x={difficultyChart.padLeft}
							y={difficultyChart.height - 6}
							font-size="9.5"
							font-family="ui-monospace, monospace"
							fill="#64748b"
						>
							{difficultyChart.hasRealHistory ? `Oldest (${formatEpoch(difficultyChart.points[0].timestamp)})` : 'Start'}
						</text>
						<text
							x={difficultyChart.width - difficultyChart.padRight}
							y={difficultyChart.height - 6}
							text-anchor="end"
							font-size="9.5"
							font-family="ui-monospace, monospace"
							fill="#64748b"
						>
							{difficultyChart.hasRealHistory
								? `Latest (${formatEpoch(difficultyChart.points[difficultyChart.points.length - 1].timestamp)})`
								: 'Now'}
						</text>
					</svg>
				</div>

				{#if selectedPoint}
					<div class="rounded-xl bg-surface-container px-3.5 py-2 text-xs font-mono flex flex-wrap items-center justify-between gap-2 text-on-surface">
						<span>
							Event at <strong>{formatEpoch(selectedPoint.timestamp)}</strong> · Outcome:
							<span class="{selectedPoint.outcome === 'success' ? 'text-emerald-700' : selectedPoint.outcome === 'lockout' ? 'text-purple-700' : 'text-red-600'} font-bold uppercase">
								{selectedPoint.outcome}
							</span>
						</span>
						<span>
							Difficulty recorded: <strong>{selectedPoint.ssh_effective_rounds} rounds</strong>
						</span>
					</div>
				{/if}

				{#if recentHistory.length > 0}
					<div class="border-t border-outline-variant/60 pt-3">
						<div class="text-[11px] font-mono uppercase tracking-wider text-on-surface-variant mb-2">
							Recent Hardware Challenge Events (Last {recentHistory.length})
						</div>
						<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-5 gap-2">
							{#each recentHistory as ev, i (ev.timestamp + '-' + i)}
								<div class="rounded-xl border border-outline-variant/65 bg-surface-container px-3 py-2 text-[11px] font-mono flex items-center justify-between gap-2">
									<div class="truncate">
										<div class="font-semibold uppercase {ev.outcome === 'success' ? 'text-emerald-700' : ev.outcome === 'lockout' ? 'text-purple-700' : 'text-red-600'}">
											{ev.outcome}
										</div>
										<div class="text-[10px] text-on-surface-variant truncate">
											{formatEpoch(ev.timestamp)}
										</div>
									</div>
									<span class="shrink-0 font-bold text-on-surface">{ev.ssh_effective_rounds}r</span>
								</div>
							{/each}
						</div>
					</div>
				{/if}
			</section>
		{/if}
	</div>
</WindowFrame>
