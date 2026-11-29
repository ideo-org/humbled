<script lang="ts">
	// SOFT-DISABLED COMPONENT:
	// Multi-SSH-key management is intentionally unmounted in favor of a single immutable Ed25519
	// identity minted during one-time /onboarding. Kept intact for potential future enterprise expansion.
	import { onMount } from 'svelte';
	import type { KeyEntry } from '../types/protocol.js';
	import {
		fetchAdminKeys,
		generateAdminKey,
		setActiveAdminKey,
		deleteAdminKey
	} from '../stores/api.js';
	import { relayStore } from '../stores/relay.svelte.js';
	import Icon from './Icon.svelte';

	interface Props {
		adminToken?: string | null;
		isSignerOnline: boolean;
		onKeyChanged?: () => void;
	}

	let { adminToken = null, isSignerOnline, onKeyChanged }: Props = $props();

	let keys = $state<KeyEntry[]>([]);
	let activeFingerprint = $state<string>('');
	let isLoading = $state<boolean>(false);
	let isGenerating = $state<boolean>(false);
	let newKeyComment = $state<string>('');
	let copiedField = $state<string | null>(null);
	let statusMessage = $state<string | null>(null);
	let errorMessage = $state<string | null>(null);
	let confirmDeleteFp = $state<string | null>(null);

	async function loadKeys() {
		if (!isSignerOnline) return;
		isLoading = true;
		errorMessage = null;
		const res = await fetchAdminKeys(adminToken || '', relayStore.apiBase);
		isLoading = false;
		if (res.ok && res.data) {
			keys = res.data.keys || [];
			activeFingerprint = res.data.active_fingerprint || '';
		} else {
			errorMessage = res.error || 'Failed to query on-chip keys';
		}
	}

	async function handleGenerateKey(e: SubmitEvent) {
		e.preventDefault();
		const comment = newKeyComment.trim() || 'humbled-key@chip';
		isGenerating = true;
		statusMessage = null;
		errorMessage = null;

		const res = await generateAdminKey(comment, adminToken || '', relayStore.apiBase);
		isGenerating = false;
		if (res.ok && res.data) {
			newKeyComment = '';
			statusMessage = `Key "${comment}" generated inside Dabao keystore.`;
			await loadKeys();
			onKeyChanged?.();
			setTimeout(() => {
				statusMessage = null;
			}, 3500);
		} else {
			errorMessage = res.error || 'Failed to generate key on-chip';
		}
	}

	async function handleSetActive(fp: string) {
		errorMessage = null;
		statusMessage = null;
		const res = await setActiveAdminKey(fp, adminToken || '', relayStore.apiBase);
		if (res.ok) {
			activeFingerprint = fp;
			statusMessage = 'Active signing identity updated.';
			await loadKeys();
			onKeyChanged?.();
			setTimeout(() => {
				statusMessage = null;
			}, 3000);
		} else {
			errorMessage = res.error || 'Failed to set active key';
		}
	}

	async function handleDelete(fp: string, isHardcoded: boolean) {
		if (isHardcoded) {
			errorMessage = 'The factory primary identity cannot be deleted.';
			return;
		}
		if (confirmDeleteFp !== fp) {
			confirmDeleteFp = fp;
			return;
		}
		confirmDeleteFp = null;
		errorMessage = null;
		statusMessage = null;
		const res = await deleteAdminKey(fp, adminToken || '', relayStore.apiBase);
		if (res.ok) {
			statusMessage = 'Key removed from on-chip keystore.';
			await loadKeys();
			onKeyChanged?.();
			setTimeout(() => {
				statusMessage = null;
			}, 3000);
		} else {
			errorMessage = res.error || 'Failed to delete key';
		}
	}

	function copyText(text: string, id: string) {
		if (!text) return;
		navigator.clipboard.writeText(text);
		copiedField = id;
		setTimeout(() => {
			if (copiedField === id) copiedField = null;
		}, 1800);
	}

	onMount(() => {
		loadKeys();
	});

	$effect(() => {
		const _endpoint = relayStore.apiBase;
		if (isSignerOnline) {
			void _endpoint;
			loadKeys();
		}
	});
</script>

