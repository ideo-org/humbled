<script lang="ts">
	import { onMount } from 'svelte';
	import type { SetupConfigResponse, DiagnosticsResponse } from '../types/protocol.js';
	import { fetchSetupConfig, fetchDiagnostics } from '../stores/api.js';

	let activeStep = $state(1);
	let setupConfig = $state<SetupConfigResponse | null>(null);
	let diagnostics = $state<DiagnosticsResponse | null>(null);
	let copiedField = $state<string | null>(null);
	let isRefreshingDiag = $state(false);

	async function loadSetupData() {
		const configRes = await fetchSetupConfig();
		if (configRes.ok && configRes.data) {
			setupConfig = configRes.data;
		}
		await refreshDiagnostics();
	}

	async function refreshDiagnostics() {
		isRefreshingDiag = true;
		const diagRes = await fetchDiagnostics();
		isRefreshingDiag = false;
		if (diagRes.ok && diagRes.data) {
			diagnostics = diagRes.data;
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

	onMount(() => {
		loadSetupData();
	});

	const steps = [
		{ num: 1, title: 'Zero Wrapper' },
		{ num: 2, title: 'Endpoint' },
		{ num: 3, title: 'Public Key' },
		{ num: 4, title: 'SSH Config' },
		{ num: 5, title: 'Test Command' },
		{ num: 6, title: 'Visual 1P' },
		{ num: 7, title: 'Diagnostics' }
	];
</script>

<div class="rounded-3xl border border-white/[0.08] bg-[#0c0e15]/90 p-5 sm:p-6 backdrop-blur-xl shadow-2xl space-y-6">
	<!-- Header -->
	<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-white/[0.06] pb-4">
		<div class="space-y-1">
			<div class="flex items-center gap-2">
				<span class="text-[10px] font-mono uppercase tracking-[0.2em] text-cyan-400">
					Setup & Diagnostics Wizard
				</span>
				<span class="text-zinc-700">•</span>
				<span class="text-[10px] font-mono text-emerald-400">
					Zero Wrapper Stock OpenSSH
				</span>
			</div>
			<h3 class="text-base font-bold text-white tracking-tight">
				Guided OpenSSH Integration & Health Audit
			</h3>
		</div>

		<!-- Step indicators -->
		<div class="flex items-center gap-1.5 flex-wrap">
			{#each steps as s}
				<button
					type="button"
					onclick={() => { activeStep = s.num; }}
					class="w-7 h-7 rounded-lg text-xs font-mono font-bold transition-all cursor-pointer {activeStep === s.num ? 'bg-cyan-500 text-black shadow-md shadow-cyan-500/20' : activeStep > s.num ? 'bg-white/[0.08] text-white' : 'bg-white/[0.02] text-zinc-600'}"
				>
					{s.num}
				</button>
			{/each}
		</div>
	</div>

	<!-- Step Content Container -->
	<div class="min-h-56">
		{#if activeStep === 1}
			<!-- Step 1: Zero-Wrapper Architecture -->
			<div class="space-y-4">
				<div class="space-y-1.5">
					<span class="text-[10px] font-mono uppercase tracking-wider text-cyan-400">Step 1 of 7: Principle</span>
					<h4 class="text-sm font-bold text-white">Ordinary SSH. Visible Hardware Security.</h4>
					<p class="text-xs text-zinc-400 leading-relaxed">
						Unlike legacy hardware tokens that require custom client binaries, wrapper scripts, or PKCS#11 shim libraries,
						Humbled integrates directly with your existing, unmodified stock OpenSSH client (<code class="text-zinc-200">ssh.exe</code> or <code class="text-zinc-200">ssh</code>).
					</p>
				</div>

				<div class="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-2">
					<div class="p-3.5 rounded-2xl bg-black/40 border border-white/[0.06] space-y-1">
						<span class="text-[10px] font-mono uppercase tracking-wider text-emerald-400">✓ Native Compatibility</span>
						<p class="text-xs text-zinc-300">Communicates over standard OpenSSH agent protocol using Windows Named Pipes or Unix domain sockets.</p>
					</div>
					<div class="p-3.5 rounded-2xl bg-black/40 border border-white/[0.06] space-y-1">
						<span class="text-[10px] font-mono uppercase tracking-wider text-indigo-400">✓ Authoritative Security</span>
						<p class="text-xs text-zinc-300">The local agent coordinates and translates, but the Dabao microkernel alone decides whether signing is authorized.</p>
					</div>
				</div>
			</div>

		{:else if activeStep === 2}
			<!-- Step 2: Agent Endpoint -->
			<div class="space-y-4">
				<div class="space-y-1.5">
					<span class="text-[10px] font-mono uppercase tracking-wider text-cyan-400">Step 2 of 7: Endpoint Detection</span>
					<h4 class="text-sm font-bold text-white">Active IdentityAgent Endpoint</h4>
					<p class="text-xs text-zinc-400 leading-relaxed">
						The OpenSSH client connects to the named socket endpoint below to enumerate identities and request signatures.
					</p>
				</div>

				<div class="p-4 rounded-2xl bg-black/50 border border-white/[0.08] space-y-2">
					<div class="flex items-center justify-between text-[11px] font-mono text-zinc-400">
						<span>Configured IdentityAgent Path</span>
						<button
							type="button"
							class="text-cyan-400 hover:text-cyan-300 cursor-pointer"
							onclick={() => copyText(setupConfig?.identity_agent || '', 'ep')}
						>
							{copiedField === 'ep' ? '✓ Copied' : 'Copy Path'}
						</button>
					</div>
					<div class="font-mono text-xs text-amber-300 break-all select-all">
						{setupConfig?.identity_agent || '\\\\.\\pipe\\humbled-ssh-agent'}
					</div>
				</div>
			</div>

		{:else if activeStep === 3}
			<!-- Step 3: Public Key Export -->
			<div class="space-y-4">
				<div class="space-y-1.5">
					<span class="text-[10px] font-mono uppercase tracking-wider text-cyan-400">Step 3 of 7: Enclave Public Key</span>
					<h4 class="text-sm font-bold text-white">Install Public Key on Target Host</h4>
					<p class="text-xs text-zinc-400 leading-relaxed">
						Append this line to <code class="text-zinc-200">~/.ssh/authorized_keys</code> on your remote server. The private key remains locked in the Dabao silicon enclave.
					</p>
				</div>

				<div class="p-4 rounded-2xl bg-black/50 border border-white/[0.08] space-y-2">
					<div class="flex items-center justify-between text-[11px] font-mono text-zinc-400">
						<span>authorized_keys line</span>
						<button
							type="button"
							class="text-cyan-400 hover:text-cyan-300 cursor-pointer"
							onclick={() => copyText(setupConfig?.authorized_keys_line || '', 'pk')}
						>
							{copiedField === 'pk' ? '✓ Copied' : 'Copy Key'}
						</button>
					</div>
					<div class="font-mono text-xs text-emerald-400 break-all select-all">
						{setupConfig?.authorized_keys_line || 'Loading on-chip public key...'}
					</div>
				</div>
			</div>

		{:else if activeStep === 4}
			<!-- Step 4: OpenSSH Config Block -->
			<div class="space-y-4">
				<div class="space-y-1.5">
					<span class="text-[10px] font-mono uppercase tracking-wider text-cyan-400">Step 4 of 7: Client Configuration</span>
					<h4 class="text-sm font-bold text-white">Add Host Block to ~/.ssh/config</h4>
					<p class="text-xs text-zinc-400 leading-relaxed">
						With this configuration in place, typing <code class="text-zinc-200">ssh humbled-target</code> will automatically route through the Dabao hardware agent!
					</p>
				</div>

				<div class="p-4 rounded-2xl bg-black/50 border border-white/[0.08] space-y-2">
					<div class="flex items-center justify-between text-[11px] font-mono text-zinc-400">
						<span>~/.ssh/config snippet</span>
						<button
							type="button"
							class="text-cyan-400 hover:text-cyan-300 cursor-pointer"
							onclick={() => copyText(setupConfig?.config_snippet || '', 'cfg')}
						>
							{copiedField === 'cfg' ? '✓ Copied' : 'Copy Snippet'}
						</button>
					</div>
					<pre class="font-mono text-xs text-zinc-200 whitespace-pre overflow-x-auto select-all">{setupConfig?.config_snippet || ''}</pre>
				</div>
			</div>

		{:else if activeStep === 5}
			<!-- Step 5: Test Command -->
			<div class="space-y-4">
				<div class="space-y-1.5">
					<span class="text-[10px] font-mono uppercase tracking-wider text-cyan-400">Step 5 of 7: Terminal Verification</span>
					<h4 class="text-sm font-bold text-white">Verify Agent & Connect</h4>
					<p class="text-xs text-zinc-400 leading-relaxed">
						Query the active identity directly using stock OpenSSH utilities:
					</p>
				</div>

				<div class="space-y-2 font-mono text-xs">
					<div class="p-3 rounded-xl bg-black/60 border border-white/[0.06] text-zinc-300">
						<p class="text-zinc-500"># 1. Enumerate on-chip identity without signing:</p>
						<p class="text-cyan-300">ssh-add.exe -l</p>
					</div>
					<div class="p-3 rounded-xl bg-black/60 border border-white/[0.06] text-zinc-300">
						<p class="text-zinc-500"># 2. Authenticate to server with hardware visual challenge:</p>
						<p class="text-amber-300">ssh -F ~/.ssh/config humbled-target</p>
					</div>
				</div>
			</div>

		{:else if activeStep === 6}
			<!-- Step 6: Visual 1P Flow -->
			<div class="space-y-4">
				<div class="space-y-1.5">
					<span class="text-[10px] font-mono uppercase tracking-wider text-cyan-400">Step 6 of 7: Challenge Mechanism</span>
					<h4 class="text-sm font-bold text-white">Zero-Knowledge Visual Password Verification</h4>
					<p class="text-xs text-zinc-400 leading-relaxed">
						When the SSH server requests authentication, this console pops up a randomized color matrix.
						You simply input the direction matching your password character for each challenge round.
					</p>
				</div>

				<div class="p-3.5 rounded-2xl bg-black/40 border border-white/[0.06] space-y-2 text-xs font-sans text-zinc-300">
					<p>• <strong>Cyclic rounds:</strong> Shorter passwords cyclically index through character rounds without ever leaking password length.</p>
					<p>• <strong>Anti-shoulder-surfing:</strong> Onlookers see only color directions (Up, Down, Left, Right), not your secret credentials.</p>
					<p>• <strong>Strict single-use:</strong> Every authorization is tied to the exact SHA-256 digest of the SSH session payload.</p>
				</div>
			</div>

		{:else if activeStep === 7}
			<!-- Step 7: Live Diagnostics -->
			<div class="space-y-4">
				<div class="flex items-center justify-between">
					<div class="space-y-1">
						<span class="text-[10px] font-mono uppercase tracking-wider text-cyan-400">Step 7 of 7: Diagnostic Health Audit</span>
						<h4 class="text-sm font-bold text-white">6-Point Hardware Security Verification</h4>
					</div>
					<button
						type="button"
						onclick={refreshDiagnostics}
						disabled={isRefreshingDiag}
						class="px-2.5 py-1 rounded-xl border border-white/[0.08] bg-white/[0.02] hover:bg-white/[0.08] text-zinc-300 text-xs font-mono transition-colors cursor-pointer"
					>
						{isRefreshingDiag ? 'Testing...' : 'Retest ⟳'}
					</button>
				</div>

				<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-2.5 pt-1">
					{#if diagnostics?.diagnostics}
						{#each diagnostics.diagnostics as d}
							<div class="p-3 rounded-2xl bg-black/40 border border-white/[0.06] space-y-1">
								<div class="flex items-center justify-between text-xs font-mono">
									<span class="text-white font-semibold">{d.name}</span>
									<span class="px-1.5 py-0.5 rounded text-[10px] font-bold {d.status === 'PASS' ? 'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20' : d.status === 'WARN' ? 'bg-amber-500/10 text-amber-400 border border-amber-500/20' : 'bg-red-500/10 text-red-400 border border-red-500/20'}">
										{d.status}
									</span>
								</div>
								<div class="text-[11px] text-zinc-400 font-sans leading-tight">
									{d.details}
								</div>
							</div>
						{/each}
					{:else}
						<div class="col-span-full py-6 text-center text-xs font-mono text-zinc-500">
							Running diagnostic probe suite...
						</div>
					{/if}
				</div>
			</div>
		{/if}
	</div>

	<!-- Navigation Footer -->
	<div class="flex items-center justify-between pt-4 border-t border-white/[0.06]">
		<button
			type="button"
			disabled={activeStep <= 1}
			onclick={() => { if (activeStep > 1) activeStep -= 1; }}
			class="px-4 py-2 rounded-xl border border-white/[0.08] bg-white/[0.02] hover:bg-white/[0.08] disabled:opacity-30 text-xs font-mono text-zinc-300 transition-colors cursor-pointer"
		>
			← Previous
		</button>

		<div class="text-xs font-mono text-zinc-500">
			Step {activeStep} of 7: {steps[activeStep - 1].title}
		</div>

		<button
			type="button"
			disabled={activeStep >= 7}
			onclick={() => { if (activeStep < 7) activeStep += 1; }}
			class="px-4 py-2 rounded-xl bg-cyan-500 hover:bg-cyan-400 text-black font-semibold text-xs font-mono transition-colors cursor-pointer"
		>
			Next →
		</button>
	</div>
</div>
