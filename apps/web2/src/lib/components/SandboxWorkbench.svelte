<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import AttackConsole from './AttackConsole.svelte';
	import BaoSandboxPanel from './BaoSandboxPanel.svelte';
	import ChallengeGrid from './ChallengeGrid.svelte';
	import CorrelatedEventTimeline from './CorrelatedEventTimeline.svelte';
	import DabaoTelemetryCard from './DabaoTelemetryCard.svelte';
	import DirectionPad from './DirectionPad.svelte';
	import Icon from './Icon.svelte';
	import SessionCard from './SessionCard.svelte';
	import StatusBanner from './StatusBanner.svelte';
	import WindowFrame from './WindowFrame.svelte';
	import { ChallengeStore } from '../stores/challenge.svelte.js';
	import { deviceStore } from '../stores/device.svelte.js';
	import { wasmEnclave } from '../stores/wasm.svelte.js';
	import type { Direction } from '../types/protocol.js';

	const hasHardwareConnected = $derived(deviceStore.mode === 'ble' || deviceStore.mode === 'local');

	const store = new ChallengeStore();

	let secretChar = $state<string>('K');
	let latencyMs = $state<number>(200);
	let activeLabTab = $state<'telemetry' | 'attacks' | 'events'>('telemetry');
	let wasmStarting = $state(false);
	let wasmPinHint = $state<string | null>(null);
	let wasmError = $state<string | null>(null);

	const sampleChars = [
		{ char: 'K', label: 'ASCII' },
		{ char: '🚀', label: 'Emoji' },
		{ char: '龙', label: 'CJK' },
		{ char: 'Ψ', label: 'Greek' },
		{ char: 'Ж', label: 'Cyrillic' },
		{ char: 'Ñ', label: 'Latin+' }
	];

	function initChallenge(timeoutSecs = 60, charOverride?: string) {
		wasmPinHint = null;
		wasmError = null;
		const targetChar = charOverride ?? secretChar;
		secretChar = targetChar;
		store.initMock({
			timeoutSecs,
			secretChar: targetChar,
			latencyMs
		});
	}

	async function runLiveWasmSession() {
		wasmStarting = true;
		wasmError = null;
		try {
			if (deviceStore.mode !== 'wasm') {
				const connected = await deviceStore.connectWasm();
				if (!connected) {
					wasmError = deviceStore.error || 'Failed to initialize WASM enclave';
					return;
				}
			}
			const res = await wasmEnclave.issueDemoSession<{
				session_id: string;
				device_code?: string;
			}>('', 60);
			if (!res.ok || !res.data?.session_id) {
				wasmError = res.error || 'Could not issue Rust WASM demo session';
				return;
			}
			wasmPinHint = res.data.device_code || null;
			await store.loadSession(res.data.session_id);
			void deviceStore.refreshWasmSnapshot();
		} finally {
			wasmStarting = false;
		}
	}

	async function runAutoPass() {
		initChallenge(60);
		if (store.expectedDirection) {
			store.selectDirection(store.expectedDirection);
			await store.submit();
		}
	}

	async function runAutoFail() {
		initChallenge(60);
		const dirs: Direction[] = ['U', 'D', 'L', 'R'];
		const wrong = dirs.find((d) => d !== store.expectedDirection) ?? 'U';
		store.selectDirection(wrong);
		await store.submit();
	}

	function handleKeydown(e: KeyboardEvent) {
		const tag = (e.target as HTMLElement | null)?.tagName;
		if (store.status !== 'Challenging') return;

		if (e.key === 'Escape') {
			e.preventDefault();
			store.cancel();
			return;
		}
		if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;

		const key = e.key;
		if (key === 'ArrowUp' || key === 'w' || key === 'W') {
			e.preventDefault();
			store.selectDirection('U');
		} else if (key === 'ArrowDown' || key === 's' || key === 'S') {
			e.preventDefault();
			store.selectDirection('D');
		} else if (key === 'ArrowLeft' || key === 'a' || key === 'A') {
			e.preventDefault();
			store.selectDirection('L');
		} else if (key === 'ArrowRight' || key === 'd' || key === 'D') {
			e.preventDefault();
			store.selectDirection('R');
		} else if (key === 'x' || key === 'X') {
			e.preventDefault();
			store.selectDirection('S');
		} else if (key === 'Enter' || key === ' ') {
			e.preventDefault();
			if (store.canSubmit) {
				store.submit();
			}
		} else if (key === 'Escape') {
			e.preventDefault();
			store.cancel();
		}
	}

	onMount(() => {
		initChallenge(60);
	});

	onDestroy(() => {
		store.destroy();
	});
