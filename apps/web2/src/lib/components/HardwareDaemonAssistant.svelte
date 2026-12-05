<script lang="ts">
	import { fly } from 'svelte/transition';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import Icon from './Icon.svelte';

	let copiedCmd = $state<'daemon' | 'start' | 'ble' | null>(null);

	const shouldShow = $derived(
		deviceStore.daemonAssistantOpen &&
			!deviceStore.modalOpen &&
			!desktopStore.storyOpen &&
			!desktopStore.launchpadOpen
	);

	function copyCommand(cmd: string, which: 'daemon' | 'start' | 'ble') {
		navigator.clipboard.writeText(cmd);
		copiedCmd = which;
		setTimeout(() => {
			if (copiedCmd === which) copiedCmd = null;
		}, 1800);
	}

	async function handleRecheckDaemon() {
		const ok = await deviceStore.connectLocal();
		if (ok) {
			deviceStore.closeDaemonAssistant();
		}
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape' && shouldShow) {
			deviceStore.closeDaemonAssistant();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if shouldShow}
	<div
		transition:fly={{ y: -12, duration: 200 }}
		role="dialog"
		aria-label="Humbled Daemon Setup Assistant"
		data-testid="daemon-assistant"
		class="fixed right-3 sm:right-5 top-12 z-40 w-[calc(100vw-1.5rem)] max-w-sm rounded-2xl border border-outline-variant/80 bg-surface-container-low/98 backdrop-blur-2xl shadow-[0_24px_64px_rgba(0,0,0,0.55)] overflow-hidden"
	>
		<div class="px-4 py-2.5 bg-surface-container-lowest/95 border-b border-outline-variant/60 flex items-center justify-between gap-2 select-none">
			<div class="flex items-center gap-2">
				<button
					type="button"
					onclick={() => deviceStore.closeDaemonAssistant()}
					aria-label="Close Hardware Daemon Assistant"
					class="w-3 h-3 rounded-full bg-[#ff5f57] hover:brightness-110 cursor-pointer border border-black/20"
				></button>
				<span class="text-xs font-semibold text-on-surface tracking-tight">
					Humbled Hardware Daemon
				</span>
			</div>
			<span class="text-[10px] font-mono uppercase tracking-wider text-amber-600">
				Daemon Required
			</span>
		</div>

		<div class="p-4 sm:p-5 space-y-4">
			<div class="flex items-start gap-3.5">
				<div class="w-11 h-11 rounded-2xl bg-primary/12 border border-primary/40 flex items-center justify-center text-primary shrink-0">
					<Icon name="usb" class="w-5 h-5" />
				</div>

				<div class="space-y-1 min-w-0">
					<h3 class="text-sm font-bold text-on-surface leading-snug">
						Turn On `humbled daemon` or `humbled start`
					</h3>
					<p class="text-xs text-on-surface-variant leading-relaxed">
						Attach your Baochip over USB-C and start the hardware daemon (or pass <code class="font-mono text-on-surface">--ble --pubkey</code> for BLE-only mode):
					</p>
				</div>
			</div>

			<div class="space-y-2">
				<div class="rounded-xl border border-outline-variant/70 bg-surface-container-lowest p-2.5 flex items-center justify-between gap-2 font-mono text-[11px]">
					<code class="text-on-surface truncate">humbled daemon</code>
					<button
						type="button"
						onclick={() => copyCommand('humbled daemon', 'daemon')}
						class="px-2 py-1 rounded-md bg-surface-container hover:text-primary text-on-surface-variant cursor-pointer shrink-0 transition-colors"
					>
						{copiedCmd === 'daemon' ? 'Copied!' : 'Copy'}
					</button>
				</div>
				<div class="rounded-xl border border-outline-variant/60 bg-surface-container px-2.5 py-2 flex items-center justify-between gap-2 font-mono text-[10px] text-on-surface-variant">
					<code class="truncate">humbled start  # foreground</code>
					<button
						type="button"
						onclick={() => copyCommand('humbled start', 'start')}
						class="hover:text-primary cursor-pointer shrink-0"
					>
						{copiedCmd === 'start' ? 'Copied!' : 'Copy'}
					</button>
				</div>
				<div class="rounded-xl border border-outline-variant/60 bg-surface-container px-2.5 py-2 flex items-center justify-between gap-2 font-mono text-[10px] text-on-surface-variant">
					<code class="truncate">humbled daemon --ble --pubkey ~/.humbled/keys/default.pub</code>
					<button
						type="button"
						onclick={() => copyCommand('humbled daemon --ble --pubkey ~/.humbled/keys/default.pub', 'ble')}
						class="hover:text-primary cursor-pointer shrink-0"
					>
						{copiedCmd === 'ble' ? 'Copied!' : 'Copy'}
					</button>
				</div>
			</div>

			<div class="flex flex-col gap-2">
				<button
					type="button"
					disabled={deviceStore.connecting}
					onclick={handleRecheckDaemon}
					class="w-full py-2.5 px-4 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold flex items-center justify-center gap-2 cursor-pointer disabled:opacity-50 transition-colors"
				>
					<Icon name="refresh" class="w-4 h-4 {deviceStore.connectingTarget === 'local' ? 'animate-spin' : ''}" />
					<span>{deviceStore.connectingTarget === 'local' ? 'Checking localhost:44556…' : 'Re-check Hardware Daemon'}</span>
				</button>

				<div class="grid grid-cols-2 gap-2 font-mono text-[11px]">
					<button
						type="button"
						onclick={() => {
							deviceStore.closeDaemonAssistant();
							void deviceStore.connectSimulator();
						}}
						class="py-2 px-3 rounded-xl border border-outline-variant/70 bg-surface-container hover:border-primary/40 text-on-surface cursor-pointer transition-colors"
					>
						Use Bao Simulator
					</button>
					<button
						type="button"
						onclick={() => {
							deviceStore.closeDaemonAssistant();
							deviceStore.openConnectModal();
						}}
						class="py-2 px-3 rounded-xl border border-outline-variant/70 bg-surface-container hover:border-primary/40 text-on-surface-variant hover:text-on-surface cursor-pointer transition-colors"
					>
						All Connections
					</button>
				</div>
			</div>
		</div>
	</div>
{/if}
