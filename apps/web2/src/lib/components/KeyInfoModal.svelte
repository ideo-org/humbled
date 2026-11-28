<script lang="ts">
	import type { SignerInfo } from '../types/protocol.js';
	import Icon from './Icon.svelte';

	interface Props {
		isOpen: boolean;
		info: SignerInfo | null;
		onClose: () => void;
	}

	let { isOpen, info, onClose }: Props = $props();

	let copiedItem = $state<string | null>(null);

	function copyText(text: string, identifier: string) {
		if (!text) return;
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
		class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-background/80 backdrop-blur-sm"
		role="dialog"
		aria-modal="true"
		aria-labelledby="modal-title"
	>
		<div class="fixed inset-0" onclick={onClose} aria-hidden="true"></div>

		<div
			class="relative w-full max-w-xl rounded-2xl border border-outline-variant bg-surface-container-low p-6 shadow-2xl space-y-5 text-on-surface z-10"
		>
			<div class="flex items-center justify-between border-b border-outline-variant/50 pb-4">
				<div class="flex items-center gap-3">
					<div class="p-2 rounded-xl bg-primary-container/15 text-primary border border-primary/40">
						<Icon name="key" class="h-5 w-5" />
					</div>
					<div>
						<h3 id="modal-title" class="text-base font-bold text-on-surface">
							Hardware Enclave Identity
						</h3>
						<p class="text-xs text-on-surface-variant">
							Active Ed25519 identity sealed inside Dabao silicon memory
						</p>
					</div>
				</div>

				<button
					type="button"
					onclick={onClose}
					class="p-1.5 rounded-lg text-on-surface-variant hover:text-on-surface hover:bg-surface-container transition-colors cursor-pointer"
					aria-label="Close modal"
				>
					<Icon name="close" class="h-5 w-5" />
				</button>
			</div>

			<div class="space-y-4 text-xs">
				<div class="grid grid-cols-2 gap-3">
					<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
						<span class="text-[10px] uppercase font-mono text-on-surface-variant tracking-wider">
							Protocol Version
						</span>
						<p class="font-mono text-primary font-semibold">
							HMBL v{info?.version?.protocol ?? 1}
						</p>
					</div>
					<div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1">
						<span class="text-[10px] uppercase font-mono text-on-surface-variant tracking-wider">
							Signer Firmware
						</span>
						<p class="font-mono text-on-surface font-semibold truncate" title={info?.version?.implementation}>
							{info?.version?.implementation ?? 'Offline / Unreachable'}
						</p>
					</div>
				</div>

				<div class="space-y-1.5">
					<div class="flex items-center justify-between">
						<span class="text-[11px] font-mono text-on-surface-variant uppercase tracking-wider">
							SHA256 Key Fingerprint
						</span>
						{#if info?.public_key?.fingerprint}
							<button
								type="button"
								class="text-primary hover:underline font-mono text-[11px] transition-colors cursor-pointer"
								onclick={() => copyText(info?.public_key?.fingerprint || '', 'fp')}
							>
								{copiedItem === 'fp' ? 'Copied' : 'Copy Fingerprint'}
							</button>
						{/if}
					</div>
					<div class="p-2.5 rounded-lg bg-surface-container-lowest border border-outline-variant/50 font-mono text-primary text-xs break-all select-all">
						{info?.public_key?.fingerprint ?? 'Not available'}
					</div>
				</div>

				<div class="space-y-1.5">
					<div class="flex items-center justify-between">
						<span class="text-[11px] font-mono text-on-surface-variant uppercase tracking-wider">
							OpenSSH authorized_keys Entry
						</span>
						{#if info?.public_key?.authorized_keys_line}
							<button
								type="button"
								class="text-primary hover:underline font-mono text-[11px] transition-colors cursor-pointer"
								onclick={() => copyText(info?.public_key?.authorized_keys_line || '', 'auth')}
							>
								{copiedItem === 'auth' ? 'Copied' : 'Copy authorized_keys'}
							</button>
						{/if}
					</div>
					<div class="p-2.5 rounded-lg bg-surface-container-lowest border border-outline-variant/50 font-mono text-on-surface text-[11px] break-all select-all max-h-24 overflow-y-auto leading-relaxed">
						{info?.public_key?.authorized_keys_line ?? 'Not available'}
					</div>
					<p class="text-[11px] text-on-surface-variant">
						Append this line to <code class="text-primary bg-surface-container px-1 py-0.5 rounded font-mono">~/.ssh/authorized_keys</code> on destination hosts.
					</p>
				</div>
			</div>

			<div class="flex justify-end pt-2">
				<button
					type="button"
					onclick={onClose}
					class="px-4 py-2 rounded-lg bg-surface-container border border-outline-variant/60 hover:bg-surface-container-high text-on-surface font-semibold text-xs transition-colors cursor-pointer"
				>
					Close
				</button>
			</div>
		</div>
	</div>
{/if}