<div class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-xl space-y-5">
	<!-- Header -->
	<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-outline-variant/40 pb-4">
		<div class="space-y-1">
			<div class="flex items-center gap-2">
				<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
					On-Chip Keystore
				</span>
				<span class="text-outline">•</span>
				<span class="text-[11px] font-mono px-2.5 py-0.5 rounded-full bg-surface-container border border-outline-variant/60 text-on-surface-variant tabular-nums">
					{keys.length} {keys.length === 1 ? 'Key' : 'Keys'} Stored
				</span>
			</div>
			<h3 class="text-base sm:text-lg font-bold tracking-tight text-on-surface flex items-center gap-2">
				<Icon name="key" class="w-4 h-4 text-primary" />
				<span>SSH Key Manager</span>
				<span class="text-xs font-normal text-on-surface-variant font-mono">(Ed25519 Multi-Key)</span>
			</h3>
		</div>

		<div class="flex items-center gap-2">
			<button
				type="button"
				onclick={loadKeys}
				disabled={isLoading || !isSignerOnline}
				class="px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-xs font-mono text-on-surface transition-colors disabled:opacity-40 cursor-pointer flex items-center gap-1.5"
				title="Refresh keystore"
			>
				<Icon name="refresh" class="w-3.5 h-3.5 {isLoading ? 'animate-spin text-primary' : 'text-on-surface-variant'}" />
				<span>{isLoading ? 'Syncing...' : 'Sync Keys'}</span>
			</button>
		</div>
	</div>

	<!-- Status / Error Banners -->
	{#if statusMessage}
		<div class="p-3 rounded-xl bg-primary-container/10 border border-primary/40 text-primary text-xs font-mono flex items-center justify-between gap-2">
			<span class="flex items-center gap-2">
				<Icon name="check" class="w-3.5 h-3.5 shrink-0" />
				<span>{statusMessage}</span>
			</span>
			<button type="button" onclick={() => statusMessage = null} class="text-primary hover:text-on-surface cursor-pointer" aria-label="Dismiss status">
				<Icon name="close" class="w-3.5 h-3.5" />
			</button>
		</div>
	{/if}

	{#if errorMessage}
		<div class="p-3 rounded-xl bg-error-container/30 border border-error/40 text-error text-xs font-mono flex items-center justify-between gap-2">
			<span class="flex items-center gap-2">
				<Icon name="warning" class="w-3.5 h-3.5 shrink-0" />
				<span>{errorMessage}</span>
			</span>
			<button type="button" onclick={() => errorMessage = null} class="text-error hover:text-on-surface cursor-pointer" aria-label="Dismiss error">
				<Icon name="close" class="w-3.5 h-3.5" />
			</button>
		</div>
	{/if}

	<!-- Key Cards List -->
	<div class="space-y-3">
		{#if keys.length === 0 && !isLoading}
			<div class="p-8 text-center text-on-surface-variant font-mono text-xs rounded-xl border border-dashed border-outline-variant/60 bg-surface-container-lowest">
				{isSignerOnline ? 'No keys loaded in on-chip keystore.' : 'Connect to a hardware relay above to inspect on-chip SSH keys.'}
			</div>
		{/if}

		{#each keys as key, idx (key.fingerprint)}
			<div
				class="rounded-xl border {key.is_active ? 'border-primary/50 bg-surface-container' : 'border-outline-variant/50 bg-surface-container-lowest'} p-4 space-y-3 transition-colors"
			>
				<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
					<div class="flex items-center gap-2 flex-wrap">
						<span class="font-mono text-xs font-bold text-on-surface">
							#{idx + 1} {key.comment || 'Unnamed Key'}
						</span>
						{#if key.is_hardcoded}
							<span class="px-2 py-0.5 rounded-full text-[10px] font-mono font-semibold bg-surface-container-high text-secondary border border-outline-variant/60">
								Primary Enclave Identity
							</span>
						{/if}
						{#if key.is_active}
							<span class="px-2 py-0.5 rounded-full text-[10px] font-mono font-semibold bg-primary-container/15 text-primary border border-primary/40 flex items-center gap-1.5">
								<span class="h-1.5 w-1.5 rounded-full bg-primary"></span>
								Active Identity
							</span>
						{/if}
					</div>

					<div class="flex items-center gap-2 self-end sm:self-auto">
						{#if !key.is_active}
							<button
								type="button"
								onclick={() => handleSetActive(key.fingerprint)}
								class="px-2.5 py-1 rounded-lg bg-primary-container/15 hover:bg-primary-container/25 text-primary border border-primary/40 text-[11px] font-mono font-medium transition-colors cursor-pointer"
							>
								Make Active
							</button>
						{/if}

						{#if !key.is_hardcoded}
							{#if confirmDeleteFp === key.fingerprint}
								<button
									type="button"
									onclick={() => handleDelete(key.fingerprint, false)}
									class="px-2.5 py-1 rounded-lg bg-error-container text-on-error-container border border-error/40 text-[11px] font-mono font-semibold transition-colors cursor-pointer"
								>
									Confirm Delete
								</button>
								<button
									type="button"
									onclick={() => confirmDeleteFp = null}
									class="px-2 py-1 rounded-lg bg-surface-container border border-outline-variant/60 text-on-surface-variant text-[11px] font-mono cursor-pointer"
								>
									Cancel
								</button>
							{:else}
								<button
									type="button"
									onclick={() => handleDelete(key.fingerprint, false)}
									class="px-2.5 py-1 rounded-lg bg-error-container/25 hover:bg-error-container/40 text-error border border-error/30 text-[11px] font-mono transition-colors cursor-pointer"
									title="Delete key"
								>
									Delete
								</button>
							{/if}
						{:else}
							<span class="text-[10px] font-mono text-on-surface-variant px-2 py-1 select-none" title="Primary enclave identity cannot be deleted">
								Protected
							</span>
						{/if}
					</div>
				</div>

				<div class="grid grid-cols-1 gap-2 pt-1 font-mono text-xs">
					<div class="p-2.5 rounded-lg bg-background border border-outline-variant/40 space-y-1">
						<div class="flex items-center justify-between text-[10px] text-on-surface-variant uppercase tracking-wider">
							<span>Fingerprint (SHA256)</span>
							<button
								type="button"
								onclick={() => copyText(key.fingerprint, `fp-${key.fingerprint}`)}
								class="text-primary hover:underline transition-colors cursor-pointer"
							>
								{copiedField === `fp-${key.fingerprint}` ? 'Copied' : 'Copy'}
							</button>
						</div>
						<div class="text-primary truncate select-all">{key.fingerprint}</div>
					</div>

					<div class="p-2.5 rounded-lg bg-background border border-outline-variant/40 space-y-1">
						<div class="flex items-center justify-between text-[10px] text-on-surface-variant uppercase tracking-wider">
							<span>OpenSSH authorized_keys Entry</span>
							<button
								type="button"
								onclick={() => copyText(key.authorized_keys_line, `line-${key.fingerprint}`)}
								class="text-primary hover:underline transition-colors cursor-pointer"
							>
								{copiedField === `line-${key.fingerprint}` ? 'Copied' : 'Copy'}
							</button>
						</div>
						<div class="text-on-surface truncate select-all">{key.authorized_keys_line}</div>
					</div>
				</div>
			</div>
		{/each}
	</div>

	<!-- Generate New Key Section -->
	<div class="pt-3 border-t border-outline-variant/40">
		<form onsubmit={handleGenerateKey} class="space-y-2.5">
			<label for="new-key-comment" class="block text-[11px] font-mono uppercase tracking-[0.15em] text-on-surface-variant">
				+ Provision New On-Chip Ed25519 Key
			</label>
			<div class="flex flex-col sm:flex-row gap-2">
				<input
					id="new-key-comment"
					type="text"
					bind:value={newKeyComment}
					placeholder="Label (e.g. prod-bastion@acme-corp)"
					class="flex-1 px-3.5 py-2 bg-surface-container-lowest border border-outline-variant/60 rounded-lg text-xs font-mono text-on-surface placeholder:text-outline focus:outline-none focus:border-primary"
				/>
				<button
					type="submit"
					disabled={isGenerating || !isSignerOnline}
					class="px-4 py-2 rounded-lg bg-primary-container hover:bg-primary disabled:opacity-45 text-on-primary-container font-mono text-xs font-semibold transition-colors cursor-pointer whitespace-nowrap"
				>
					{isGenerating ? 'Provisioning On-Chip...' : 'Generate Key →'}
				</button>
			</div>
			<p class="text-[11px] text-on-surface-variant">
				All keys are generated in constant-time Ed25519 inside Dabao microkernel memory. Private key material never leaves the secure element.
			</p>
		</form>
	</div>
</div>
