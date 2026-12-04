<script lang="ts">
	import { fade, fly } from 'svelte/transition';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import Icon from './Icon.svelte';

	let dontAskAgain = $state(true);

	const shouldShow = $derived(
		deviceStore.assistantOpen &&
			!deviceStore.isConnected &&
			!deviceStore.modalOpen &&
			!desktopStore.storyOpen &&
			!desktopStore.launchpadOpen
	);

	async function handlePairBluetooth() {
		const ok = await deviceStore.connectBle();
		if (ok) {
			deviceStore.dismissAssistant(false);
		}
	}

	async function handleAttachUsb() {
		const ok = await deviceStore.connectLocal();
		if (ok) {
			deviceStore.dismissAssistant(false);
		}
	}

	function handleDismiss() {
		deviceStore.dismissAssistant(dontAskAgain);
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape' && shouldShow) {
			handleDismiss();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if shouldShow}
	<div
		transition:fly={{ y: -12, duration: 200 }}
		role="dialog"
		aria-label="Bluetooth Setup Assistant"
		data-testid="bluetooth-assistant"
		class="fixed right-3 sm:right-5 top-14 z-40 w-[calc(100vw-1.5rem)] max-w-sm rounded-2xl border border-outline-variant/80 bg-surface-container-low/98 backdrop-blur-2xl shadow-[0_24px_64px_rgba(0,0,0,0.55)] overflow-hidden"
	>
		<!-- macOS Assistant Titlebar -->
		<div class="px-4 py-2.5 bg-surface-container-lowest/95 border-b border-outline-variant/60 flex items-center justify-between gap-2 select-none">
			<div class="flex items-center gap-2">
				<button
					type="button"
					onclick={handleDismiss}
					aria-label="Close Bluetooth Assistant"
					class="w-3 h-3 rounded-full bg-[#ff5f57] hover:brightness-110 cursor-pointer border border-black/20"
				></button>
				<span class="text-xs font-semibold text-on-surface tracking-tight">
					Bluetooth Setup Assistant
				</span>
			</div>
			<span class="text-[10px] font-mono uppercase tracking-wider text-on-surface-variant">
				{deviceStore.checkingBluetooth
					? 'Checking…'
					: deviceStore.bluetoothAvailable === false
						? 'BT Off / Unavailable'
						: 'Scanning Ready'}
			</span>
		</div>

		<div class="p-4 sm:p-5 space-y-4">
			<div class="flex items-start gap-3.5">
				<!-- Animated macOS Radar Bluetooth Icon -->
				<div class="relative w-11 h-11 rounded-2xl bg-primary/12 border border-primary/40 flex items-center justify-center text-primary shrink-0">
					{#if deviceStore.bluetoothAvailable !== false}
						<span class="absolute inset-0 rounded-2xl border border-primary/45 animate-ping opacity-35"></span>
					{/if}
					<Icon name="bluetooth" class="w-5 h-5" />
				</div>

				<div class="space-y-1 min-w-0">
					<h3 class="text-sm font-bold text-on-surface leading-snug">
						{#if deviceStore.bluetoothAvailable === false}
							Turn On Bluetooth to Pair
						{:else if deviceStore.rememberedHardware}
							Reconnect {deviceStore.rememberedHardware.deviceName}
						{:else}
							No Hardware Device Connected
						{/if}
					</h3>
					<p class="text-xs text-on-surface-variant leading-relaxed">
						{#if deviceStore.bluetoothAvailable === false}
							Your browser reports Bluetooth is off or unavailable here. Turn on Bluetooth in system settings or attach your Baochip via USB-C.
						{:else if deviceStore.rememberedHardware}
							Your saved device ({deviceStore.rememberedHardware.fingerprint.slice(0, 18)}…) is offline. Turn on Bluetooth to pair wirelessly, or plug in USB-C.
						{:else}
							There isn't a hardware signer connected. Turn on Bluetooth to pair your Humbled ESP32 bridge, or attach over USB-C.
						{/if}
					</p>
				</div>
			</div>

			{#if deviceStore.error}
				<div
					transition:fade={{ duration: 120 }}
					class="rounded-xl border border-error/40 bg-error-container/25 px-3 py-2 text-[11px] font-mono text-error break-words"
				>
					{deviceStore.error}
				</div>
			{/if}

			<div class="grid grid-cols-1 sm:grid-cols-2 gap-2 font-mono text-xs">
				<button
					type="button"
					disabled={deviceStore.connecting || !deviceStore.webBluetoothSupported}
					onclick={handlePairBluetooth}
					class="px-3.5 py-2 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-semibold cursor-pointer transition-colors disabled:opacity-45 whitespace-nowrap"
				>
					{deviceStore.connectingTarget === 'ble' ? 'Pairing BLE…' : 'Pair Bluetooth'}
				</button>

				<button
					type="button"
					disabled={deviceStore.connecting}
					onclick={handleAttachUsb}
					class="px-3.5 py-2 rounded-xl border border-outline-variant/70 bg-surface-container hover:border-primary/50 text-on-surface cursor-pointer transition-colors disabled:opacity-45 whitespace-nowrap"
				>
					{deviceStore.connectingTarget === 'local' ? 'Probing USB…' : 'Try USB-C Agent'}
				</button>
			</div>

			{#if deviceStore.bluetoothAvailable === false}
				<button
					type="button"
					onclick={() => deviceStore.checkBluetoothAvailability()}
					class="w-full px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container-lowest hover:border-primary/40 text-[11px] font-mono text-on-surface-variant hover:text-primary cursor-pointer transition-colors"
				>
					Recheck Bluetooth Adapter
				</button>
			{/if}

			<div class="pt-3 border-t border-outline-variant/40 flex flex-wrap items-center justify-between gap-2 text-[11px]">
				<label class="inline-flex items-center gap-2 text-on-surface-variant cursor-pointer select-none">
					<input
						type="checkbox"
						bind:checked={dontAskAgain}
						class="rounded border-outline-variant/70 bg-surface-container-lowest text-primary focus:ring-0"
					/>
					<span>Don't ask again</span>
				</label>

				<button
					type="button"
					onclick={handleDismiss}
					class="px-3 py-1 rounded-lg border border-outline-variant/60 bg-surface-container hover:text-on-surface text-on-surface-variant font-mono cursor-pointer transition-colors"
				>
					{dontAskAgain ? 'Dismiss & Remember' : 'Later'}
				</button>
			</div>
		</div>
	</div>
{/if}
