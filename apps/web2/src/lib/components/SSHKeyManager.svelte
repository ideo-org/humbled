<script lang="ts">
	import { onMount } from 'svelte';
	import type { KeyEntry, ListKeysResponse } from '../types/protocol.js';
	import {
		fetchAdminKeys,
		generateAdminKey,
		setActiveAdminKey,
		deleteAdminKey
	} from '../stores/api.js';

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

	async function loadKeys() {
		if (!isSignerOnline) return;
		isLoading = true;
		errorMessage = null;
		const res = await fetchAdminKeys(adminToken || '');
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

		const res = await generateAdminKey(comment, adminToken || '');
		isGenerating = false;
		if (res.ok && res.data) {
			newKeyComment = '';
			statusMessage = `Key "${comment}" generated on-chip successfully!`;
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
		const res = await setActiveAdminKey(fp, adminToken || '');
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
			errorMessage = 'The hardcoded primary key cannot be deleted.';
			return;
		}
		if (!confirm(`Are you sure you want to delete key ${fp}?`)) {
			return;
		}
		errorMessage = null;
		statusMessage = null;
		const res = await deleteAdminKey(fp, adminToken || '');
		if (res.ok) {
			statusMessage = 'Key deleted from on-chip keystore.';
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
		if (isSignerOnline) {
			loadKeys();
		}
	});
</script>

