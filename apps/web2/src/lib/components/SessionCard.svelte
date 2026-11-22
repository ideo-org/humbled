<script lang="ts">
	import type { SessionStatus } from '../types/protocol.js';

	interface Props {
		sessionId: string;
		fingerprint: string;
		digest: string;
		remainingSeconds: number;
		urgency: 'normal' | 'warning' | 'critical';
		round?: number;
		totalRounds?: number;
		status?: SessionStatus;
	}

	let {
		sessionId,
		fingerprint,
		digest,
		remainingSeconds,
		urgency,
		round = 1,
		totalRounds = 1,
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

<div class="rounded-3xl border border-white/[0.08] bg-gradient-to-b from-[#0e1017]/90 to-[#090b10]/95 p-5 sm:p-6 backdrop-blur-2xl shadow-2xl space-y-4">
	<!-- Top Metadata Grid -->
	<div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
		<!-- Session ID -->
		<div class="space-y-1.5">
			<div class="flex items-center justify-between text-[11px] font-mono uppercase tracking-[0.15em] text-zinc-400">
				<span>Session Identifier</span>
				{#if sessionId}
					<button
						type="button"
						class="text-zinc-500 hover:text-white transition-colors cursor-pointer"
						onclick={() => copyToClipboard(sessionId, 'session')}
					>
						{copiedField === 'session' ? '✓ Copied' : 'Copy'}
					</button>
				{/if}
			</div>
			<div
				class="font-mono text-xs text-zinc-200 bg-black/50 px-3 py-2 rounded-xl border border-white/[0.06] truncate flex items-center justify-between"
				title={sessionId}
			>
				<span class="truncate">{sessionId || 'Awaiting session token...'}</span>
				<span class="text-[10px] text-zinc-400 font-mono px-1.5 py-0.5 rounded bg-white/[0.06] border border-white/[0.08] ml-2 shrink-0">
					R{round}{totalRounds > 1 ? `/${totalRounds}` : ''}
				</span>
			</div>
		</div>

		<!-- Key Fingerprint -->
		<div class="space-y-1.5">
			<div class="flex items-center justify-between text-[11px] font-mono uppercase tracking-[0.15em] text-zinc-400">
				<span>Key Fingerprint (Ed25519)</span>
				{#if fingerprint}
					<button
						type="button"
						class="text-zinc-500 hover:text-white transition-colors cursor-pointer"
						onclick={() => copyToClipboard(fingerprint, 'fingerprint')}
					>
						{copiedField === 'fingerprint' ? '✓ Copied' : 'Copy'}
					</button>
				{/if}
			</div>
			<div
				class="font-mono text-xs text-emerald-400 bg-black/50 px-3 py-2 rounded-xl border border-white/[0.06] truncate"
				title={fingerprint}
			>
				{fingerprint || 'Resolving on-chip public key...'}
			</div>
		</div>
	</div>

	<!-- Challenge Payload Digest SHA-256 -->
	<div class="space-y-1.5">
		<div class="flex items-center justify-between text-[11px] font-mono uppercase tracking-[0.15em] text-zinc-400">
			<span>Challenge Payload Digest (SHA256)</span>
			{#if digest}
				<button
					type="button"
					class="text-zinc-500 hover:text-white transition-colors cursor-pointer"
					onclick={() => copyToClipboard(digest, 'digest')}
				>
					{copiedField === 'digest' ? '✓ Copied' : 'Copy'}
				</button>
			{/if}
		</div>
		<div
			class="font-mono text-[11px] text-zinc-400 bg-black/50 px-3 py-2 rounded-xl border border-white/[0.06] truncate tracking-wider"
			title={digest}
		>
			{digest || 'No challenge payload digest registered'}
		</div>
	</div>

	<!-- Reactive Authorization Window Timer -->
	<div
		class="flex items-center justify-between px-4 py-3 rounded-2xl border transition-all duration-300
		{urgency === 'critical'
			? 'bg-red-950/20 border-red-500/40 text-red-200'
			: urgency === 'warning'
				? 'bg-amber-950/20 border-amber-500/40 text-amber-200'
				: 'bg-white/[0.02] border-white/[0.08] text-zinc-300'}"
	>
		<div class="flex items-center gap-2.5">
			<span
				class="h-2 w-2 rounded-full
				{urgency === 'critical'
					? 'bg-red-400 animate-ping'
					: urgency === 'warning'
						? 'bg-amber-400 animate-pulse'
						: 'bg-emerald-400 animate-pulse'}"
			></span>
			<span class="text-xs uppercase font-mono tracking-wider text-zinc-400">
				Authorization Window
			</span>
		</div>

		<div class="flex items-baseline gap-1.5 font-mono">
			<span
				class="text-xl sm:text-2xl font-black tabular-nums tracking-tight
				{urgency === 'critical'
					? 'text-red-400 animate-pulse'
					: urgency === 'warning'
						? 'text-amber-400'
						: 'text-white'}"
			>
				{remainingSeconds}
			</span>
			<span class="text-xs text-zinc-500 font-semibold">seconds</span>
		</div>
	</div>
</div>
