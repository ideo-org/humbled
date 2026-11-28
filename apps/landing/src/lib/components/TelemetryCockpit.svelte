<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import {
		INITIAL_KEY_SLOTS,
		INITIAL_TRACE_ENTRIES,
		type TraceEntry
	} from '#lib/data/landing.js';

	let selectedSlotId = $state('#01');
	let signatureCounter = $state(184291);
	let opsToday = $state(12);
	let coreVoltage = $state('1.202 V');
	let dieTemp = $state('28.4 °C');
	let entropyBits = $state('01101001');
	let traceEntries = $state<TraceEntry[]>(INITIAL_TRACE_ENTRIES);

	let formattedCounter = $derived(signatureCounter.toLocaleString('en-US'));

	$effect(() => {
		const timer = setInterval(() => {
			const v = (1.198 + Math.random() * 0.006).toFixed(3);
			const t = (28.2 + Math.random() * 0.7).toFixed(1);
			let bits = '';
			for (let i = 0; i < 8; i++) {
				bits += Math.random() > 0.5 ? '1' : '0';
			}
			coreVoltage = `${v} V`;
			dieTemp = `${t} °C`;
			entropyBits = bits;
		}, 1800);

		return () => clearInterval(timer);
	});

	function simulateAuthRequest() {
		signatureCounter += 1;
		opsToday += 1;

		const now = new Date();
		const timeStr = `${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}:${String(now.getSeconds()).padStart(2, '0')}.${String(Math.floor(Math.random() * 900 + 100))}`;
		const slotSuffix = selectedSlotId === '#04' ? '01' : selectedSlotId.replace('#', '');
		const id = `sim-${signatureCounter}-${Math.random().toString(36).slice(2, 6)}`;

		const entry: TraceEntry = {
			id,
			timestamp: timeStr,
			event: `SIM_REQ_SIGN: SLOT_${slotSuffix}`,
			meta: 'SIM_OK',
			tone: 'primary',
			isNew: true
		};

		traceEntries = [entry, ...traceEntries.slice(0, 11)];

		setTimeout(() => {
			traceEntries = traceEntries.map((item) =>
				item.id === id ? { ...item, isNew: false } : item
			);
		}, 1000);
	}
</script>

<section
	id="telemetry"
	class="w-full bg-surface-container-lowest py-space-xl lg:py-24 border-b border-outline-variant/30"
