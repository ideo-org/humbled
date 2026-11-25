<script lang="ts">
	import type { SignerInfo } from '../types/protocol.js';
	import { startAdminSession } from '../stores/api.js';
	import SSHKeyManager from './SSHKeyManager.svelte';
	import DabaoTelemetryCard from './DabaoTelemetryCard.svelte';
	import CorrelatedEventTimeline from './CorrelatedEventTimeline.svelte';
	import SetupWizard from './SetupWizard.svelte';
	import AttackConsole from './AttackConsole.svelte';
	import logo from '../assets/logo.png';

	interface Props {
		signerInfo: SignerInfo | null;
		isSignerOnline: boolean;
		pingLatencyMs: number | null;
		onOpenSession: (sessionId: string) => void;
		onOpenSandbox: () => void;
		onRefreshInfo: () => void;
	}

	let {
		signerInfo,
		isSignerOnline,
		pingLatencyMs,
		onOpenSession,
		onOpenSandbox,
		onRefreshInfo
	}: Props = $props();

	let activeTab = $state<'hardware' | 'setup' | 'attack' | 'timeline'>('hardware');
	let inputSessionId = $state('');
	let copiedField = $state<string | null>(null);
	let isStartingAdmin = $state(false);
	let adminError = $state<string | null>(null);

	async function handleBeginAdminSession() {
		isStartingAdmin = true;
		adminError = null;
		const res = await startAdminSession(900);
		isStartingAdmin = false;
		if (res.ok && res.data?.session_id) {
			onOpenSession(res.data.session_id);
		} else {
			adminError = res.error || 'Failed to start admin session';
		}
	}

	function copyText(text: string, field: string) {
		if (!text) return;
		navigator.clipboard.writeText(text);
		copiedField = field;
		setTimeout(() => {
			if (copiedField === field) copiedField = null;
		}, 1800);
	}

	function handleSessionSubmit(e: SubmitEvent) {
		e.preventDefault();
		if (inputSessionId.trim()) {
			onOpenSession(inputSessionId.trim());
		}
	}
</script>

