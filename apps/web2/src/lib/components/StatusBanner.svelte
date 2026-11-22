<script lang="ts">
	import type { SessionStatus } from '../types/protocol.js';

	interface Props {
		status: SessionStatus;
		errorMessage?: string | null;
		adminToken?: string | null;
		onReset?: () => void;
	}

	let { status, errorMessage = null, adminToken = null, onReset }: Props = $props();
</script>

{#if status === 'Authorized'}
	<div
		class="rounded-3xl border border-emerald-500/30 bg-gradient-to-b from-[#062e24]/40 via-[#071d18]/60 to-[#040e0c]/90 p-8 text-center space-y-4 shadow-2xl backdrop-blur-2xl"
		role="alert"
	>
		<div class="inline-flex h-14 w-14 items-center justify-center rounded-2xl bg-emerald-500/10 text-emerald-400 border border-emerald-500/30 shadow-lg shadow-emerald-500/10">
			<svg class="h-7 w-7" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2.5">
				<path stroke-linecap="round" stroke-linejoin="round" d="M5 13l4 4L19 7" />
			</svg>
		</div>

		<div class="space-y-1.5">
			<h2 class="text-xl font-bold tracking-tight text-white">
				AUTHENTICATION AUTHORIZED
			</h2>
			<p class="text-xs text-zinc-300 max-w-md mx-auto leading-relaxed">
				{#if adminToken}
					Owner authorization verified. Bounded Administrative Session active (900s TTL).
				{:else}
					Cryptographic Ed25519 signature released to the terminal. The microkernel has validated your visual response.
				{/if}
			</p>
		</div>

		{#if adminToken}
			<div class="p-3 bg-black/60 border border-emerald-500/30 rounded-xl max-w-md mx-auto space-y-1">
				<span class="text-[10px] font-mono uppercase text-zinc-400">Admin Session Token</span>
				<div class="font-mono text-xs text-emerald-400 break-all select-all">
					{adminToken}
				</div>
			</div>
		{:else}
			<div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-emerald-950/40 border border-emerald-500/30 text-xs font-mono text-emerald-300">
				<span>✔ Single-Use Authorization Token Consumed</span>
			</div>
		{/if}

		{#if onReset}
			<div class="pt-2">
				<button
					type="button"
					onclick={onReset}
					class="px-5 py-2.5 rounded-xl bg-white text-black text-xs font-semibold hover:bg-zinc-200 transition-all cursor-pointer shadow-lg"
				>
					Return to Dashboard
				</button>
			</div>
		{/if}
	</div>
{:else if status === 'Failed'}
	<div
		class="rounded-3xl border border-red-500/30 bg-gradient-to-b from-[#3b0d0d]/40 via-[#220707]/60 to-[#0a0303]/90 p-8 text-center space-y-4 shadow-2xl backdrop-blur-2xl"
		role="alert"
	>
		<div class="inline-flex h-14 w-14 items-center justify-center rounded-2xl bg-red-500/10 text-red-400 border border-red-500/30 shadow-lg shadow-red-500/10">
			<svg class="h-7 w-7" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2.5">
				<path stroke-linecap="round" stroke-linejoin="round" d="M6 18L18 6M6 6l12 12" />
			</svg>
		</div>

		<div class="space-y-1.5">
			<h2 class="text-xl font-bold tracking-tight text-white">
				AUTHENTICATION REFUSED
			</h2>
			<p class="text-xs text-zinc-300 max-w-md mx-auto leading-relaxed">
				Incorrect directional mapping submitted. The secure microkernel has refused signing authorization.
			</p>
			{#if errorMessage}
				<p class="text-xs font-mono text-red-400 pt-1">
					{errorMessage}
				</p>
			{/if}
		</div>

		<div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-red-950/40 border border-red-500/30 text-xs font-mono text-red-300">
			<span>✖ Signature Request Denied by Hardware Signer</span>
		</div>

		{#if onReset}
			<div class="pt-2">
				<button
					type="button"
					onclick={onReset}
					class="px-5 py-2.5 rounded-xl bg-white text-black text-xs font-semibold hover:bg-zinc-200 transition-all cursor-pointer shadow-lg"
				>
					Try Again / Reset
				</button>
			</div>
		{/if}
	</div>
{:else if status === 'Expired'}
	<div
		class="rounded-3xl border border-amber-500/30 bg-gradient-to-b from-[#382307]/40 via-[#1f1304]/60 to-[#0a0601]/90 p-8 text-center space-y-4 shadow-2xl backdrop-blur-2xl"
		role="alert"
	>
		<div class="inline-flex h-14 w-14 items-center justify-center rounded-2xl bg-amber-500/10 text-amber-400 border border-amber-500/30 shadow-lg shadow-amber-500/10">
			<svg class="h-7 w-7" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2.5">
				<path stroke-linecap="round" stroke-linejoin="round" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
			</svg>
		</div>

		<div class="space-y-1.5">
			<h2 class="text-xl font-bold tracking-tight text-white">
				AUTHORIZATION WINDOW EXPIRED
			</h2>
			<p class="text-xs text-zinc-300 max-w-md mx-auto leading-relaxed">
				The 60-second signing challenge window has elapsed. The ephemeral session was invalidated.
			</p>
		</div>

		<div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-amber-950/40 border border-amber-500/30 text-xs font-mono text-amber-300">
			<span>⏳ Session Atomically Burned</span>
		</div>

		{#if onReset}
			<div class="pt-2">
				<button
					type="button"
					onclick={onReset}
					class="px-5 py-2.5 rounded-xl bg-white text-black text-xs font-semibold hover:bg-zinc-200 transition-all cursor-pointer shadow-lg"
				>
					Start New SSH Request
				</button>
			</div>
		{/if}
	</div>
{:else if status === 'Cancelled'}
	<div
		class="rounded-3xl border border-white/[0.08] bg-[#0c0e15]/90 p-8 text-center space-y-4 shadow-2xl backdrop-blur-2xl"
		role="alert"
	>
		<div class="inline-flex h-14 w-14 items-center justify-center rounded-2xl bg-white/[0.04] text-zinc-400 border border-white/10">
			<svg class="h-7 w-7" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
				<path stroke-linecap="round" stroke-linejoin="round" d="M18.364 18.364A9 9 0 005.636 5.636m12.728 12.728A9 9 0 015.636 5.636m12.728 12.728L5.636 5.636" />
			</svg>
		</div>

		<div class="space-y-1.5">
			<h2 class="text-xl font-bold tracking-tight text-white">
				REQUEST CANCELLED
			</h2>
			<p class="text-xs text-zinc-400 max-w-md mx-auto leading-relaxed">
				The signing authorization operation was cancelled. No cryptographic signature was issued.
			</p>
		</div>

		{#if onReset}
			<div class="pt-2">
				<button
					type="button"
					onclick={onReset}
					class="px-5 py-2.5 rounded-xl bg-white/[0.08] hover:bg-white/[0.12] text-white text-xs font-semibold transition-all cursor-pointer border border-white/10"
				>
					Back to Dashboard
				</button>
			</div>
		{/if}
	</div>
{/if}
