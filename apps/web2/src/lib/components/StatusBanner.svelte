<script lang="ts">
	import type { SessionStatus } from '../types/protocol.js';

	interface Props {
		status: SessionStatus;
		errorMessage?: string | null;
		onReset?: () => void;
	}

	let { status, errorMessage = null, onReset }: Props = $props();
</script>

{#if status === 'Authorized'}
	<div
		class="rounded-xl border border-emerald-500/50 bg-gradient-to-b from-emerald-950/40 to-slate-900/80 p-6 text-center space-y-4 shadow-xl shadow-emerald-950/50 backdrop-blur-md animate-in fade-in zoom-in-95 duration-200"
		role="alert"
	>
		<div class="inline-flex h-16 w-16 items-center justify-center rounded-full bg-emerald-500/20 text-emerald-400 border border-emerald-500/40 shadow-lg shadow-emerald-500/20">
			<svg class="h-9 w-9" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2.5">
				<path stroke-linecap="round" stroke-linejoin="round" d="M5 13l4 4L19 7" />
			</svg>
		</div>

		<div class="space-y-1.5">
			<h2 class="text-xl font-bold tracking-tight text-emerald-300">
				AUTHENTICATION AUTHORIZED
			</h2>
			<p class="text-sm text-emerald-100/90 max-w-lg mx-auto">
				Cryptographic signature released to terminal. The microkernel has validated your visual response and authorized SSH authentication.
			</p>
		</div>

		<div class="inline-flex items-center gap-2 px-3 py-1.5 rounded-full bg-emerald-950/60 border border-emerald-500/30 text-xs font-mono text-emerald-400">
			<span>✔ Ed25519 Signature Emitted to SSH Agent</span>
		</div>

		{#if onReset}
			<div class="pt-2">
				<button
					type="button"
					onclick={onReset}
					class="px-4 py-2 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white text-xs font-bold transition-all shadow-md cursor-pointer"
				>
					Start New Session / Reset
				</button>
			</div>
		{/if}
	</div>
{:else if status === 'Failed'}
	<div
		class="rounded-xl border border-red-500/50 bg-gradient-to-b from-red-950/40 to-slate-900/80 p-6 text-center space-y-4 shadow-xl shadow-red-950/50 backdrop-blur-md animate-in fade-in zoom-in-95 duration-200"
		role="alert"
	>
		<div class="inline-flex h-16 w-16 items-center justify-center rounded-full bg-red-500/20 text-red-400 border border-red-500/40 shadow-lg shadow-red-500/20">
			<svg class="h-9 w-9" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2.5">
				<path stroke-linecap="round" stroke-linejoin="round" d="M6 18L18 6M6 6l12 12" />
			</svg>
		</div>

		<div class="space-y-1.5">
			<h2 class="text-xl font-bold tracking-tight text-red-300">
				AUTHENTICATION FAILED
			</h2>
			<p class="text-sm text-red-100/90 max-w-lg mx-auto">
				Incorrect direction submitted. Microkernel refused signing authorization. No SSH credentials or keys were exposed.
			</p>
			{#if errorMessage}
				<p class="text-xs font-mono text-red-400/80 pt-1">
					{errorMessage}
				</p>
			{/if}
		</div>

		<div class="inline-flex items-center gap-2 px-3 py-1.5 rounded-full bg-red-950/60 border border-red-500/30 text-xs font-mono text-red-400">
			<span>✖ Signature Request Denied by Hardware Signer</span>
		</div>

		{#if onReset}
			<div class="pt-2">
				<button
					type="button"
					onclick={onReset}
					class="px-4 py-2 rounded-lg bg-red-600 hover:bg-red-500 text-white text-xs font-bold transition-all shadow-md cursor-pointer"
				>
					Try Again / Reset
				</button>
			</div>
		{/if}
	</div>
{:else if status === 'Expired'}
	<div
		class="rounded-xl border border-amber-500/50 bg-gradient-to-b from-amber-950/40 to-slate-900/80 p-6 text-center space-y-4 shadow-xl shadow-amber-950/50 backdrop-blur-md animate-in fade-in zoom-in-95 duration-200"
		role="alert"
	>
		<div class="inline-flex h-16 w-16 items-center justify-center rounded-full bg-amber-500/20 text-amber-400 border border-amber-500/40 shadow-lg shadow-amber-500/20">
			<svg class="h-9 w-9" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2.5">
				<path stroke-linecap="round" stroke-linejoin="round" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
			</svg>
		</div>

		<div class="space-y-1.5">
			<h2 class="text-xl font-bold tracking-tight text-amber-300">
				SESSION EXPIRED
			</h2>
			<p class="text-sm text-amber-100/90 max-w-lg mx-auto">
				The authorization challenge window has elapsed. The signing session was automatically revoked by the microkernel.
			</p>
		</div>

		<div class="text-xs text-slate-400 font-mono">
			Please re-run your SSH command in your terminal to initialize a fresh challenge session.
		</div>

		{#if onReset}
			<div class="pt-2">
				<button
					type="button"
					onclick={onReset}
					class="px-4 py-2 rounded-lg bg-amber-600 hover:bg-amber-500 text-slate-950 font-bold text-xs transition-all shadow-md cursor-pointer"
				>
					Return / Reset
				</button>
			</div>
		{/if}
	</div>
{:else if status === 'Cancelled'}
	<div
		class="rounded-xl border border-slate-700 bg-gradient-to-b from-slate-900/80 to-slate-950/90 p-6 text-center space-y-4 shadow-xl backdrop-blur-md animate-in fade-in zoom-in-95 duration-200"
		role="alert"
	>
		<div class="inline-flex h-16 w-16 items-center justify-center rounded-full bg-slate-800 text-slate-400 border border-slate-700">
			<svg class="h-8 w-8" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
				<path stroke-linecap="round" stroke-linejoin="round" d="M18.364 18.364A9 9 0 005.636 5.636m12.728 12.728A9 9 0 015.636 5.636m12.728 12.728L5.636 5.636" />
			</svg>
		</div>

		<div class="space-y-1.5">
			<h2 class="text-xl font-bold tracking-tight text-slate-300">
				REQUEST CANCELLED
			</h2>
			<p class="text-sm text-slate-400 max-w-lg mx-auto">
				The signing authorization operation was cancelled by the user. Terminal connection closed safely.
			</p>
		</div>

		{#if onReset}
			<div class="pt-2">
				<button
					type="button"
					onclick={onReset}
					class="px-4 py-2 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-200 text-xs font-bold transition-all border border-slate-700 cursor-pointer"
				>
					Dismiss
				</button>
			</div>
		{/if}
	</div>
{/if}