<div class="rounded-3xl border border-white/[0.08] bg-[#0c0e15]/90 p-5 sm:p-6 backdrop-blur-2xl shadow-xl space-y-5">
	<!-- Header -->
	<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-white/[0.06] pb-4">
		<div class="space-y-1">
			<div class="flex items-center gap-2">
				<span class="text-[10px] font-mono uppercase tracking-[0.2em] text-cyan-400">
					Admin Panel • Keystore
				</span>
				<span class="text-zinc-600">•</span>
				<span class="text-[10px] font-mono px-2 py-0.5 rounded-full bg-cyan-950/40 text-cyan-300 border border-cyan-800/40">
					{keys.length} {keys.length === 1 ? 'Key' : 'Keys'} On-Chip
				</span>
			</div>
			<h3 class="text-base sm:text-lg font-bold tracking-tight text-white flex items-center gap-2">
				<span>SSH Key Manager</span>
				<span class="text-xs font-normal text-zinc-400 font-mono">(Multi-Key Storage)</span>
			</h3>
		</div>

		<div class="flex items-center gap-2">
			<button
				type="button"
				onclick={loadKeys}
				disabled={isLoading || !isSignerOnline}
				class="px-3 py-1.5 rounded-xl border border-white/[0.08] bg-white/[0.03] hover:bg-white/[0.08] text-xs font-mono text-zinc-300 transition-colors disabled:opacity-40 cursor-pointer flex items-center gap-1.5"
				title="Refresh keystore"
			>
				<svg class="h-3 w-3 {isLoading ? 'animate-spin text-cyan-400' : ''}" fill="none" viewBox="0 0 24 24" stroke="currentColor">
					<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
				</svg>
				<span>{isLoading ? 'Syncing...' : 'Sync'}</span>
			</button>
		</div>
	</div>

	<!-- Status / Error Banners -->
	{#if statusMessage}
		<div class="p-3 rounded-xl bg-emerald-950/40 border border-emerald-500/30 text-emerald-300 text-xs font-mono flex items-center justify-between">
			<span>✔ {statusMessage}</span>
			<button type="button" onclick={() => statusMessage = null} class="text-emerald-400 hover:text-white">✕</button>
		</div>
	{/if}

	{#if errorMessage}
		<div class="p-3 rounded-xl bg-red-950/40 border border-red-500/30 text-red-300 text-xs font-mono flex items-center justify-between">
			<span>✖ {errorMessage}</span>
			<button type="button" onclick={() => errorMessage = null} class="text-red-400 hover:text-white">✕</button>
		</div>
	{/if}

	<!-- Key Cards List -->
	<div class="space-y-3">
		{#if keys.length === 0 && !isLoading}
			<div class="p-8 text-center text-zinc-500 font-mono text-xs rounded-2xl border border-dashed border-white/[0.08] bg-black/20">
				No keys loaded in on-chip keystore.
			</div>
		{/if}

		{#each keys as key, idx (key.fingerprint)}
			<div
				class="rounded-2xl border {key.is_active ? 'border-cyan-500/40 bg-gradient-to-r from-cyan-950/20 via-black/40 to-black/40' : 'border-white/[0.06] bg-black/30'} p-4 space-y-3 transition-all"
			>
				<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
					<div class="flex items-center gap-2 flex-wrap">
						<span class="font-mono text-xs font-bold text-white">
							#{idx + 1} {key.comment || 'Unnamed Key'}
						</span>
						{#if key.is_hardcoded}
							<span class="px-2 py-0.5 rounded-full text-[9px] font-mono font-semibold bg-amber-500/10 text-amber-300 border border-amber-500/30">
								Hardcoded Primary (Pre-configured)
							</span>
						{/if}
						{#if key.is_active}
							<span class="px-2 py-0.5 rounded-full text-[9px] font-mono font-semibold bg-emerald-500/10 text-emerald-400 border border-emerald-500/30 flex items-center gap-1">
								<span class="h-1.5 w-1.5 rounded-full bg-emerald-400 animate-pulse"></span>
								Active Key
							</span>
						{/if}
					</div>

					<div class="flex items-center gap-2 self-end sm:self-auto">
						{#if !key.is_active}
							<button
								type="button"
								onclick={() => handleSetActive(key.fingerprint)}
								class="px-2.5 py-1 rounded-lg bg-cyan-500/10 hover:bg-cyan-500/20 text-cyan-300 border border-cyan-500/30 text-[10px] font-mono transition-colors cursor-pointer"
							>
								Make Active
							</button>
						{/if}

						{#if !key.is_hardcoded}
							<button
								type="button"
								onclick={() => handleDelete(key.fingerprint, false)}
								class="px-2.5 py-1 rounded-lg bg-red-500/10 hover:bg-red-500/20 text-red-400 border border-red-500/30 text-[10px] font-mono transition-colors cursor-pointer"
								title="Delete key"
							>
								Delete
							</button>
						{:else}
							<span class="text-[9px] font-mono text-zinc-600 px-2 py-1 select-none" title="Hardcoded identity cannot be deleted">
								Protected
							</span>
						{/if}
					</div>
				</div>

				<div class="grid grid-cols-1 gap-2 pt-1 font-mono text-xs">
					<div class="p-2.5 rounded-xl bg-black/60 border border-white/[0.04] space-y-1">
						<div class="flex items-center justify-between text-[10px] text-zinc-500 uppercase">
							<span>Fingerprint (SHA256)</span>
							<button
								type="button"
								onclick={() => copyText(key.fingerprint, `fp-${key.fingerprint}`)}
								class="text-zinc-400 hover:text-white transition-colors cursor-pointer"
							>
								{copiedField === `fp-${key.fingerprint}` ? '✓ Copied' : 'Copy'}
							</button>
						</div>
						<div class="text-cyan-300 truncate select-all">{key.fingerprint}</div>
					</div>

					<div class="p-2.5 rounded-xl bg-black/60 border border-white/[0.04] space-y-1">
						<div class="flex items-center justify-between text-[10px] text-zinc-500 uppercase">
							<span>OpenSSH authorized_keys Line</span>
							<button
								type="button"
								onclick={() => copyText(key.authorized_keys_line, `line-${key.fingerprint}`)}
								class="text-zinc-400 hover:text-white transition-colors cursor-pointer"
							>
								{copiedField === `line-${key.fingerprint}` ? '✓ Copied' : 'Copy'}
							</button>
						</div>
						<div class="text-zinc-300 truncate select-all">{key.authorized_keys_line}</div>
					</div>
				</div>
			</div>
		{/each}
	</div>

	<!-- Generate New Key Section -->
	<div class="pt-2 border-t border-white/[0.06]">
		<form onsubmit={handleGenerateKey} class="space-y-2">
			<span class="text-[10px] font-mono uppercase tracking-[0.15em] text-zinc-400">
				+ Generate New On-Chip Ed25519 Key
			</span>
			<div class="flex flex-col sm:flex-row gap-2">
				<input
					type="text"
					bind:value={newKeyComment}
					placeholder="Comment / Label (e.g. laptop-workstation@humbled)"
					class="flex-1 px-3.5 py-2 bg-black/50 border border-white/[0.08] rounded-xl text-xs font-mono text-zinc-200 placeholder:text-zinc-600 focus:outline-none focus:border-cyan-500/40"
				/>
				<button
					type="submit"
					disabled={isGenerating || !isSignerOnline}
					class="px-4 py-2 rounded-xl bg-gradient-to-r from-cyan-500 to-indigo-500 hover:from-cyan-400 hover:to-indigo-400 disabled:opacity-50 text-white font-mono text-xs font-semibold transition-all cursor-pointer whitespace-nowrap"
				>
					{isGenerating ? 'Generating On-Chip...' : 'Generate Key →'}
				</button>
			</div>
			<p class="text-[10px] text-zinc-500 font-sans">
				All keys are generated using pure-Rust constant-time Ed25519 in microkernel memory space. Private key bytes never touch host disk, swap, or network.
			</p>
		</form>
	</div>
</div>
