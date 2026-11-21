<script lang="ts">
	import type { SignerInfo } from '../types/protocol.js';

	interface Props {
		isOpen: boolean;
		info: SignerInfo | null;
		onClose: () => void;
	}

	let { isOpen, info, onClose }: Props = $props();

	let copiedItem = $state<string | null>(null);

	function copyText(text: string, identifier: string) {
		navigator.clipboard.writeText(text);
		copiedItem = identifier;
		setTimeout(() => {
			if (copiedItem === identifier) {
				copiedItem = null;
			}
		}, 2000);
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape' && isOpen) {
			onClose();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if isOpen}
	<div
		class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-slate-950/80 backdrop-blur-sm animate-in fade-in duration-150"
		role="dialog"
		aria-modal="true"
		aria-labelledby="modal-title"
	>
		<!-- Backdrop click to close -->
		<div class="fixed inset-0" onclick={onClose} aria-hidden="true"></div>

		<div
			class="relative w-full max-w-xl rounded-2xl border border-slate-700 bg-slate-900 p-6 shadow-2xl space-y-5 text-slate-200 z-10"
		>
			<div class="flex items-center justify-between border-b border-slate-800 pb-4">
				<div class="flex items-center gap-2.5">
					<div class="p-2 rounded-lg bg-indigo-500/10 text-indigo-400 border border-indigo-500/20">
						<svg class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
							<path
								stroke-linecap="round"
								stroke-linejoin="round"
								stroke-width="2"
								d="M15 7a2 2 0 012 2m4 0a6 6 0 01-7.743 5.743L11 17H9v2H7v2H4a1 1 0 01-1-1v-2.586a1 1 0 01.293-.707l5.964-5.964A6 6 0 1121 9z"
							/>
						</svg>
					</div>
					<div>
						<h3 id="modal-title" class="text-base font-bold text-white">
							Hardware Signer Information
						</h3>
						<p class="text-xs text-slate-400">
							Active Ed25519 identity anchored inside the microkernel
						</p>
					</div>
				</div>

				<button
					type="button"
					onclick={onClose}
					class="p-1 rounded-lg text-slate-400 hover:text-white hover:bg-slate-800 transition-colors cursor-pointer"
					aria-label="Close modal"
				>
					<svg class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
					</svg>
				</button>
			</div>

			<div class="space-y-4 text-xs">
				<!-- Protocol / Implementation details -->
				<div class="grid grid-cols-2 gap-3">
					<div class="p-3 rounded-lg bg-slate-950/60 border border-slate-800 space-y-1">
						<span class="text-[10px] uppercase font-bold text-slate-500 tracking-wider">
							Protocol Version
						</span>
						<p class="font-mono text-indigo-300 font-semibold">
							HMBL v{info?.version?.protocol ?? 1}
						</p>
					</div>
					<div class="p-3 rounded-lg bg-slate-950/60 border border-slate-800 space-y-1">
						<span class="text-[10px] uppercase font-bold text-slate-500 tracking-wider">
							Signer Implementation
						</span>
						<p class="font-mono text-indigo-300 font-semibold truncate" title={info?.version?.implementation}>
							{info?.version?.implementation ?? 'humbled-signer 0.2.0 (xous)'}
						</p>
					</div>
				</div>

				<!-- Key Fingerprint -->
				<div class="space-y-1.5">
					<div class="flex items-center justify-between">
						<span class="text-[11px] font-semibold text-slate-400 uppercase tracking-wider">
							SHA256 Key Fingerprint
						</span>
						{#if info?.public_key?.fingerprint}
							<button
								type="button"
								class="text-indigo-400 hover:text-indigo-300 font-mono text-[11px] transition-colors cursor-pointer"
								onclick={() => copyText(info?.public_key?.fingerprint || '', 'fp')}
							>
								{copiedItem === 'fp' ? '✓ Copied' : 'Copy Fingerprint'}
							</button>
						{/if}
					</div>
					<div class="p-2.5 rounded-lg bg-slate-950 border border-slate-800 font-mono text-emerald-400 text-xs break-all select-all">
						{info?.public_key?.fingerprint ?? 'SHA256:d8N7xM9qP4zKv8Lm2Ts1W6yR0cBn5E3uHj9F4pA7o='}
					</div>
				</div>

				<!-- Authorized Keys Line -->
				<div class="space-y-1.5">
					<div class="flex items-center justify-between">
						<span class="text-[11px] font-semibold text-slate-400 uppercase tracking-wider">
							OpenSSH authorized_keys Entry
						</span>
						{#if info?.public_key?.authorized_keys_line}
							<button
								type="button"
								class="text-indigo-400 hover:text-indigo-300 font-mono text-[11px] transition-colors cursor-pointer"
								onclick={() => copyText(info?.public_key?.authorized_keys_line || '', 'auth')}
							>
								{copiedItem === 'auth' ? '✓ Copied' : 'Copy authorized_keys'}
							</button>
						{/if}
					</div>
					<div class="p-2.5 rounded-lg bg-slate-950 border border-slate-800 font-mono text-slate-300 text-[11px] break-all select-all max-h-24 overflow-y-auto leading-relaxed">
						{info?.public_key?.authorized_keys_line ??
							'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHWJq2... humbled-hosted@xous'}
					</div>
					<p class="text-[11px] text-slate-400">
						Add this line to <code class="text-indigo-300 bg-slate-800 px-1 py-0.5 rounded">~/.ssh/authorized_keys</code> on your destination server.
					</p>
				</div>
			</div>

			<div class="flex justify-end pt-2">
				<button
					type="button"
					onclick={onClose}
					class="px-4 py-2 rounded-xl bg-slate-800 hover:bg-slate-700 text-slate-200 font-semibold text-xs transition-colors cursor-pointer"
				>
					Close
				</button>
			</div>
		</div>
	</div>
{/if}