</script>

<svelte:window onkeydown={handleKeydown} />

<WindowFrame title="Sandbox.app" subtitle="humbled_wasm_enclave — WASM Simulator">
<div class="space-y-8">
	<!-- Sandbox Header -->
	<div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 border-b border-outline-variant/40 pb-5">
		<div class="space-y-1.5">
			<div class="inline-flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
				<Icon name="developer_board" class="w-3.5 h-3.5" />
				<span>Isolated Hardware & Challenge Playground</span>
			</div>
			<h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-on-surface">
				Developer Simulation Sandbox
			</h2>
			<p class="text-xs sm:text-sm text-on-surface-variant max-w-2xl">
				Interactive workbench for visual challenge flows, UTF-8 matrix validation, Dabao glitch-sensor telemetry, fault injection, and microkernel event correlation.
			</p>
		</div>

		<a
			href="/oauth/device"
			class="px-3.5 py-2 rounded-lg border border-outline-variant/60 bg-surface-container-low hover:bg-surface-container text-xs font-mono text-on-surface flex items-center gap-2 transition-colors self-start sm:self-auto"
		>
			<Icon name="pin" class="w-3.5 h-3.5 text-primary" />
			<span>Live Device Auth →</span>
		</a>
	</div>

	<!-- Simulation Controls Toolbar -->
	<section class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 shadow-xl space-y-4">
		<div class="flex flex-col lg:flex-row lg:items-center justify-between gap-4">
			<!-- Preset Actions -->
			<div class="space-y-1.5">
				<span class="block text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
					Deterministic Challenge Presets
				</span>
				<div class="flex flex-wrap items-center gap-2">
					<button
						type="button"
						onclick={runAutoPass}
						class="px-3.5 py-2 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold transition-colors cursor-pointer"
					>
						Auto-Pass
					</button>
					<button
						type="button"
						onclick={runAutoFail}
						class="px-3.5 py-2 rounded-lg bg-error-container/40 hover:bg-error-container/60 border border-error/40 text-error font-mono text-xs font-semibold transition-colors cursor-pointer"
					>
						Auto-Fail
					</button>
					<button
						type="button"
						onclick={() => initChallenge(8)}
						class="px-3.5 py-2 rounded-lg border border-[var(--color-wasm-border)] bg-[var(--color-wasm-bg)] hover:opacity-90 text-[var(--color-wasm)] font-mono text-xs font-semibold transition-colors cursor-pointer"
					>
						Fast Timeout (8s)
					</button>
					<button
						type="button"
						onclick={() => initChallenge(60)}
						class="px-3.5 py-2 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-on-surface font-mono text-xs transition-colors cursor-pointer"
					>
						Fresh Challenge
					</button>
					<button
						type="button"
						onclick={runLiveWasmSession}
						disabled={wasmStarting}
						data-testid="run-wasm-session-btn"
						class="px-3.5 py-2 rounded-lg border border-[var(--color-wasm-border)] bg-[var(--color-wasm-bg)] hover:opacity-90 text-[var(--color-wasm)] font-mono text-xs font-semibold inline-flex items-center gap-1.5 transition-colors cursor-pointer disabled:opacity-50"
					>
						<Icon name="developer_board" class="w-3.5 h-3.5" />
						<span>{wasmStarting ? 'Booting WASM...' : 'Live Rust WASM Session'}</span>
					</button>
				</div>
				{#if wasmError}
					<p class="text-[11px] font-mono text-error">{wasmError}</p>
				{/if}
			</div>

			<!-- UTF-8 Charset & Latency -->
			<div class="flex flex-wrap items-end gap-4">
				<div class="space-y-1.5">
					<span class="block text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
						Secret Character Script
					</span>
					<div class="flex flex-wrap items-center gap-1.5">
						{#each sampleChars as sc}
							<button
								type="button"
								onclick={() => initChallenge(60, sc.char)}
								class="px-2.5 py-1.5 rounded-lg text-xs font-mono border transition-colors cursor-pointer {secretChar === sc.char ? 'bg-primary-container/20 border-primary/50 text-primary' : 'bg-surface-container-lowest border-outline-variant/50 text-on-surface hover:border-outline-variant'}"
								title={sc.label}
							>
								<span>{sc.char}</span>
								<span class="ml-1 text-[10px] text-on-surface-variant">{sc.label}</span>
							</button>
						{/each}
					</div>
				</div>

				<div class="space-y-1.5">
					<label for="latency-select" class="block text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
						Latency
					</label>
					<select
						id="latency-select"
						bind:value={latencyMs}
						onchange={() => {
							store.mockLatencyMs = latencyMs;
						}}
						class="px-3 py-1.5 rounded-lg bg-surface-container-lowest border border-outline-variant/60 text-xs font-mono text-on-surface focus:outline-none focus:border-primary"
					>
						<option value={0}>0ms (Instant)</option>
						<option value={200}>200ms (USB)</option>
						<option value={800}>800ms (WAN)</option>
						<option value={2500}>2500ms (Slow)</option>
					</select>
				</div>
			</div>
		</div>
	</section>

	<!-- Interactive Challenge Area -->
	<div class="space-y-6">
		<SessionCard
			sessionId={store.sessionId}
			fingerprint={store.fingerprint}
			digest={store.digest}
			remainingSeconds={store.remainingSeconds}
			urgency={store.timerUrgency}
			round={store.round}
			totalRounds={store.totalRounds}
			status={store.status}
		/>

		{#if store.status === 'Challenging'}
			<div class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-2xl space-y-6">
				<div class="flex flex-wrap items-center justify-between gap-2 pb-3 border-b border-outline-variant/40 text-xs font-mono">
					{#if store.isMock}
						<div class="flex items-center gap-2 text-on-surface-variant">
							<span>Target Secret Char:</span>
							<span class="px-2 py-0.5 rounded bg-surface-container border border-primary/40 text-primary font-bold">
								{store.secretChar}
							</span>
						</div>
						{#if store.expectedDirection}
							<div class="text-on-surface-variant">
								Expected Bucket Direction:
								<span class="text-primary font-bold">{store.expectedDirection}</span>
							</div>
						{/if}
					{:else}
						<div class="flex flex-wrap items-center gap-2 text-[var(--color-wasm)]">
							<span class="px-2 py-0.5 rounded bg-[var(--color-wasm-bg)] border border-[var(--color-wasm-border)] font-semibold">
								SIMULATED / SANDBOX ONLY · RUST WASM
							</span>
							<span class="text-on-surface-variant">
								Default Demo Secret: <strong class="text-on-surface">K</strong> (or custom secret from /onboarding)
							</span>
						</div>
						{#if wasmPinHint}
							<div class="text-on-surface-variant">
								OAuth PIN: <span class="text-[var(--color-wasm)] font-bold">{wasmPinHint}</span>
							</div>
						{/if}
					{/if}
				</div>

				<ChallengeGrid
					buckets={store.buckets}
					colorBuckets={store.colorBuckets}
					grid={store.grid}
					colors={store.colors}
					legend={store.legend}
					secretChar={store.secretChar}
				/>

				<div class="pt-5 border-t border-outline-variant/40">
					<DirectionPad
						selectedDirection={store.selectedDirection}
						canSubmit={store.canSubmit}
						isSubmitting={store.isSubmitting}
						onSelect={(d) => store.selectDirection(d)}
						onSubmit={() => store.submit()}
						onCancel={() => store.cancel()}
					/>
				</div>
			</div>
		{:else}
			<StatusBanner
				status={store.status}
				errorMessage={store.errorMessage}
				adminToken={store.adminToken}
				allowReset={true}
				onReset={() => initChallenge(60)}
			/>
		{/if}
	</div>

	<!-- Connected Hardware Lab (BaoSandbox: Only visible when BLE or USB/Local is attached) -->
	{#if hasHardwareConnected}
		<BaoSandboxPanel />
	{:else}
		<div
			data-testid="bao-sandbox-locked"
			class="rounded-xl border border-outline-variant/50 bg-surface-container-low/60 px-4 py-3 flex flex-wrap items-center justify-between gap-3 text-xs font-mono"
		>
			<div class="flex items-center gap-2.5 text-on-surface-variant">
				<Icon name="lock" class="w-4 h-4 text-outline shrink-0" />
				<span>
					<strong class="text-on-surface">Sandbox-Bao.app (Hardware Lab)</strong> is locked ({deviceStore.mode === 'wasm' ? '⊘ Unsupported device connected: WASM Sim' : '⊘ Connect physical BLE / USB-C device'}). Below is the in-browser WASM Sandbox.
				</span>
			</div>
			<div class="flex flex-wrap items-center gap-2">
				<a
					href="/sandbox-bao"
					class="px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container-lowest hover:border-primary/40 hover:text-primary text-on-surface-variant transition-colors whitespace-nowrap"
				>
					Sandbox-Bao.app →
				</a>
				<button
					type="button"
					onclick={() => deviceStore.openConnectModal()}
					class="px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container hover:border-primary/40 hover:text-primary text-on-surface cursor-pointer transition-colors whitespace-nowrap"
				>
					Connect Hardware
				</button>
			</div>
		</div>
	{/if}

	<!-- WASM Enclave Simulation Labs (Strictly In-Browser Rust WASM) -->
	<section class="space-y-4 pt-4 border-t border-outline-variant/40">
		<div class="flex flex-col lg:flex-row lg:items-center justify-between gap-3">
			<div class="space-y-0.5 min-w-0">
				<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-[var(--color-wasm)] block">
					In-Browser WASM Sandbox · Simulated Silicon Instrumentation
				</span>
				<h3 class="text-lg font-bold text-on-surface">
					Glitch Sensors, Fault Injection & Microkernel Telemetry
				</h3>
			</div>

			<div class="flex flex-wrap items-center gap-1.5 font-mono text-xs shrink-0" role="tablist" aria-label="WASM sandbox lab panels">
				<button
					type="button"
					role="tab"
					aria-selected={activeLabTab === 'telemetry'}
					onclick={() => {
						activeLabTab = 'telemetry';
					}}
					class="px-3 py-1.5 rounded-lg border transition-colors cursor-pointer whitespace-nowrap {activeLabTab === 'telemetry' ? 'bg-primary-container/20 text-primary border-primary/50 font-semibold' : 'bg-surface-container-low text-on-surface-variant border-outline-variant/60 hover:text-on-surface'}"
				>
					Glitch Sensors & Telemetry
				</button>
				<button
					type="button"
					role="tab"
					aria-selected={activeLabTab === 'attacks'}
					onclick={() => {
						activeLabTab = 'attacks';
					}}
					class="px-3 py-1.5 rounded-lg border transition-colors cursor-pointer whitespace-nowrap {activeLabTab === 'attacks' ? 'bg-error-container/35 text-error border-error/40 font-semibold' : 'bg-surface-container-low text-on-surface-variant border-outline-variant/60 hover:text-on-surface'}"
				>
					Attack Console
				</button>
				<button
					type="button"
					role="tab"
					aria-selected={activeLabTab === 'events'}
					onclick={() => {
						activeLabTab = 'events';
					}}
					class="px-3 py-1.5 rounded-lg border transition-colors cursor-pointer whitespace-nowrap {activeLabTab === 'events' ? 'bg-primary-container/20 text-primary border-primary/50 font-semibold' : 'bg-surface-container-low text-on-surface-variant border-outline-variant/60 hover:text-on-surface'}"
				>
					Event Timeline
				</button>
			</div>
		</div>

		{#if activeLabTab === 'telemetry'}
			<DabaoTelemetryCard source="wasm" />
		{:else if activeLabTab === 'attacks'}
			<AttackConsole source="wasm" />
		{:else}
			<CorrelatedEventTimeline source="wasm" />
		{/if}
	</section>
</div>
</WindowFrame>
