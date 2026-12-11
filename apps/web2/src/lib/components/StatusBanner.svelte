<script lang="ts">
	import type { SessionStatus } from '../types/protocol.js';
	import Icon from './Icon.svelte';

	interface Props {
		status: SessionStatus;
		errorMessage?: string | null;
		adminToken?: string | null;
		allowReset?: boolean;
		onReset?: () => void;
	}

	let {
		status,
		errorMessage = null,
		adminToken = null,
		allowReset = false,
		onReset
	}: Props = $props();

	let copiedToken = $state(false);

	function copyAdminToken() {
		if (!adminToken) return;
		navigator.clipboard.writeText(adminToken);
		copiedToken = true;
		setTimeout(() => {
			copiedToken = false;
		}, 1800);
	}
</script>

{#if status === 'Authorized'}
	<div
		class="rounded-xl border border-primary/40 bg-surface-container-low p-7 sm:p-8 text-center space-y-5 shadow-2xl"
		role="alert"
	>
		<div class="inline-flex h-14 w-14 items-center justify-center rounded-xl bg-primary/20 text-primary border border-primary/40 shadow-[0_0_20px_rgba(34,229,139,0.15)]">
			<Icon name="verified" class="w-7 h-7" />
		</div>

		<div class="space-y-1.5">
			<div class="text-[11px] font-mono font-bold uppercase tracking-[0.2em] text-primary">
				AUTHENTICATION AUTHORIZED
			</div>
			<h2 class="text-xl font-semibold tracking-tight text-on-surface">
				{adminToken ? 'Administrative Session Active' : 'Device Authorized'}
			</h2>
			<p class="text-sm text-on-surface-variant max-w-md mx-auto leading-relaxed">
				{#if adminToken}
					Hardware owner verification succeeded. Bounded administrative access has been granted for 15 minutes.
				{:else}
					Cryptographic Ed25519 signature released to the terminal. You may close this window and return to your SSH session.
				{/if}
			</p>
		</div>

		{#if adminToken}
			<div class="p-3.5 bg-surface-container-lowest border border-primary/30 rounded-lg max-w-md mx-auto space-y-1.5 text-left">
				<div class="flex items-center justify-between text-[10px] font-mono uppercase text-outline">
					<span>Admin Session Token</span>
					<button
						type="button"
						onclick={copyAdminToken}
						class="text-primary hover:underline cursor-pointer"
					>
						{copiedToken ? 'Copied' : 'Copy'}
					</button>
				</div>
				<div class="font-mono text-xs text-primary break-all select-all">
					{adminToken}
				</div>
			</div>
		{:else}
			<div class="inline-flex items-center gap-2 px-3 py-1 rounded border border-primary/40 bg-primary/20 text-xs font-mono text-primary">
				<Icon name="check" class="w-3.5 h-3.5" />
				<span>Single-Use Authorization Token Consumed</span>
			</div>
		{/if}

		{#if allowReset && onReset}
			<div class="pt-1">
				<button
					type="button"
					onclick={onReset}
					class="px-5 py-2.5 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container text-xs font-mono font-semibold transition-all cursor-pointer"
				>
					Run Another Simulation
				</button>
			</div>
		{/if}
	</div>
{:else if status === 'Failed'}
	<div
		class="rounded-xl border border-error/40 bg-surface-container-low p-7 sm:p-8 text-center space-y-5 shadow-2xl"
		role="alert"
	>
		<div class="inline-flex h-14 w-14 items-center justify-center rounded-xl bg-error/20 text-error border border-error/40">
			<Icon name="close" class="w-7 h-7" />
		</div>

		<div class="space-y-1.5">
			<div class="text-[11px] font-mono font-bold uppercase tracking-[0.2em] text-error">
				AUTHENTICATION REFUSED
			</div>
			<h2 class="text-xl font-semibold tracking-tight text-on-surface">
				Verification Failed
			</h2>
			<p class="text-sm text-on-surface-variant max-w-md mx-auto leading-relaxed">
				Incorrect directional mapping submitted. The secure microkernel has refused signing authorization.
			</p>
			{#if errorMessage}
				<p class="text-xs font-mono text-error pt-1">
					{errorMessage}
				</p>
			{/if}
		</div>

		<div class="inline-flex items-center gap-2 px-3 py-1 rounded border border-error/40 bg-error/20 text-xs font-mono text-error">
			<span>Signature Request Denied • One-Time Code Burned</span>
		</div>

		{#if !allowReset}
			<p class="text-xs font-mono text-outline">
				Start a new <code class="text-on-surface">ssh</code> request in your terminal to obtain a fresh 6-digit code.
			</p>
		{:else if onReset}
			<div class="pt-1">
				<button
					type="button"
					onclick={onReset}
					class="px-5 py-2.5 rounded-lg bg-surface-container-high hover:bg-surface-bright text-on-surface border border-outline-variant/60 text-xs font-mono font-semibold transition-all cursor-pointer"
				>
					Reset Simulation
				</button>
			</div>
		{/if}
	</div>
{:else if status === 'Expired'}
	<div
		class="rounded-xl border border-[var(--color-wasm-border)] bg-surface-container-low p-7 sm:p-8 text-center space-y-5 shadow-2xl"
		role="alert"
	>
		<div class="inline-flex h-14 w-14 items-center justify-center rounded-xl bg-[var(--color-wasm-bg)] text-[var(--color-wasm)] border border-[var(--color-wasm-border)]">
			<Icon name="warning" class="w-7 h-7" />
		</div>

		<div class="space-y-1.5">
			<div class="text-[11px] font-mono font-bold uppercase tracking-[0.2em] text-[var(--color-wasm)]">
				AUTHORIZATION WINDOW EXPIRED
			</div>
			<h2 class="text-xl font-semibold tracking-tight text-on-surface">
				Verification Timed Out
			</h2>
			<p class="text-sm text-on-surface-variant max-w-md mx-auto leading-relaxed">
				The signing challenge window has elapsed. This one-time code and session have been permanently invalidated.
			</p>
		</div>

		<div class="inline-flex items-center gap-2 px-3 py-1 rounded border border-[var(--color-wasm-border)] bg-[var(--color-wasm-bg)] text-xs font-mono text-[var(--color-wasm)]">
			<span>Session Atomically Burned</span>
		</div>

		{#if !allowReset}
			<p class="text-xs font-mono text-outline">
				Re-run <code class="text-on-surface">ssh</code> in your terminal to receive a new verification code.
			</p>
		{:else if onReset}
			<div class="pt-1">
				<button
					type="button"
					onclick={onReset}
					class="px-5 py-2.5 rounded-lg bg-surface-container-high hover:bg-surface-bright text-on-surface border border-outline-variant/60 text-xs font-mono font-semibold transition-all cursor-pointer"
				>
					Restart Simulation
				</button>
			</div>
		{/if}
	</div>
{:else if status === 'Cancelled'}
	<div
		class="rounded-xl border border-outline-variant/60 bg-surface-container-low p-7 sm:p-8 text-center space-y-5 shadow-2xl"
		role="alert"
	>
		<div class="inline-flex h-14 w-14 items-center justify-center rounded-xl bg-surface-container text-on-surface-variant border border-outline-variant/60">
			<Icon name="close" class="w-7 h-7" />
		</div>

		<div class="space-y-1.5">
			<div class="text-[11px] font-mono font-bold uppercase tracking-[0.2em] text-outline">
				REQUEST CANCELLED
			</div>
			<h2 class="text-xl font-semibold tracking-tight text-on-surface">
				Authorization Cancelled
			</h2>
			<p class="text-sm text-on-surface-variant max-w-md mx-auto leading-relaxed">
				The signing request was cancelled. No cryptographic signature was issued and the code cannot be reused.
			</p>
		</div>

		{#if allowReset && onReset}
			<div class="pt-1">
				<button
					type="button"
					onclick={onReset}
					class="px-5 py-2.5 rounded-lg bg-surface-container-high hover:bg-surface-bright text-on-surface border border-outline-variant/60 text-xs font-mono font-semibold transition-all cursor-pointer"
				>
					Reset Simulation
				</button>
			</div>
		{/if}
	</div>
{/if}
