<script lang="ts">
	import type { SessionStatus } from '../types/protocol.js';

	interface Props {
		sessionId: string;
		fingerprint: string;
		digest: string;
		remainingSeconds: number;
		urgency: 'normal' | 'warning' | 'critical';
		round?: number;
		status?: SessionStatus;
	}

	let {
		sessionId,
		fingerprint,
		digest,
		remainingSeconds,
		urgency,
		round = 1,
		status = 'Challenging'
	}: Props = $props();

	let copiedField = $state<string | null>(null);

	function copyToClipboard(text: string, fieldName: string) {
		if (!text) return;
		navigator.clipboard.writeText(text);
		copiedField = fieldName;
		setTimeout(() => {
			if (copiedField === fieldName) {
				copiedField = null;
			}
		}, 1500);
	}
</script>

<div class="rounded-xl border border-slate-700/60 bg-slate-900/70 p-4 backdrop-blur-md shadow-lg space-y-3.5">
	<!-- Top Metadata Grid -->
	<div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
		<!-- Session ID -->
		<div class="space-y-1">
			<div class="flex items-center justify-between">
				<span class="text-[11px] uppercase tracking-wider font-semibold text-slate-400">
					Session ID
				</span>
				{#if sessionId}
					<button
						type="button"
						class="text-[11px] font-mono text-indigo-400 hover:text-indigo-300 transition-colors cursor-pointer"
						onclick={() => copyToClipboard(sessionId, 'session')}
					>
						{copiedField === 'session' ? '✓ Copied' : 'Copy'}
					</button>
				{/if}
			</div>
			<div
				class="font-mono text-xs text-sky-400 bg-slate-950/60 px-2.5 py-1.5 rounded-lg border border-slate-800/80 truncate flex items-center justify-between"
				title={sessionId}
			>
				<span>{sessionId || 'Waiting for session...'}</span>
				<span class="text-[10px] text-slate-400 font-sans px-1 rounded bg-slate-800">
					Round {round}
				</span>
			</div>
		</div>

		<!-- Key Fingerprint -->
		<div class="space-y-1">
			<div class="flex items-center justify-between">
				<span class="text-[11px] uppercase tracking-wider font-semibold text-slate-400">
					Key Fingerprint (Ed25519)
				</span>
				{#if fingerprint}
					<button
						type="button"
						class="text-[11px] font-mono text-indigo-400 hover:text-indigo-300 transition-colors cursor-pointer"
						onclick={() => copyToClipboard(fingerprint, 'fingerprint')}
					>
						{copiedField === 'fingerprint' ? '✓ Copied' : 'Copy'}
					</button>
				{/if}
			</div>
			<div
				class="font-mono text-xs text-emerald-400 bg-slate-950/60 px-2.5 py-1.5 rounded-lg border border-slate-800/80 truncate"
				title={fingerprint}
			>
				{fingerprint || 'Resolving hardware key...'}
			</div>
		</div>
	</div>

	<!-- Challenge Payload Digest SHA-256 -->
	<div class="space-y-1">
		<div class="flex items-center justify-between">
			<span class="text-[11px] uppercase tracking-wider font-semibold text-slate-400">
				Challenge Payload Digest (SHA256)
			</span>
			{#if digest}
				<button
					type="button"
					class="text-[11px] font-mono text-indigo-400 hover:text-indigo-300 transition-colors cursor-pointer"
					onclick={() => copyToClipboard(digest, 'digest')}
				>
					{copiedField === 'digest' ? '✓ Copied' : 'Copy'}
				</button>
			{/if}
		</div>
		<div
			class="font-mono text-[11px] text-slate-300 bg-slate-950/80 px-2.5 py-2 rounded-lg border border-slate-800 break-all leading-relaxed select-all"
		>
			{digest || 'No challenge payload loaded'}
		</div>
	</div>

	<!-- Countdown Timer / Status Box -->
	{#if status === 'Authorized'}
		<div class="flex items-center justify-between px-3.5 py-2.5 rounded-lg border border-emerald-500/40 bg-emerald-950/30 text-emerald-300">
			<div class="flex items-center gap-2">
				<span class="h-2 w-2 rounded-full bg-emerald-400"></span>
				<span class="text-xs font-semibold">Session Status</span>
				<span class="text-[11px] font-mono text-emerald-400/90">(Cryptographic Signature Released)</span>
			</div>
			<span class="font-mono font-bold text-sm bg-emerald-500/20 px-2.5 py-0.5 rounded border border-emerald-500/40 text-emerald-200">
				AUTHORIZED
			</span>
		</div>
	{:else if status === 'Failed'}
		<div class="flex items-center justify-between px-3.5 py-2.5 rounded-lg border border-red-500/40 bg-red-950/30 text-red-300">
			<div class="flex items-center gap-2">
				<span class="h-2 w-2 rounded-full bg-red-500"></span>
				<span class="text-xs font-semibold">Session Status</span>
				<span class="text-[11px] font-mono text-red-400/90">(Signature Refused by Enclave)</span>
			</div>
			<span class="font-mono font-bold text-sm bg-red-500/20 px-2.5 py-0.5 rounded border border-red-500/40 text-red-200">
				REFUSED
			</span>
		</div>
	{:else if status === 'Expired'}
		<div class="flex items-center justify-between px-3.5 py-2.5 rounded-lg border border-amber-500/40 bg-amber-950/30 text-amber-300">
			<div class="flex items-center gap-2">
				<span class="h-2 w-2 rounded-full bg-amber-500"></span>
				<span class="text-xs font-semibold">Session Status</span>
				<span class="text-[11px] font-mono text-amber-400/90">(Time Window Elapsed)</span>
			</div>
			<span class="font-mono font-bold text-sm bg-amber-500/20 px-2.5 py-0.5 rounded border border-amber-500/40 text-amber-200">
				EXPIRED (0s)
			</span>
		</div>
	{:else if status === 'Cancelled'}
		<div class="flex items-center justify-between px-3.5 py-2.5 rounded-lg border border-slate-700 bg-slate-950/60 text-slate-300">
			<div class="flex items-center gap-2">
				<span class="h-2 w-2 rounded-full bg-slate-500"></span>
				<span class="text-xs font-semibold">Session Status</span>
				<span class="text-[11px] font-mono text-slate-400">(User Aborted Request)</span>
			</div>
			<span class="font-mono font-bold text-sm bg-slate-800 px-2.5 py-0.5 rounded border border-slate-700 text-slate-300">
				CANCELLED
			</span>
		</div>
	{:else}
		<div
			class="flex items-center justify-between px-3.5 py-2.5 rounded-lg border transition-all duration-300
			{urgency === 'critical'
				? 'bg-red-950/30 border-red-500/60 shadow-lg shadow-red-500/20'
				: urgency === 'warning'
					? 'bg-amber-950/30 border-amber-500/50 shadow-md shadow-amber-500/10'
					: 'bg-slate-950/50 border-slate-800'}"
		>
			<div class="flex items-center gap-2">
				<span
					class="h-2 w-2 rounded-full
					{urgency === 'critical'
						? 'bg-red-500 animate-ping'
						: urgency === 'warning'
							? 'bg-amber-400'
							: 'bg-cyan-400'}"
				></span>
				<span class="text-xs font-semibold text-slate-300">Authorization Window</span>
				<span class="text-[11px] text-slate-400 font-mono">
					({urgency === 'critical' ? 'CRITICAL EXPIRATION' : urgency === 'warning' ? 'Closing soon' : 'Active'})
				</span>
			</div>

			<div class="flex items-center gap-2">
				<span
					class="font-mono font-bold text-lg tracking-tight
					{urgency === 'critical'
						? 'text-red-400 animate-pulse'
						: urgency === 'warning'
							? 'text-amber-400'
							: 'text-cyan-400'}"
				>
					{remainingSeconds}s
				</span>
			</div>
		</div>
	{/if}
</div>