<div class="space-y-6">
	<!-- Tab Bar Navigation -->
	<div class="flex items-center gap-2 p-1.5 rounded-2xl bg-black/40 border border-white/[0.08] backdrop-blur-xl overflow-x-auto">
		<button
			type="button"
			onclick={() => { activeTab = 'hardware'; }}
			class="px-4 py-2 rounded-xl text-xs font-mono font-semibold transition-all cursor-pointer whitespace-nowrap {activeTab === 'hardware' ? 'bg-cyan-500 text-black shadow-lg shadow-cyan-500/20' : 'text-zinc-400 hover:text-white'}"
		>
			Silicon Security & Keystore
		</button>
		<button
			type="button"
			onclick={() => { activeTab = 'setup'; }}
			class="px-4 py-2 rounded-xl text-xs font-mono font-semibold transition-all cursor-pointer whitespace-nowrap {activeTab === 'setup' ? 'bg-cyan-500 text-black shadow-lg shadow-cyan-500/20' : 'text-zinc-400 hover:text-white'}"
		>
			Setup & SSH Config (Zero-Wrapper)
		</button>
		<button
			type="button"
			onclick={() => { activeTab = 'attack'; }}
			class="px-4 py-2 rounded-xl text-xs font-mono font-semibold transition-all cursor-pointer whitespace-nowrap {activeTab === 'attack' ? 'bg-red-500 text-white shadow-lg shadow-red-500/20' : 'text-zinc-400 hover:text-white'}"
		>
			Adversarial & Attack Console
		</button>
		<button
			type="button"
			onclick={() => { activeTab = 'timeline'; }}
			class="px-4 py-2 rounded-xl text-xs font-mono font-semibold transition-all cursor-pointer whitespace-nowrap {activeTab === 'timeline' ? 'bg-indigo-500 text-white shadow-lg shadow-indigo-500/20' : 'text-zinc-400 hover:text-white'}"
		>
			Correlated Event Timeline
		</button>
	</div>

	{#if activeTab === 'setup'}
		<SetupWizard />
	{:else if activeTab === 'attack'}
		<AttackConsole onStatusChanged={onRefreshInfo} />
	{:else if activeTab === 'timeline'}
		<CorrelatedEventTimeline />
	{:else}
		<!-- Hero / Microkernel Status Card -->
		<div class="rounded-3xl border border-white/[0.08] bg-gradient-to-b from-[#0e1017]/90 to-[#08090d]/95 p-6 sm:p-7 backdrop-blur-2xl shadow-2xl space-y-4">
			<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-white/[0.06] pb-5">
				<div class="flex items-center gap-3.5">
					<div class="h-11 w-11 rounded-2xl bg-white/[0.03] border border-white/10 p-1 shadow-xl flex items-center justify-center shrink-0">
						<img src={logo} alt="Humbled Emblem" class="h-full w-full object-contain filter brightness-110 drop-shadow-[0_0_8px_rgba(255,255,255,0.2)]" />
					</div>
					<div class="space-y-1">
						<div class="flex items-center gap-2">
							<span class="text-[10px] font-mono uppercase tracking-[0.2em] text-zinc-400">
								Hardware Enclave Status
							</span>
							<span class="text-zinc-700">•</span>
							<div class="flex items-center gap-1.5">
								<span
									class="h-2 w-2 rounded-full {isSignerOnline ? 'bg-emerald-400 shadow-sm shadow-emerald-400 animate-pulse' : 'bg-red-500'}"
								></span>
								<span class="text-xs font-mono {isSignerOnline ? 'text-emerald-400' : 'text-red-400'}">
									{isSignerOnline ? 'Connected (Online)' : 'Relay Disconnected'}
								</span>
							</div>
						</div>
						<h2 class="text-lg sm:text-xl font-bold tracking-tight text-white">
							Humbled Hardware-Enforced SSH Signer
						</h2>
					</div>
				</div>

				<div class="flex items-center gap-2 self-start sm:self-auto font-mono text-xs">
					{#if pingLatencyMs !== null && isSignerOnline}
						<span class="text-[10px] px-2 py-1 rounded-lg bg-white/[0.04] text-zinc-300 border border-white/[0.06]">
							{pingLatencyMs}ms ping
						</span>
					{/if}
					<button
						type="button"
						onclick={onRefreshInfo}
						class="p-2 rounded-xl border border-white/[0.08] bg-white/[0.02] hover:bg-white/[0.08] text-zinc-300 transition-colors cursor-pointer"
						title="Refresh connection status"
					>
						<svg class="h-3.5 w-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
							<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
						</svg>
					</button>
				</div>
			</div>

			<p class="text-xs text-zinc-400 leading-relaxed font-sans">
				Your SSH private key resides inside an isolated, hardware-enforced microkernel memory boundary.
				Every authentication attempt presents an interactive visual 1P challenge that must be verified before an Ed25519 signature is issued.
			</p>

			<!-- Active Key & Implementation Specs -->
			{#if signerInfo?.public_key}
				<div class="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1">
					<div class="p-3.5 rounded-2xl bg-black/40 border border-white/[0.06] space-y-1">
						<div class="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-zinc-400">
							<span>Public Key Fingerprint</span>
							<button
								type="button"
								class="text-zinc-500 hover:text-white transition-colors cursor-pointer"
								onclick={() => copyText(signerInfo?.public_key?.fingerprint || '', 'fp')}
							>
								{copiedField === 'fp' ? '✓ Copied' : 'Copy'}
							</button>
						</div>
						<div class="font-mono text-xs text-emerald-400 truncate">
							{signerInfo.public_key.fingerprint}
						</div>
					</div>

					<div class="p-3.5 rounded-2xl bg-black/40 border border-white/[0.06] space-y-1">
						<div class="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-zinc-400">
							<span>OpenSSH Authorized Keys</span>
							<button
								type="button"
								class="text-zinc-500 hover:text-white transition-colors cursor-pointer"
								onclick={() => copyText(signerInfo?.public_key?.authorized_keys_line || '', 'line')}
							>
								{copiedField === 'line' ? '✓ Copied' : 'Copy'}
							</button>
						</div>
						<div class="font-mono text-xs text-zinc-300 truncate">
							{signerInfo.public_key.authorized_keys_line}
						</div>
					</div>
				</div>
			{/if}
		</div>

		<!-- Dabao Silicon Hardware Security Telemetry Card -->
		<DabaoTelemetryCard onStatusChanged={onRefreshInfo} />

		<!-- Direct Session Jump & Simulation Sandbox Row -->
		<div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
			<!-- Manual Session Form -->
			<div class="rounded-3xl border border-white/[0.08] bg-[#0c0e15]/80 p-5 backdrop-blur-xl shadow-xl space-y-3">
				<span class="text-[10px] font-mono uppercase tracking-[0.2em] text-zinc-400">
					Inspect Live Session
				</span>
				<p class="text-xs text-zinc-400">
					Manually attach to an existing session identifier registered on loopback.
				</p>
				<form onsubmit={handleSessionSubmit} class="flex items-center gap-2 pt-1">
					<input
						type="text"
						bind:value={inputSessionId}
						placeholder="sess_..."
						class="flex-1 px-3.5 py-2 bg-black/50 border border-white/[0.08] rounded-xl text-xs font-mono text-zinc-200 placeholder:text-zinc-600 focus:outline-none focus:border-white/20"
					/>
					<button
						type="submit"
						class="px-4 py-2 rounded-xl bg-white text-black font-semibold text-xs hover:bg-zinc-200 transition-colors cursor-pointer"
					>
						Open →
					</button>
				</form>
			</div>

			<!-- Sandbox Card -->
			<div class="rounded-3xl border border-white/[0.08] bg-[#0c0e15]/80 p-5 backdrop-blur-xl shadow-xl space-y-3 flex flex-col justify-between">
				<div class="space-y-1.5">
					<div class="flex items-center justify-between">
						<span class="text-[10px] font-mono uppercase tracking-[0.2em] text-zinc-400">
							Developer Simulation
						</span>
						<span class="h-1.5 w-1.5 rounded-full bg-emerald-400"></span>
					</div>
					<p class="text-xs text-zinc-400">
						Test challenge workflows, wrong-answer rejections, timeout expirations, and all 5 view layouts in offline mock mode.
					</p>
				</div>
				<button
					type="button"
					onclick={onOpenSandbox}
					class="w-full py-2.5 px-4 rounded-xl border border-white/[0.1] bg-white/[0.04] hover:bg-white/[0.08] text-white font-mono text-xs font-semibold transition-all cursor-pointer text-center"
				>
					Launch Developer Sandbox →
				</button>
			</div>

			<!-- Admin Session Card (PRD v0.5) -->
			<div class="rounded-3xl border border-white/[0.08] bg-[#0c0e15]/80 p-5 backdrop-blur-xl shadow-xl space-y-3 flex flex-col justify-between sm:col-span-2">
				<div class="space-y-1.5">
					<div class="flex items-center justify-between">
						<div class="flex items-center gap-2">
							<span class="text-[10px] font-mono uppercase tracking-[0.2em] text-zinc-400">
								Administrative Access (PRD v0.5)
							</span>
							<span class="text-[9px] font-mono px-1.5 py-0.5 rounded bg-indigo-500/10 text-indigo-400 border border-indigo-500/20">
								Bounded 900s Session
							</span>
						</div>
						<span class="text-[10px] font-mono text-zinc-500">Purpose: AdminAccess</span>
					</div>
					<p class="text-xs text-zinc-400 leading-relaxed">
						Single unified owner authentication mechanism protects both SSH signing and administrative sessions.
						Admin sessions are strictly isolated from SSH signing: an admin session cannot authorize an SSH signature, and vice versa.
					</p>
					{#if adminError}
						<p class="text-xs font-mono text-red-400">{adminError}</p>
					{/if}
				</div>
				<div class="flex flex-col sm:flex-row gap-2 pt-1">
					<button
						type="button"
						onclick={handleBeginAdminSession}
						disabled={isStartingAdmin || !isSignerOnline}
						class="py-2.5 px-4 rounded-xl bg-gradient-to-r from-indigo-500 to-cyan-500 hover:from-indigo-400 hover:to-cyan-400 disabled:opacity-50 text-white font-mono text-xs font-semibold transition-all cursor-pointer text-center"
					>
						{isStartingAdmin ? 'Initiating Admin Session...' : 'Authenticate Admin Session →'}
					</button>
				</div>
			</div>
		</div>

		<!-- SSH Key Manager (Admin Panel Multi-Key On-Chip Keystore) -->
		<SSHKeyManager {isSignerOnline} onKeyChanged={onRefreshInfo} />

		<!-- Minimalist Terminal Quickstart Guide -->
		<div class="rounded-3xl border border-white/[0.08] bg-black/40 p-5 backdrop-blur-md space-y-2.5">
			<span class="text-[10px] font-mono uppercase tracking-[0.2em] text-zinc-400">
				Terminal Invocation Guide
			</span>
			<div class="p-3 rounded-xl bg-black/60 border border-white/[0.06] font-mono text-xs text-zinc-300 space-y-1">
				<p class="text-zinc-600"># Start background services and trigger an SSH challenge</p>
				<p><span class="text-emerald-400">$env:SSH_AUTH_SOCK</span> = <span class="text-amber-300">"\\.\pipe\humbled-ssh-agent"</span></p>
				<p>ssh user@target-host</p>
			</div>
		</div>
	{/if}
</div>
