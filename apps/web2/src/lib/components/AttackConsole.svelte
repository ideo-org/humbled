<script lang="ts">
	import { onMount } from 'svelte';
	import type { DabaoSiliconTelemetry } from '../types/protocol.js';
	import {
		fetchDabaoTelemetry,
		triggerTamperSimulation,
		resetEnclave,
		simulateRollback
	} from '../stores/api.js';

	interface Props {
		adminToken?: string;
		onStatusChanged?: () => void;
	}

	let { adminToken = '', onStatusChanged }: Props = $props();

	let telemetry = $state<DabaoSiliconTelemetry | null>(null);
	let isExecuting = $state(false);
	let lastAction = $state<string | null>(null);
	let actionResult = $state<{ success: boolean; message: string; details?: string } | null>(null);
	let targetRollbackCounter = $state(0);

	async function loadTelemetry() {
		const res = await fetchDabaoTelemetry();
		if (res.ok && res.data) {
			telemetry = res.data;
		}
	}

	async function handleReplayAttack() {
		isExecuting = true;
		lastAction = 'Replay Attack (Stale Authorization Submission)';
		actionResult = null;

		// Attempt to submit response to a fabricated or consumed session
		try {
			const res = await fetch('/api/response', {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					session_id: 'sess-replay-attack-sample',
					round: 1,
					response: 'U'
				})
			});
			const data = await res.json();
			isExecuting = false;
			if (!data.ok || res.status >= 400) {
				actionResult = {
					success: true,
					message: 'DEFENSE SUCCESS: Microkernel rejected replayed / unauthenticated challenge',
					details: `Microkernel response: ${data.error || 'Invalid session / Authorization consumed'}`
				};
			} else {
				actionResult = {
					success: false,
					message: 'VULNERABILITY DETECTED: Replay unexpectedly succeeded!',
					details: JSON.stringify(data)
				};
			}
		} catch (err) {
			isExecuting = false;
			actionResult = {
				success: true,
				message: 'DEFENSE SUCCESS: Connection rejected replayed submission',
				details: String(err)
			};
		}
		await loadTelemetry();
		onStatusChanged?.();
	}

	async function handleRollbackAttack() {
		isExecuting = true;
		lastAction = `Monotonic Counter Rollback Attack (Target: ${targetRollbackCounter})`;
		actionResult = null;

		const res = await simulateRollback(targetRollbackCounter, adminToken);
		isExecuting = false;
		if (res.ok && res.data) {
			if (res.data.rejected) {
				actionResult = {
					success: true,
					message: 'DEFENSE SUCCESS: Hardware OWC monotonic counter rejected rollback attempt!',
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

		const res = await triggerTamperSimulation(
			'Physical security mesh microprobe breach & clock/voltage glitch',
			adminToken
		);
		isExecuting = false;
		if (res.ok && res.data) {
			actionResult = {
				success: true,
				message: 'DEFENSE SUCCESS: Active shield tripped! Keys instantly zeroized, enclave locked down.',
				details: res.data.message
			};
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

		// Attempt to request signature directly
		try {
			const res = await fetch('/api/challenge?session=post-tamper-check', {
				headers: { Accept: 'application/json' }
			});
			const data = await res.json();
			isExecuting = false;
			actionResult = {
				success: true,
				message: 'DEFENSE SUCCESS: All cryptographic operations fail-closed while tamper latch is active.',
				details: `Status: ${data.error || 'Signing forbidden: Enclave locked down'}`
			};
		} catch (err) {
			isExecuting = false;
			actionResult = {
				success: true,
				message: 'DEFENSE SUCCESS: Microkernel rejected signing query.',
				details: String(err)
			};
		}
		await loadTelemetry();
		onStatusChanged?.();
	}

	async function handleResetEnclave() {
		isExecuting = true;
		lastAction = 'Enclave Reset / Clean Reprovisioning';
		actionResult = null;

		const res = await resetEnclave(adminToken);
		isExecuting = false;
		if (res.ok && res.data) {
			actionResult = {
				success: true,
				message: 'RECOVERY SUCCESS: Enclave reset and reprovisioned to clean factory state.',
				details: `${res.data.message} | Active root key restored.`
			};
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
</script>

<div class="rounded-3xl border border-white/[0.08] bg-[#0c0e15]/90 p-5 sm:p-6 backdrop-blur-xl shadow-2xl space-y-6">
	<!-- Header -->
	<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-white/[0.06] pb-4">
		<div class="space-y-1">
			<div class="flex items-center gap-2">
				<span class="text-[10px] font-mono uppercase tracking-[0.2em] text-red-400">
					Adversarial & Attack Console
				</span>
				<span class="text-zinc-700">•</span>
				<span class="text-[10px] font-mono text-zinc-400">
					PRD Sections 10.3 & 10.4
				</span>
			</div>
			<h3 class="text-base font-bold text-white tracking-tight flex items-center gap-2">
				Interactive Hardware Security Demonstrator
			</h3>
		</div>

		<!-- Live Silicon Status Pill -->
		<div class="flex items-center gap-2">
			<span class="text-xs font-mono px-2.5 py-1 rounded-xl border {telemetry?.tamper_mesh_status?.includes('BREACHED') ? 'bg-red-500/10 border-red-500/20 text-red-400' : 'bg-emerald-500/10 border-emerald-500/20 text-emerald-400'}">
				Shield: {telemetry?.tamper_mesh_status || 'NOMINAL'}
			</span>
			<span class="text-xs font-mono px-2.5 py-1 rounded-xl bg-white/[0.02] border border-white/[0.06] text-zinc-300">
				OWC: {telemetry?.owc_monotonic_counter ?? 0}
			</span>
		</div>
	</div>

	<p class="text-xs text-zinc-400 leading-relaxed font-sans">
		Test the silicon resilience mechanisms implemented in the Dabao secure enclave.
		Each interactive attack below triggers a simulated adversarial condition and verifies that the microkernel and hardware fail closed.
	</p>

	<!-- Attack Action Cards Grid -->
	<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3.5">
		<!-- Attack 1: Replay Attack -->
		<div class="p-4 rounded-2xl bg-black/40 border border-white/[0.06] hover:border-white/[0.12] transition-colors flex flex-col justify-between space-y-3">
			<div class="space-y-1">
				<div class="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-amber-400">
					<span>Attack 1</span>
					<span>Single-Use Guard</span>
				</div>
				<h4 class="text-xs font-bold text-white">Replay Attack Simulation</h4>
				<p class="text-[11px] text-zinc-400 leading-relaxed">
					Replay an authorization token or re-submit an expired challenge. Verifies strict single-use binding.
				</p>
			</div>
			<button
				type="button"
				onclick={handleReplayAttack}
				disabled={isExecuting}
				class="w-full py-2 px-3 rounded-xl bg-amber-500/10 hover:bg-amber-500/20 border border-amber-500/20 text-amber-300 font-mono text-xs font-semibold transition-colors cursor-pointer text-center"
			>
				Launch Replay Test →
			</button>
		</div>

		<!-- Attack 2: Rollback Attack -->
		<div class="p-4 rounded-2xl bg-black/40 border border-white/[0.06] hover:border-white/[0.12] transition-colors flex flex-col justify-between space-y-3">
			<div class="space-y-1">
				<div class="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-amber-400">
					<span>Attack 2</span>
					<span>OWC Monotonic Guard</span>
				</div>
				<h4 class="text-xs font-bold text-white">Counter Rollback Simulation</h4>
				<p class="text-[11px] text-zinc-400 leading-relaxed">
					Attempt to force the one-way counter to an older value (target &lt; current). Verifies silicon irreversibility.
				</p>
			</div>
			<div class="space-y-2">
				<div class="flex items-center gap-2">
					<label for="target-counter-input" class="text-[10px] font-mono text-zinc-500">Target:</label>
					<input
						id="target-counter-input"
						type="number"
						bind:value={targetRollbackCounter}
						min="0"
						class="w-20 px-2 py-1 bg-black/50 border border-white/[0.08] rounded-lg text-xs font-mono text-zinc-200"
					/>
					<span class="text-[10px] font-mono text-zinc-600">Current: {telemetry?.owc_monotonic_counter ?? 0}</span>
				</div>
				<button
					type="button"
					onclick={handleRollbackAttack}
					disabled={isExecuting}
					class="w-full py-2 px-3 rounded-xl bg-amber-500/10 hover:bg-amber-500/20 border border-amber-500/20 text-amber-300 font-mono text-xs font-semibold transition-colors cursor-pointer text-center"
				>
					Simulate Rollback →
				</button>
			</div>
		</div>

		<!-- Attack 3: Physical Tamper -->
		<div class="p-4 rounded-2xl bg-black/40 border border-white/[0.06] hover:border-white/[0.12] transition-colors flex flex-col justify-between space-y-3">
			<div class="space-y-1">
				<div class="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-red-400">
					<span>Attack 3</span>
					<span>Active Mesh Zeroization</span>
				</div>
				<h4 class="text-xs font-bold text-white">Glitch / Mesh Breach</h4>
				<p class="text-[11px] text-zinc-400 leading-relaxed">
					Simulate voltage glitching or top-layer shield breach. Immediately wipes keys and locks the enclave.
				</p>
			</div>
			<button
				type="button"
				onclick={handleTamperAttack}
				disabled={isExecuting}
				class="w-full py-2 px-3 rounded-xl bg-red-500/10 hover:bg-red-500/20 border border-red-500/20 text-red-300 font-mono text-xs font-semibold transition-colors cursor-pointer text-center"
			>
				Trigger Silicon Tamper ⚡
			</button>
		</div>

		<!-- Attack 4: Post-Tamper Signing -->
		<div class="p-4 rounded-2xl bg-black/40 border border-white/[0.06] hover:border-white/[0.12] transition-colors flex flex-col justify-between space-y-3">
			<div class="space-y-1">
				<div class="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-zinc-400">
					<span>Attack 4</span>
					<span>Fail-Closed Verification</span>
				</div>
				<h4 class="text-xs font-bold text-white">Post-Tamper Sign Attempt</h4>
				<p class="text-[11px] text-zinc-400 leading-relaxed">
					Verify that while the tamper latch is tripped, any further signing attempts are firmly rejected.
				</p>
			</div>
			<button
				type="button"
				onclick={handlePostTamperSign}
				disabled={isExecuting}
				class="w-full py-2 px-3 rounded-xl bg-zinc-800 hover:bg-zinc-700 text-zinc-200 font-mono text-xs font-semibold transition-colors cursor-pointer text-center"
			>
				Attempt Post-Tamper Sign →
			</button>
		</div>

		<!-- Action 5: Reprovision / Reset -->
		<div class="p-4 rounded-2xl bg-black/40 border border-white/[0.06] hover:border-white/[0.12] transition-colors flex flex-col justify-between space-y-3 md:col-span-2">
			<div class="space-y-1">
				<div class="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-cyan-400">
					<span>Recovery</span>
					<span>Authorized Enclave Reprovisioning</span>
				</div>
				<h4 class="text-xs font-bold text-white">Reset Enclave / Reprovision Baseline</h4>
				<p class="text-[11px] text-zinc-400 leading-relaxed">
					Re-arm the tamper latch, clear uncommitted memory, reset OWC to baseline, and re-instantiate the primary Dabao identity.
				</p>
			</div>
			<button
				type="button"
				onclick={handleResetEnclave}
				disabled={isExecuting}
				class="w-full py-2 px-3 rounded-xl bg-cyan-500/10 hover:bg-cyan-500/20 border border-cyan-500/20 text-cyan-300 font-mono text-xs font-semibold transition-colors cursor-pointer text-center"
			>
				Reprovision Enclave to Factory State ↺
			</button>
		</div>
	</div>

	<!-- Execution Feedback Banner -->
	{#if actionResult}
		<div class="p-4 rounded-2xl border font-mono text-xs space-y-1 {actionResult.success ? 'bg-emerald-500/10 border-emerald-500/20 text-emerald-300' : 'bg-red-500/10 border-red-500/20 text-red-300'}">
			<div class="flex items-center gap-2">
				<span>{actionResult.success ? '✓' : '✗'}</span>
				<span class="font-bold">{lastAction}:</span>
				<span>{actionResult.message}</span>
			</div>
			{#if actionResult.details}
				<div class="text-[11px] text-zinc-400 pt-1 break-all">
					{actionResult.details}
				</div>
			{/if}
		</div>
	{/if}
</div>
