<script lang="ts">
	import type { SessionStatus } from '../types/protocol.js';

	interface Props {
		sessionId: string;
		fingerprint: string;
		digest: string;
		remainingSeconds: number;
		urgency: 'normal' | 'warning' | 'critical' | 'timeout';
		round?: number;
		totalRounds?: number;
		status?: SessionStatus;
		deviceCode?: string;
	}

	let {
		sessionId,
		fingerprint,
		digest,
		remainingSeconds,
		urgency,
		round = 1,
		totalRounds = 1,
		status = 'Challenging',
		deviceCode = ''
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

	const formattedCode = $derived(
		deviceCode && deviceCode.length === 6
			? `${deviceCode.slice(0, 3)}-${deviceCode.slice(3)}`
			: deviceCode
	);
</script>

<div class="rounded-xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-2xl space-y-4">
	<div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
		<div class="space-y-1.5">
			<div class="flex items-center justify-between text-[11px] font-mono uppercase tracking-wider text-on-surface-variant">
				<span>{formattedCode ? 'Verified Session' : 'Session Identifier'}</span>
				{#if sessionId}
					<button
						type="button"
						class="text-outline hover:text-primary transition-colors cursor-pointer"
						onclick={() => copyToClipboard(sessionId, 'session')}
					>
						{copiedField === 'session' ? 'Copied' : 'Copy'}
					</button>
				{/if}
			</div>
			<div
				class="font-mono text-xs text-on-surface bg-surface-container-lowest px-3 py-2 rounded-lg border border-outline-variant/40 truncate flex items-center justify-between gap-2"
				title={sessionId}
			>
				<span class="truncate">{sessionId || 'Awaiting session...'}</span>
				<div class="flex items-center gap-1.5 shrink-0">
					{#if formattedCode}
						<span class="text-[10px] font-mono px-1.5 py-0.5 rounded bg-primary/10 text-primary border border-primary/30">
							{formattedCode}
						</span>
					{/if}
					<span class="text-[10px] text-on-surface-variant font-mono px-1.5 py-0.5 rounded bg-surface-container border border-outline-variant/40">
						R{round}{totalRounds > 1 ? `/${totalRounds}` : ''}
					</span>
				</div>
			</div>
		</div>

		<div class="space-y-1.5">
			<div class="flex items-center justify-between text-[11px] font-mono uppercase tracking-wider text-on-surface-variant">
				<span>Signing Key (Ed25519)</span>
				{#if fingerprint}
					<button
						type="button"
						class="text-outline hover:text-primary transition-colors cursor-pointer"
						onclick={() => copyToClipboard(fingerprint, 'fingerprint')}
					>
						{copiedField === 'fingerprint' ? 'Copied' : 'Copy'}
					</button>
				{/if}
			</div>
			<div
				class="font-mono text-xs text-primary bg-surface-container-lowest px-3 py-2 rounded-lg border border-outline-variant/40 truncate"
				title={fingerprint}
			>
				{fingerprint || 'Resolving enclave public key...'}
			</div>
		</div>
	</div>

	<div class="space-y-1.5">
		<div class="flex items-center justify-between text-[11px] font-mono uppercase tracking-wider text-on-surface-variant">
			<span>Payload Digest (SHA-256)</span>
			{#if digest}
				<button
					type="button"
					class="text-outline hover:text-primary transition-colors cursor-pointer"
					onclick={() => copyToClipboard(digest, 'digest')}
				>
					{copiedField === 'digest' ? 'Copied' : 'Copy'}
				</button>
			{/if}
		</div>
		<div
			class="font-mono text-[11px] text-on-surface-variant bg-surface-container-lowest px-3 py-2 rounded-lg border border-outline-variant/40 truncate tracking-wide"
			title={digest}
		>
			{digest || 'No payload digest bound'}
		</div>
	</div>

	<div
		class="flex items-center justify-between px-4 py-3 rounded-lg border transition-all duration-300
		{urgency === 'timeout'
			? 'bg-error/20 border-error/50 text-error'
			: urgency === 'critical'
				? 'bg-error/20 border-error/50 text-error'
				: urgency === 'warning'
					? 'bg-amber-500/20 border-amber-500/50 text-amber-100'
					: 'bg-surface-container-lowest border-outline-variant/40 text-on-surface'}"
	>
		<div class="flex items-center gap-2.5">
			<span
				class="h-2 w-2 rounded-full
				{urgency === 'timeout'
					? 'bg-error animate-ping'
					: urgency === 'critical'
						? 'bg-error animate-ping'
						: urgency === 'warning'
							? 'bg-amber-400 animate-pulse'
							: 'bg-primary animate-pulse'}"
			></span>
			<span class="text-xs uppercase font-mono tracking-wider text-on-surface-variant">
				{urgency === 'timeout' ? 'Authorization Timeout' : 'Authorization Window'}{status !== 'Challenging' ? ` (${status})` : ''}
			</span>
		</div>

		<div class="flex items-baseline gap-1.5 font-mono">
			<span
				class="text-xl sm:text-2xl font-bold tabular-nums tracking-tight
				{urgency === 'timeout'
					? 'text-error animate-pulse'
					: urgency === 'critical'
						? 'text-error animate-pulse'
						: urgency === 'warning'
							? 'text-[var(--color-wasm)]'
							: 'text-primary'}"
			>
				{remainingSeconds}
			</span>
			<span class="text-xs text-outline font-medium">s</span>
		</div>
	</div>
</div>
