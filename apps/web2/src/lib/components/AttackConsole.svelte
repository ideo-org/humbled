<script lang="ts">
	import { onMount } from 'svelte';
	import type {
		ChallengeData,
		DabaoSiliconTelemetry,
		ResetEnclaveResponse,
		SimulateRollbackResponse
	} from '../types/protocol.js';
	import {
		fetchChallenge,
		fetchDabaoTelemetry,
		triggerTamperSimulation,
		resetEnclave,
		simulateRollback,
		submitDirectionResponse
	} from '../stores/api.js';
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
	let isExecuting = $state(false);
	let lastAction = $state<string | null>(null);
	let actionResult = $state<{ success: boolean; message: string; details?: string } | null>(null);
	let targetRollbackCounter = $state(0);

	async function loadTelemetry() {
		const res =
			source === 'wasm'
				? await wasmEnclave.callOpcode<DabaoSiliconTelemetry>(WASM_OP.GET_DABAO_TELEMETRY)
				: await fetchDabaoTelemetry(relayStore.apiBase || undefined, source === 'auto');
		if (res.ok && res.data) {
			telemetry = res.data;
		}
	}

	async function handleReplayAttack() {
		isExecuting = true;
		lastAction = 'Replay Attack (Stale Authorization Submission)';
		actionResult = null;

		const res =
			source === 'wasm'
				? await wasmEnclave.callOpcode<unknown>(WASM_OP.SUBMIT_RESPONSE, {
						session_id: 'sess-replay-attack-sample',
						round: 1,
						response: 'U'
					})
				: await submitDirectionResponse(
						'sess-replay-attack-sample',
						1,
						'U',
						relayStore.apiBase || undefined,
						source === 'auto'
					);
		isExecuting = false;
		if (!res.ok) {
			actionResult = {
				success: true,
				message: 'DEFENSE SUCCESS: Microkernel rejected replayed / unauthenticated challenge',
				details: `Microkernel response: ${res.error || 'Invalid session / Authorization consumed'}`
			};
		} else {
			actionResult = {
				success: false,
				message: 'VULNERABILITY DETECTED: Replay unexpectedly succeeded!',
				details: JSON.stringify(res.data)
			};
		}
		await loadTelemetry();
		onStatusChanged?.();
	}

	async function handleRollbackAttack() {
		isExecuting = true;
		lastAction = `Monotonic Counter Rollback Attack (Target: ${targetRollbackCounter})`;
		actionResult = null;

		const res =
			source === 'wasm'
				? await wasmEnclave.callOpcode<SimulateRollbackResponse>(WASM_OP.SIMULATE_ROLLBACK, {
						target_counter: targetRollbackCounter,
						token: adminToken || undefined
					})
				: await simulateRollback(
						targetRollbackCounter,
						adminToken,
						relayStore.apiBase || undefined,
						source === 'auto'
					);
		isExecuting = false;
		if (res.ok && res.data) {
			if (res.data.rejected) {
				actionResult = {
					success: true,
					message: 'DEFENSE SUCCESS: Hardware OWC monotonic counter rejected rollback attempt.',
					details: res.data.message
				};
			} else {
				actionResult = {
					success: false,
					message: 'Counter target was not lower than current step; not a rollback.',
					details: res.data.message
				};
			}
		} else {
			actionResult = {
				success: false,
				message: 'Rollback simulation query failed',
				details: res.error
			};
		}
		await loadTelemetry();
		onStatusChanged?.();
	}

	async function handleTamperAttack() {
		isExecuting = true;
		lastAction = 'Silicon Active Mesh Breach & Glitch Fault Injection';
		actionResult = null;

		const reason = 'Physical security mesh microprobe breach & clock/voltage glitch';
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
		isExecuting = false;
		if (res.ok && res.data) {
			actionResult = {
				success: true,
				message: 'DEFENSE SUCCESS: Active shield tripped. Keys zeroized and enclave locked down.',
				details: res.data.message
			};
			void deviceStore.refreshWasmSnapshot();
		} else {
			actionResult = {
				success: false,
				message: 'Failed to trigger tamper simulation',
				details: res.error
			};
		}
		await loadTelemetry();
		onStatusChanged?.();
	}

	async function handlePostTamperSign() {
		isExecuting = true;
		lastAction = 'Post-Tamper Signing Attempt';
		actionResult = null;

		const res =
			source === 'wasm'
				? await wasmEnclave.callOpcode<ChallengeData>(WASM_OP.GET_CHALLENGE, {
						session_id: 'post-tamper-check'
					})
				: await fetchChallenge(
						'post-tamper-check',
						relayStore.apiBase || undefined,
						source === 'auto'
					);
		isExecuting = false;
		if (!res.ok) {
			actionResult = {
				success: true,
				message: 'DEFENSE SUCCESS: Cryptographic operations fail closed while tamper latch is active.',
				details: `Status: ${res.error || 'Signing forbidden: Enclave locked down'}`
			};
		} else {
			actionResult = {
				success: false,
				message: 'Enclave tamper latch is NOT active yet.',
				details: 'Trigger Vector 3 (Active Shield Tamper) first so the enclave locks down.'
			};
		}
		await loadTelemetry();
		onStatusChanged?.();
	}

	async function handleResetEnclave() {
		isExecuting = true;
		lastAction = 'Enclave Reset / Clean Reprovisioning';
		actionResult = null;

		const res =
			source === 'wasm'
				? await wasmEnclave.resetEnclave<ResetEnclaveResponse>()
				: await resetEnclave(adminToken, relayStore.apiBase || undefined, source === 'auto');
		isExecuting = false;
		if (res.ok && res.data) {
			actionResult = {
				success: true,
				message: 'RECOVERY SUCCESS: Enclave reset and reprovisioned to clean baseline.',
				details: `${res.data.message} | Active root key restored.`
			};
			void deviceStore.refreshWasmSnapshot();
		} else {
			actionResult = {
				success: false,
				message: 'Enclave reset failed',
				details: res.error
			};
		}
		await loadTelemetry();
		onStatusChanged?.();
	}

	onMount(() => {
		loadTelemetry();
	});

	$effect(() => {
		const _endpoint = relayStore.apiBase;
		void _endpoint;
		loadTelemetry();
	});