>
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop">
		<div class="flex flex-col md:flex-row md:items-end justify-between mb-space-xl gap-space-md">
			<div>
				<div class="font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-2">
					ENCLAVE TELEMETRY // SIMULATED DABAO MODEL
				</div>
				<h2 class="font-headline-lg text-headline-lg text-on-surface font-semibold tracking-tight">
					Enclave state &amp; key slot matrix.
				</h2>
			</div>

			<div class="flex flex-wrap items-center gap-space-sm">
				<button
					type="button"
					onclick={simulateAuthRequest}
					class="inline-flex items-center gap-2 px-3 py-1.5 rounded bg-primary-container text-on-primary-container hover:bg-primary font-mono-sm text-mono-sm font-semibold transition-all shadow-[0_0_12px_rgba(34,229,139,0.3)] cursor-pointer active:scale-[0.99]"
				>
					<Icon name="play_arrow" class="w-4 h-4" />
					<span>Simulate SSH Auth Request</span>
				</button>
				<div
					class="flex items-center gap-2 px-3 py-1.5 rounded bg-surface-container border border-outline-variant/40 text-on-surface font-mono-sm text-mono-sm"
				>
					<span class="w-2.5 h-2.5 rounded-full bg-primary animate-pulse"></span>
					<span>DABAO-SIM MODEL ONLINE</span>
				</div>
			</div>
		</div>

		<!-- Cockpit Surface -->
		<div class="rounded-xl bg-surface-container-low border border-outline-variant/60 p-space-md lg:p-space-lg">
			<div class="grid grid-cols-1 lg:grid-cols-12 gap-space-md">
				<!-- Subpanel 1: Key Slot Matrix (4 Cols) -->
				<div
					class="lg:col-span-4 p-space-md rounded-lg bg-surface-container-lowest border border-outline-variant/40 flex flex-col justify-between gap-space-md"
				>
					<div>
						<div
							class="flex items-center justify-between text-on-surface-variant font-mono-sm text-mono-sm mb-space-md pb-space-xs border-b border-outline-variant/30"
						>
							<span>KEY SLOTS [3/4 SHOWN]</span>
							<span class="text-primary font-bold">SSH-ED25519</span>
						</div>

						<div class="space-y-space-xs">
							{#each INITIAL_KEY_SLOTS as slot (slot.id)}
								{@const isSelected = selectedSlotId === slot.id}
								<button
									type="button"
									onclick={() => {
										if (slot.allocated) selectedSlotId = slot.id;
									}}
									disabled={!slot.allocated}
									class="w-full p-space-xs rounded bg-surface-container border flex items-center justify-between text-left transition-colors {slot.allocated
										? 'cursor-pointer'
										: 'opacity-50 cursor-default'} {isSelected
										? 'border-primary/50'
										: slot.allocated
											? 'border-outline-variant/30 hover:border-primary/30'
											: 'border-outline-variant/20'}"
								>
									<div class="flex items-center gap-2 min-w-0">
										<span
											class="font-mono-sm text-mono-sm font-bold shrink-0 {slot.allocated
												? 'text-primary'
												: 'text-outline'}"
										>
											{slot.id}
										</span>
										<div class="min-w-0">
											<div
												class="font-body-sm text-body-sm font-medium truncate {slot.allocated
													? 'text-on-surface'
													: 'text-on-surface-variant'}"
											>
												{slot.label}
											</div>
											<div class="font-mono-sm text-mono-sm text-outline truncate w-36">
												{slot.fingerprint}
											</div>
										</div>
									</div>

									{#if slot.status === 'LOCKED'}
										<span
											class="px-2 py-0.5 rounded bg-surface-container-low border border-primary/30 text-primary font-mono-sm text-[10px] uppercase font-bold shrink-0"
										>
											LOCKED
										</span>
									{:else if slot.status === 'READY'}
										<span
											class="px-2 py-0.5 rounded bg-surface-container-low border border-outline-variant/30 text-secondary font-mono-sm text-[10px] uppercase shrink-0"
										>
											READY
										</span>
									{:else if slot.status === 'ACTIVE'}
										<span
											class="px-2 py-0.5 rounded bg-surface-container-low border border-outline-variant/30 text-primary font-mono-sm text-[10px] uppercase font-bold shrink-0"
										>
											ACTIVE
										</span>
									{:else}
										<span class="font-mono-sm text-[10px] text-outline uppercase shrink-0">
											[FREE]
										</span>
									{/if}
								</button>
							{/each}
						</div>
					</div>

					<div
						class="pt-space-md text-on-surface-variant font-mono-sm text-mono-sm flex items-center justify-between border-t border-outline-variant/30"
					>
						<span>DPA CHAFF MASKING:</span>
						<span class="text-primary font-bold">16 CHAFF SLOTS</span>
					</div>
				</div>

				<!-- Subpanel 2: Counters & Real-Time Sensors (4 Cols) -->
				<div
					class="lg:col-span-4 p-space-md rounded-lg bg-surface-container-lowest border border-outline-variant/40 flex flex-col justify-between gap-space-md"
				>
					<div>
						<div
							class="flex items-center justify-between text-on-surface-variant font-mono-sm text-mono-sm mb-space-md pb-space-xs border-b border-outline-variant/30"
						>
							<span>ENCLAVE DIAGNOSTICS (SIM)</span>
							<span class="text-primary font-bold">RCT/APT: PASS</span>
						</div>

						<div class="space-y-space-md">
							<div>
								<div class="text-on-surface-variant font-mono-sm text-mono-sm mb-1">
									MONOTONIC OWC COUNTER (DEMO)
								</div>
								<div class="font-headline-lg text-headline-lg text-on-surface font-mono-lg font-bold tabular-nums">
									{formattedCounter}
								</div>
								<div class="text-primary font-mono-sm text-mono-sm mt-0.5 tabular-nums">
									+{opsToday} simulated requests
								</div>
							</div>

							<div class="grid grid-cols-2 gap-space-xs pt-space-xs">
								<div class="p-space-xs rounded bg-surface-container border border-outline-variant/30">
									<div class="text-outline font-mono-sm text-[10px]">SIM RAIL</div>
									<div class="text-on-surface font-mono-sm text-mono-sm font-semibold tabular-nums">
										{coreVoltage}
									</div>
								</div>
								<div class="p-space-xs rounded bg-surface-container border border-outline-variant/30">
									<div class="text-outline font-mono-sm text-[10px]">SIM TEMP</div>
									<div class="text-on-surface font-mono-sm text-mono-sm font-semibold tabular-nums">
										{dieTemp}
									</div>
								</div>
								<div class="p-space-xs rounded bg-surface-container border border-outline-variant/30">
									<div class="text-outline font-mono-sm text-[10px]">ANTI-ROLLBACK</div>
									<div class="text-primary font-mono-sm text-mono-sm font-semibold">ENGAGED</div>
								</div>
								<div class="p-space-xs rounded bg-surface-container border border-outline-variant/30">
									<div class="text-outline font-mono-sm text-[10px]">TAMPER LOCK</div>
									<div class="text-primary font-mono-sm text-mono-sm font-semibold">FAIL-CLOSED</div>
								</div>
							</div>
						</div>
					</div>

					<div
						class="pt-space-md text-on-surface-variant font-mono-sm text-mono-sm flex items-center justify-between border-t border-outline-variant/30"
					>
						<span>SP 800-90B TRNG:</span>
						<span class="text-primary font-bold flex items-center gap-1.5 tabular-nums">
							<span class="font-mono-sm text-[10px] text-secondary">{entropyBits}</span>
							<span>HEALTHY</span>
						</span>
					</div>
				</div>

				<!-- Subpanel 3: Live HMBL Activity Trace Buffer (4 Cols) -->
				<div
					class="lg:col-span-4 p-space-md rounded-lg bg-surface-container-lowest border border-outline-variant/40 flex flex-col justify-between gap-space-md"
				>
					<div>
						<div
							class="flex items-center justify-between text-on-surface-variant font-mono-sm text-mono-sm mb-space-md pb-space-xs border-b border-outline-variant/30"
						>
							<span>HMBL-TRACE // RING BUFFER</span>
							<span class="w-2 h-2 rounded-full bg-primary animate-pulse"></span>
						</div>

						<div class="space-y-2 font-mono-sm text-mono-sm max-h-56 overflow-y-auto pr-1">
							{#each traceEntries as entry (entry.id)}
								<div
									class="p-1.5 rounded bg-surface-container text-on-surface-variant flex items-center justify-between gap-2 border {entry.isNew
										? 'border-primary/50 animate-pulse'
										: 'border-outline-variant/30'}"
								>
									<span class="tabular-nums {entry.isNew ? 'text-primary font-semibold' : 'text-outline'}">
										{entry.timestamp}
									</span>
									<span
										class="font-medium truncate {entry.tone === 'primary'
											? entry.isNew
												? 'text-on-surface'
												: 'text-primary'
											: entry.tone === 'surface'
												? 'text-on-surface'
												: entry.tone === 'secondary'
													? 'text-secondary'
													: 'text-outline'}"
									>
										{entry.event}
									</span>
									<span class="tabular-nums shrink-0 {entry.isNew ? 'text-primary' : 'text-outline'}">
										{entry.meta}
									</span>
								</div>
							{/each}
						</div>
					</div>

					<div
						class="pt-space-md text-on-surface-variant font-mono-sm text-mono-sm flex items-center justify-between border-t border-outline-variant/30"
					>
						<span>KEY EXPORT:</span>
						<span class="text-secondary">BLOCKED BY SIGNER</span>
					</div>
				</div>
			</div>
		</div>
	</div>
</section>
