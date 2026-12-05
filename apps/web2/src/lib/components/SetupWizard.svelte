<script lang="ts">
	import { onMount } from 'svelte';
	import type { SetupConfigResponse, DiagnosticsResponse } from '../types/protocol.js';
	import { fetchSetupConfig, fetchDiagnostics } from '../stores/api.js';
	import { deviceStore } from '../stores/device.svelte.js';
	import { relayStore } from '../stores/relay.svelte.js';
	import Icon from './Icon.svelte';

	let activeStep = $state(1);
	let setupConfig = $state<SetupConfigResponse | null>(null);
	let diagnostics = $state<DiagnosticsResponse | null>(null);
	let copiedField = $state<string | null>(null);
	let isRefreshingDiag = $state(false);

	async function loadSetupData() {
		const configRes = await fetchSetupConfig(relayStore.apiBase);
		if (configRes.ok && configRes.data) {
			setupConfig = configRes.data;
		} else {
			setupConfig = null;
		}
		await refreshDiagnostics();
	}

	async function refreshDiagnostics() {
		isRefreshingDiag = true;
		const diagRes = await fetchDiagnostics(relayStore.apiBase);
		isRefreshingDiag = false;
		if (diagRes.ok && diagRes.data) {
			diagnostics = diagRes.data;
		} else {
			diagnostics = null;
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

	let didInit = false;

	onMount(async () => {
		await deviceStore.whenReady();
		didInit = true;
		if (deviceStore.mode === 'local' || Boolean(relayStore.apiBase)) {
			void loadSetupData();
		}
	});

	$effect(() => {
		const endpoint = relayStore.apiBase;
		if (!didInit) return;
		if (endpoint || deviceStore.mode === 'local') {
			void loadSetupData();
		}
	});

	const isWindowsBrowser = $derived(
		typeof navigator !== 'undefined' && /Windows/i.test(navigator.userAgent)
	);
	const defaultAgentPath = $derived(
		setupConfig?.identity_agent ||
			(isWindowsBrowser ? '\\\\.\\pipe\\humbled-ssh-agent' : '/tmp/humbled-ssh-agent.sock')
	);
	const steps = [
		{ num: 1, title: 'Architecture' },
		{ num: 2, title: 'Agent Socket' },
		{ num: 3, title: 'Public Key' },
		{ num: 4, title: 'SSH Config' },
		{ num: 5, title: 'Terminal CLI' },
		{ num: 6, title: 'Authorization' },
		{ num: 7, title: 'Diagnostics' }
	];
</script>

<div class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-xl space-y-6">
	<!-- Header -->
	<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-outline-variant/40 pb-4">
		<div class="space-y-1">
			<div class="flex items-center gap-2">
				<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
					OpenSSH Integration Guide
				</span>
				<span class="text-outline">•</span>
				<span class="text-[11px] font-mono text-on-surface-variant">
					Zero-Wrapper Stock Client
				</span>
			</div>
			<h3 class="text-base sm:text-lg font-bold text-on-surface tracking-tight flex items-center gap-2">
				<Icon name="terminal" class="w-4 h-4 text-primary" />
				<span>Workstation Setup & Health Audit</span>
			</h3>
		</div>

		<!-- Step indicators -->
		<div class="flex items-center gap-1.5 flex-wrap">
			{#each steps as s}
				<button
					type="button"
					onclick={() => { activeStep = s.num; }}
					class="w-7 h-7 rounded-lg text-xs font-mono font-bold transition-colors cursor-pointer {activeStep === s.num ? 'bg-primary-container text-on-primary-container' : activeStep > s.num ? 'bg-surface-container-high text-on-surface border border-outline-variant/60' : 'bg-surface-container-lowest text-on-surface-variant border border-outline-variant/30'}"
					title="Step {s.num}: {s.title}"
				>
					{s.num}
				</button>
			{/each}
		</div>
	</div>

	<!-- Step Content Container -->
	<div class="min-h-56">
		{#if activeStep === 1}
			<div class="space-y-4">
				<div class="space-y-1.5">
					<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Step 1 of 7 — Architecture</span>
					<h4 class="text-sm font-bold text-on-surface">Standard OpenSSH Agent Protocol. Silicon Enforcement.</h4>
					<p class="text-xs text-on-surface-variant leading-relaxed">
						Unlike legacy tokens requiring proprietary wrappers or PKCS#11 drivers, Humbled exposes a standard OpenSSH
						<code class="text-on-surface font-mono">IdentityAgent</code> socket and a lightweight terminal companion (<code class="text-primary font-mono">humbled</code>) that prints single-use 6-digit device codes inline during SSH logins.
					</p>
				</div>

				<div class="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1">
					<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
						<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Native Agent Pipe</span>
						<p class="text-xs text-on-surface-variant">Compatible with stock OpenSSH via Windows Named Pipes or Unix domain sockets.</p>
					</div>
					<div class="p-3.5 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
						<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Hardware Finality</span>
						<p class="text-xs text-on-surface-variant">Host software relays challenge frames, while Dabao microkernel OTP memory verifies every 6-digit device approval.</p>
					</div>
				</div>
			</div>

		{:else if activeStep === 2}
			<div class="space-y-4">
				<div class="space-y-1.5">
					<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Step 2 of 7 — Endpoint Detection</span>
					<h4 class="text-sm font-bold text-on-surface">Active IdentityAgent Socket Path</h4>
					<p class="text-xs text-on-surface-variant leading-relaxed">
						OpenSSH connects to this named socket endpoint to enumerate public keys and initiate hardware signing sessions.
					</p>
				</div>

				<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/60 space-y-2">
					<div class="flex items-center justify-between text-[11px] font-mono text-on-surface-variant">
						<span>Configured IdentityAgent Path</span>
						<button
							type="button"
							class="text-primary hover:underline cursor-pointer"
							onclick={() => copyText(setupConfig?.identity_agent || '', 'ep')}
						>
							{copiedField === 'ep' ? 'Copied' : 'Copy Path'}
						</button>
					</div>
					<div class="font-mono text-xs text-primary break-all select-all">
						{defaultAgentPath}
					</div>
				</div>
			</div>

		{:else if activeStep === 3}
			<div class="space-y-4">
				<div class="space-y-1.5">
					<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Step 3 of 7 — Enclave Public Key</span>
					<h4 class="text-sm font-bold text-on-surface">Install Public Key on Destination Host</h4>
					<p class="text-xs text-on-surface-variant leading-relaxed">
						Append this Ed25519 line to <code class="text-on-surface font-mono">~/.ssh/authorized_keys</code> on your bastion or production servers.
					</p>
				</div>

				<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/60 space-y-2">
					<div class="flex items-center justify-between text-[11px] font-mono text-on-surface-variant">
						<span>authorized_keys entry</span>
						<button
							type="button"
							class="text-primary hover:underline cursor-pointer"
							onclick={() => copyText(setupConfig?.authorized_keys_line || '', 'pk')}
						>
							{copiedField === 'pk' ? 'Copied' : 'Copy Key'}
						</button>
					</div>
					<div class="font-mono text-xs text-primary break-all select-all">
						{setupConfig?.authorized_keys_line || 'Connect a relay to fetch active public key...'}
					</div>
				</div>
			</div>

		{:else if activeStep === 4}
			<div class="space-y-4">
				<div class="space-y-1.5">
					<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Step 4 of 7 — Client Configuration</span>
					<h4 class="text-sm font-bold text-on-surface">Configure ~/.ssh/config Host Block</h4>
					<p class="text-xs text-on-surface-variant leading-relaxed">
						Route target hosts through Humbled automatically with <code class="text-on-surface font-mono">IdentityAgent</code>:
					</p>
				</div>

				<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/60 space-y-2">
					<div class="flex items-center justify-between text-[11px] font-mono text-on-surface-variant">
						<span>~/.ssh/config snippet</span>
						<button
							type="button"
							class="text-primary hover:underline cursor-pointer"
							onclick={() => copyText(setupConfig?.config_snippet || '', 'cfg')}
						>
							{copiedField === 'cfg' ? 'Copied' : 'Copy Snippet'}
						</button>
					</div>
					<pre class="font-mono text-xs text-on-surface whitespace-pre overflow-x-auto select-all">{setupConfig?.config_snippet || 'Host humbled-target\n  IdentityAgent ~/.humbled/agent.sock\n  IdentitiesOnly yes'}</pre>
				</div>
			</div>

		{:else if activeStep === 5}
			<div class="space-y-4">
				<div class="space-y-1.5">
					<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Step 5 of 7 — Terminal Device Code Flow</span>
					<h4 class="text-sm font-bold text-on-surface">Authenticate via Terminal Companion & One-Time PIN</h4>
					<p class="text-xs text-on-surface-variant leading-relaxed">
						Use the <code class="text-primary font-mono">humbled</code> CLI helper or stock <code class="text-on-surface font-mono">ssh</code>. Your terminal displays a single-use 6-digit PIN and direct <code class="text-on-surface font-mono">/oauth/device?code=...</code> verification URL.
					</p>
				</div>

				<div class="space-y-2.5 font-mono text-xs">
					<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
						<p class="text-on-surface-variant"># 1. Enumerate on-chip identity without signing:</p>
						<p class="text-on-surface select-all">ssh-add -l</p>
					</div>
					<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
						<p class="text-on-surface-variant"># 2. Connect via Humbled terminal helper (displays 6-digit device PIN inline):</p>
						<p class="text-primary select-all">humbled ssh user@humbled-target</p>
					</div>
					<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
						<p class="text-on-surface-variant"># 3. Or inspect the active session code at any time:</p>
						<p class="text-on-surface select-all">humbled code</p>
					</div>
				</div>
			</div>

		{:else if activeStep === 6}
			<div class="space-y-4">
				<div class="space-y-1.5">
					<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Step 6 of 7 — Device Authorization</span>
					<h4 class="text-sm font-bold text-on-surface">Zero-Knowledge Visual Verification</h4>
					<p class="text-xs text-on-surface-variant leading-relaxed">
						Opening <code class="text-on-surface font-mono">/oauth/device</code> or entering your 6-digit code atomically claims the active request in hardware memory, then presents a randomized visual challenge matrix.
					</p>
				</div>

				<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-2 text-xs text-on-surface-variant">
					<p>• <strong class="text-on-surface">Strict single-use codes:</strong> Every 6-digit PIN is burned in Dabao one-way memory on first claim and cannot be replayed or reopened.</p>
					<p>• <strong class="text-on-surface">Anti-shoulder-surfing:</strong> You submit directional responses (Up, Down, Left, Right) without typing plaintext credentials into the browser.</p>
					<p>• <strong class="text-on-surface">Payload-bound signature:</strong> Authorization applies solely to the exact SHA-256 SSH session digest requested by the terminal.</p>
				</div>
			</div>

		{:else if activeStep === 7}
			<div class="space-y-4">
				<div class="flex items-center justify-between">
					<div class="space-y-1">
						<span class="text-[11px] font-mono uppercase tracking-wider text-primary">Step 7 of 7 — Health Audit</span>
						<h4 class="text-sm font-bold text-on-surface">Hardware Relay & Bridge Diagnostics</h4>
					</div>
					<button
						type="button"
						onclick={refreshDiagnostics}
						disabled={isRefreshingDiag}
						class="px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-on-surface text-xs font-mono transition-colors cursor-pointer flex items-center gap-1.5"
					>
						<Icon name="refresh" class="w-3.5 h-3.5 {isRefreshingDiag ? 'animate-spin text-primary' : ''}" />
						<span>{isRefreshingDiag ? 'Testing...' : 'Retest'}</span>
					</button>
				</div>

				<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-2.5 pt-1">
					{#if diagnostics?.diagnostics}
						{#each diagnostics.diagnostics as d}
							<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
								<div class="flex items-center justify-between text-xs font-mono">
									<span class="text-on-surface font-semibold">{d.name}</span>
									<span class="px-1.5 py-0.5 rounded text-[10px] font-bold {d.status === 'PASS' ? 'bg-primary-container/15 text-primary border border-primary/40' : d.status === 'WARN' ? 'bg-[var(--color-wasm-bg)] text-[var(--color-wasm)] border border-[var(--color-wasm-border)]' : 'bg-error-container/30 text-error border border-error/40'}">
										{d.status}
									</span>
								</div>
								<div class="text-[11px] text-on-surface-variant leading-tight">
									{d.details}
								</div>
							</div>
						{/each}
					{:else}
						<div class="col-span-full py-6 text-center text-xs font-mono text-on-surface-variant">
							{isRefreshingDiag ? 'Running diagnostic probe suite...' : 'Relay offline or diagnostics unavailable on current endpoint.'}
						</div>
					{/if}
				</div>
			</div>
		{/if}
	</div>

	<!-- Navigation Footer -->
	<div class="flex items-center justify-between pt-4 border-t border-outline-variant/40">
		<button
			type="button"
			disabled={activeStep <= 1}
			onclick={() => { if (activeStep > 1) activeStep -= 1; }}
			class="px-4 py-2 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high disabled:opacity-35 text-xs font-mono text-on-surface transition-colors cursor-pointer"
		>
			← Previous
		</button>

		<div class="text-xs font-mono text-on-surface-variant tabular-nums">
			Step {activeStep} of 7 • {steps[activeStep - 1].title}
		</div>

		<button
			type="button"
			disabled={activeStep >= 7}
			onclick={() => { if (activeStep < 7) activeStep += 1; }}
			class="px-4 py-2 rounded-lg bg-primary-container hover:bg-primary disabled:opacity-35 text-on-primary-container font-semibold text-xs font-mono transition-colors cursor-pointer"
		>
			Next →
		</button>
	</div>
</div>