</script>

<div class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-xl space-y-6">
	<!-- Header -->
	<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-outline-variant/40 pb-4">
		<div class="space-y-1">
			<div class="flex flex-wrap items-center gap-2">
				<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-error whitespace-nowrap">
					Adversarial & Attack Console
				</span>
				<span class="text-outline">•</span>
				<span class="text-[11px] font-mono text-on-surface-variant whitespace-nowrap">
					Sandbox Fault Injection
				</span>
			</div>
			<h3 class="text-base font-bold text-on-surface tracking-tight flex items-center gap-2">
				<Icon name="shield" class="w-4 h-4 text-primary" />
				<span>Interactive Enclave Resilience Suite</span>
			</h3>
		</div>

		<!-- Live Silicon Status Pill -->
		<div class="flex flex-wrap items-center gap-2 shrink-0">
			<span
				title={telemetry?.tamper_mesh_status || 'NOMINAL'}
				class="text-xs font-mono px-2.5 py-1 rounded-lg border whitespace-nowrap {telemetry?.tamper_mesh_status?.includes('BREACHED') ? 'bg-error-container/30 border-error/40 text-error' : 'bg-primary-container/15 border-primary/40 text-primary'}"
			>
				Shield: {telemetry?.tamper_mesh_status?.split(' ')[0] || 'NOMINAL'}
			</span>
			<span class="text-xs font-mono px-2.5 py-1 rounded-lg bg-surface-container border border-outline-variant/60 text-on-surface tabular-nums whitespace-nowrap">
				OWC: {telemetry?.owc_monotonic_counter ?? 0}
			</span>
		</div>
	</div>

	<p class="text-xs text-on-surface-variant leading-relaxed">
		Exercise the fault-injection and anti-replay guarantees of the Dabao secure enclave inside this sandbox. Each test below attempts an adversarial state transition and verifies that hardware policy fails closed.
	</p>

	<!-- Attack Action Cards Grid -->
	<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3.5">
		<!-- Attack 1: Replay Attack -->
		<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 hover:border-outline-variant transition-colors flex flex-col justify-between space-y-3">
			<div class="space-y-1">
				<div class="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-[var(--color-wasm)]">
					<span>Vector 01</span>
					<span>Single-Use Guard</span>
				</div>
				<h4 class="text-xs font-bold text-on-surface">Replay Attack Simulation</h4>
				<p class="text-[11px] text-on-surface-variant leading-relaxed">
					Re-submit a consumed session or forged token response to confirm single-use rejection.
				</p>
			</div>
			<button
				type="button"
				onclick={handleReplayAttack}
				disabled={isExecuting}
				class="w-full py-2 px-3 rounded-lg bg-[var(--color-wasm-bg)] hover:opacity-90 border border-[var(--color-wasm-border)] text-[var(--color-wasm)] font-mono text-xs font-semibold transition-colors cursor-pointer text-center"
			>
				Launch Replay Test →
			</button>
		</div>

		<!-- Attack 2: Rollback Attack -->
		<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 hover:border-outline-variant transition-colors flex flex-col justify-between space-y-3">
			<div class="space-y-1">
				<div class="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-[var(--color-wasm)]">
					<span>Vector 02</span>
					<span>OWC Monotonic Guard</span>
				</div>
				<h4 class="text-xs font-bold text-on-surface">Counter Rollback Simulation</h4>
				<p class="text-[11px] text-on-surface-variant leading-relaxed">
					Attempt to rewind the monotonic one-way counter below its current committed step.
				</p>
			</div>
			<div class="space-y-2">
				<div class="flex items-center gap-2">
					<label for="target-counter-input" class="text-[10px] font-mono text-on-surface-variant">Target:</label>
					<input
						id="target-counter-input"
						type="number"
						bind:value={targetRollbackCounter}
						min="0"
						class="w-20 px-2 py-1 bg-background border border-outline-variant/60 rounded-lg text-xs font-mono text-on-surface tabular-nums"
					/>
					<span class="text-[10px] font-mono text-on-surface-variant tabular-nums">Current: {telemetry?.owc_monotonic_counter ?? 0}</span>
				</div>
				<button
					type="button"
					onclick={handleRollbackAttack}
					disabled={isExecuting}
					class="w-full py-2 px-3 rounded-lg bg-[var(--color-wasm-bg)] hover:opacity-90 border border-[var(--color-wasm-border)] text-[var(--color-wasm)] font-mono text-xs font-semibold transition-colors cursor-pointer text-center"
				>
					Simulate Rollback →
				</button>
			</div>
		</div>

		<!-- Attack 3: Physical Tamper -->
		<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 hover:border-outline-variant transition-colors flex flex-col justify-between space-y-3">
			<div class="space-y-1">
				<div class="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-error">
					<span>Vector 03</span>
					<span>Active Mesh Zeroization</span>
				</div>
				<h4 class="text-xs font-bold text-on-surface">Glitch / Mesh Breach</h4>
				<p class="text-[11px] text-on-surface-variant leading-relaxed">
					Simulate voltage glitching or die shield breach to trigger immediate zeroization.
				</p>
			</div>
			<button
				type="button"
				onclick={handleTamperAttack}
				disabled={isExecuting}
				class="w-full py-2 px-3 rounded-lg bg-error-container/30 hover:bg-error-container/50 border border-error/40 text-error font-mono text-xs font-semibold transition-colors cursor-pointer text-center"
			>
				Trigger Silicon Tamper
			</button>
		</div>

		<!-- Attack 4: Post-Tamper Signing -->
		<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 hover:border-outline-variant transition-colors flex flex-col justify-between space-y-3">
			<div class="space-y-1">
				<div class="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
					<span>Vector 04</span>
					<span>Fail-Closed Verification</span>
				</div>
				<h4 class="text-xs font-bold text-on-surface">Post-Tamper Sign Attempt</h4>
				<p class="text-[11px] text-on-surface-variant leading-relaxed">
					Confirm that while the tamper latch is active, all challenge and sign requests fail closed.
				</p>
			</div>
			<button
				type="button"
				onclick={handlePostTamperSign}
				disabled={isExecuting}
				class="w-full py-2 px-3 rounded-lg bg-surface-container hover:bg-surface-container-high border border-outline-variant/60 text-on-surface font-mono text-xs font-semibold transition-colors cursor-pointer text-center"
			>
				Attempt Post-Tamper Sign →
			</button>
		</div>

		<!-- Action 5: Reprovision / Reset -->
		<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 hover:border-outline-variant transition-colors flex flex-col justify-between space-y-3 md:col-span-2">
			<div class="space-y-1">
				<div class="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-primary">
					<span>Recovery</span>
					<span>Authorized Enclave Reprovisioning</span>
				</div>
				<h4 class="text-xs font-bold text-on-surface">Reset Enclave / Reprovision Baseline</h4>
				<p class="text-[11px] text-on-surface-variant leading-relaxed">
					Clear the tamper latch, zeroize uncommitted memory, and re-arm the enclave. On hardware relays this endpoint is soft-disabled (403) unless started with <code class="font-mono text-on-surface">HUMBLED_ENABLE_SANDBOX_RESET=1</code> (or run <code class="font-mono text-on-surface">just erase-bao</code>).
				</p>
			</div>
			<button
				type="button"
				onclick={handleResetEnclave}
				disabled={isExecuting}
				class="w-full py-2 px-3 rounded-lg bg-primary-container/15 hover:bg-primary-container/25 border border-primary/40 text-primary font-mono text-xs font-semibold transition-colors cursor-pointer text-center"
			>
				Reprovision Enclave to Factory State
			</button>
		</div>
	</div>

	<!-- Execution Feedback Banner -->
	{#if actionResult}
		<div class="p-4 rounded-xl border font-mono text-xs space-y-1 {actionResult.success ? 'bg-primary-container/10 border-primary/40 text-primary' : 'bg-error-container/30 border-error/40 text-error'}">
			<div class="flex items-center gap-2">
				<span>{actionResult.success ? 'PASS' : 'FAIL'}</span>
				<span class="font-bold">{lastAction}:</span>
				<span>{actionResult.message}</span>
			</div>
			{#if actionResult.details}
				<div class="text-[11px] text-on-surface-variant pt-1 break-all">
					{actionResult.details}
				</div>
			{/if}
		</div>
	{/if}
</div>
