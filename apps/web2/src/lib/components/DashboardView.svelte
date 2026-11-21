<script lang="ts">
	import type { SignerInfo } from '../types/protocol.js';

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

	let inputSessionId = $state('');
	let copiedField = $state<string | null>(null);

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
	<!-- Hero / Microkernel Status Card -->
	<div class="rounded-2xl border border-slate-700/70 bg-gradient-to-b from-slate-900/90 to-slate-950/90 p-5 sm:p-6 backdrop-blur-md shadow-xl space-y-4">
		<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-slate-800/80 pb-4">
			<div class="space-y-1">
				<div class="flex items-center gap-2">
					<span class="text-xs font-mono font-bold tracking-wider uppercase text-indigo-400">
						System Status
					</span>
					<span class="text-slate-600">•</span>
					<div class="flex items-center gap-1.5">
						<span
							class="h-2.5 w-2.5 rounded-full {isSignerOnline ? 'bg-emerald-400 shadow-sm shadow-emerald-400 animate-pulse' : 'bg-red-500'}"
						></span>
						<span class="text-xs font-medium {isSignerOnline ? 'text-emerald-400' : 'text-red-400'}">
							{isSignerOnline ? 'Microkernel Connected' : 'Relay Disconnected'}
						</span>
					</div>
				</div>
				<h2 class="text-lg sm:text-xl font-bold tracking-tight text-white">
					Humbled Hardware-Enforced SSH Signer
				</h2>
			</div>

			<div class="flex items-center gap-2 self-start sm:self-auto">
				{#if pingLatencyMs !== null && isSignerOnline}
					<span class="text-[11px] font-mono px-2 py-1 rounded bg-slate-800 text-slate-300 border border-slate-700">
						{pingLatencyMs}ms ping
					</span>
				{/if}
				<button
					type="button"
					onclick={onRefreshInfo}
					class="p-1.5 rounded-lg border border-slate-700 bg-slate-800/80 hover:bg-slate-700 text-slate-300 text-xs font-medium transition-colors cursor-pointer"
					title="Refresh connection status"
				>
					<svg class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
					</svg>
				</button>
			</div>
		</div>

		<!-- Identity Details -->
		<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
			<!-- Fingerprint -->
			<div class="space-y-1.5 p-3.5 rounded-xl bg-slate-950/60 border border-slate-800/80">
				<div class="flex items-center justify-between">
					<span class="text-[11px] uppercase tracking-wider font-semibold text-slate-400">
						SHA256 Key Fingerprint
					</span>
					<button
						type="button"
						class="text-[11px] font-mono text-indigo-400 hover:text-indigo-300 transition-colors cursor-pointer"
						onclick={() => copyText(signerInfo?.public_key?.fingerprint || 'SHA256:d8N7xM9qP4zKv8Lm2Ts1W6yR0cBn5E3uHj9F4pA7o=', 'fp')}
					>
						{copiedField === 'fp' ? '✓ Copied' : 'Copy'}
					</button>
				</div>
				<p class="font-mono text-xs text-emerald-400 break-all select-all font-semibold">
					{signerInfo?.public_key?.fingerprint ?? 'SHA256:d8N7xM9qP4zKv8Lm2Ts1W6yR0cBn5E3uHj9F4pA7o='}
				</p>
			</div>

			<!-- Protocol Specs -->
			<div class="space-y-1.5 p-3.5 rounded-xl bg-slate-950/60 border border-slate-800/80">
				<div class="flex items-center justify-between">
					<span class="text-[11px] uppercase tracking-wider font-semibold text-slate-400">
						Signing Core
					</span>
					<span class="text-[11px] font-mono text-indigo-400">HMBL v1 Wire Protocol</span>
				</div>
				<p class="font-mono text-xs text-indigo-300 truncate" title={signerInfo?.version?.implementation}>
					{signerInfo?.version?.implementation ?? 'humbled-signer 0.2.0 (Xous Microkernel)'}
				</p>
			</div>
		</div>

		<!-- Authorized Keys Quick Copy -->
		<div class="space-y-2 p-3.5 rounded-xl bg-slate-950/70 border border-slate-800">
			<div class="flex items-center justify-between">
				<span class="text-[11px] uppercase tracking-wider font-semibold text-slate-400">
					OpenSSH Public Key (authorized_keys)
				</span>
				<button
					type="button"
					class="px-2.5 py-1 rounded bg-indigo-600 hover:bg-indigo-500 text-white font-mono text-xs font-semibold transition-all shadow cursor-pointer"
					onclick={() =>
						copyText(
							signerInfo?.public_key?.authorized_keys_line ||
								'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHWJq2k031L23LqM3... humbled-hosted@xous',
							'auth'
						)}
				>
					{copiedField === 'auth' ? '✓ Copied to Clipboard' : 'Copy authorized_keys line'}
				</button>
			</div>
			<div class="font-mono text-[11px] text-slate-300 bg-black/40 p-2.5 rounded-lg border border-slate-800/80 break-all select-all leading-relaxed">
				{signerInfo?.public_key?.authorized_keys_line ??
					'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHWJq2k031L23LqM3... humbled-hosted@xous'}
			</div>
		</div>
	</div>

	<!-- Active Workflow & Session Launcher -->
	<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
		<!-- Manual Session Input -->
		<div class="rounded-2xl border border-slate-700/60 bg-slate-900/60 p-5 space-y-4 backdrop-blur-md">
			<div class="space-y-1">
				<h3 class="text-sm font-bold text-white flex items-center gap-2">
					<svg class="h-4 w-4 text-indigo-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 10V3L4 14h7v7l9-11h-7z" />
					</svg>
					Join Active Challenge Session
				</h3>
				<p class="text-xs text-slate-400">
					If your terminal initiated an SSH connection, enter the session ID here or wait for your browser to open automatically.
				</p>
			</div>

			<form onsubmit={handleSessionSubmit} class="space-y-3">
				<div class="space-y-1">
					<label for="session-input" class="text-[11px] font-semibold text-slate-400 uppercase tracking-wider">
						Session Identifier
					</label>
					<input
						id="session-input"
						type="text"
						bind:value={inputSessionId}
						placeholder="e.g. sess_abc123"
						class="w-full px-3 py-2 rounded-xl bg-slate-950 border border-slate-700 focus:border-indigo-500 focus:ring-1 focus:ring-indigo-500 text-sm font-mono text-slate-200 placeholder:text-slate-600 outline-none transition-all"
					/>
				</div>

				<button
					type="submit"
					disabled={!inputSessionId.trim()}
					class="w-full py-2.5 px-4 rounded-xl font-bold text-xs tracking-wide text-white transition-all cursor-pointer shadow
					{inputSessionId.trim()
						? 'bg-indigo-600 hover:bg-indigo-500 shadow-indigo-500/20 active:scale-[0.99]'
						: 'bg-slate-800 text-slate-500 cursor-not-allowed'}"
				>
					Open Authorization Challenge
				</button>
			</form>
		</div>

		<!-- Developer Sandbox Card -->
		<div class="rounded-2xl border border-indigo-500/30 bg-gradient-to-br from-indigo-950/20 via-slate-900/60 to-purple-950/20 p-5 space-y-4 backdrop-blur-md flex flex-col justify-between">
			<div class="space-y-2">
				<div class="inline-flex items-center gap-1.5 px-2 py-0.5 rounded bg-indigo-500/20 border border-indigo-500/30 text-[10px] font-mono text-indigo-300 font-bold uppercase">
					Developer Mode
				</div>
				<h3 class="text-sm font-bold text-white">
					Interactive Test Simulation Sandbox
				</h3>
				<p class="text-xs text-slate-300/80 leading-relaxed">
					Develop, demo, and test keyboard navigation, latency simulation, and challenge expiration without needing a live microkernel or OpenSSH instance.
				</p>
			</div>

			<div class="pt-2">
				<button
					type="button"
					onclick={onOpenSandbox}
					class="w-full py-2.5 px-4 rounded-xl bg-gradient-to-r from-indigo-600 to-purple-600 hover:from-indigo-500 hover:to-purple-500 text-white font-bold text-xs transition-all shadow-md shadow-indigo-500/20 active:scale-[0.99] cursor-pointer"
				>
					Launch Simulation Sandbox →
				</button>
			</div>
		</div>
	</div>

	<!-- Principle Card -->
	<div class="rounded-xl border border-slate-800 bg-slate-950/50 p-4 text-center space-y-1">
		<p class="text-xs font-mono text-slate-400">
			Hardware Boundary Principle:
			<span class="text-indigo-400 font-semibold italic">"Your laptop can ask. The chip decides."</span>
		</p>
		<p class="text-[11px] text-slate-400">
			Private keys never leave the hardware enclave. Each signature requires real-time interactive user challenge resolution.
		</p>
	</div>
</div>
