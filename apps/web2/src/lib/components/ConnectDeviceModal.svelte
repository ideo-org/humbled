<script lang="ts">
	import { fade, fly } from 'svelte/transition';
	import { deviceStore } from '../stores/device.svelte.js';
	import { relayStore } from '../stores/relay.svelte.js';
	import Icon from './Icon.svelte';

	let customRelayUrl = $state(relayStore.apiBase || 'http://127.0.0.1:9999');
	let showSwitchOptions = $state(false);
	let copied = $state(false);

	let prevModalOpen = false;

	$effect(() => {
		const isOpen = deviceStore.modalOpen;
		if (isOpen && !prevModalOpen) {
			showSwitchOptions = !deviceStore.isConnected;
			if (relayStore.apiBase) {
				customRelayUrl = relayStore.apiBase;
			}
		}
		prevModalOpen = isOpen;
	});

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape' && deviceStore.modalOpen) {
			deviceStore.closeConnectModal();
		}
	}

	async function handleConnectWebHid() {
		const ok = await deviceStore.connectWebHid();
		if (ok) {
			showSwitchOptions = false;
			deviceStore.closeConnectModal();
		}
	}

	async function handleConnectBle() {
		const ok = await deviceStore.connectBle();
		if (ok) {
			showSwitchOptions = false;
			deviceStore.closeConnectModal();
		}
	}

	async function handleConnectBleSim() {
		const ok = await deviceStore.connectBleSimulator();
		if (ok) {
			showSwitchOptions = false;
			deviceStore.closeConnectModal();
		}
	}

	async function handleConnectLocal(url?: string) {
		const ok = await deviceStore.connectLocal(url);
		if (ok) {
			showSwitchOptions = false;
			deviceStore.closeConnectModal();
		}
	}

	async function handleConnectSimulator(url?: string) {
		const ok = await deviceStore.connectSimulator(url);
		if (ok) {
			showSwitchOptions = false;
			deviceStore.closeConnectModal();
		}
	}

	async function handleConnectWasm() {
		const ok = await deviceStore.connectWasm();
		if (ok) {
			showSwitchOptions = false;
			deviceStore.closeConnectModal();
		}
	}

	function copyAuthorizedKey() {
		const val = deviceStore.authorizedKeysLine || deviceStore.fingerprint;
		if (!val) return;
		navigator.clipboard.writeText(val);
		copied = true;
		setTimeout(() => {
			copied = false;
		}, 1800);
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if deviceStore.modalOpen}
	<div
		transition:fade={{ duration: 150 }}
		class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/75 backdrop-blur-md"
		role="dialog"
		aria-modal="true"
		aria-label="Humbled Device Connection"
	>
		<button
			type="button"
			aria-label="Close modal backdrop"
			class="fixed inset-0 cursor-default"
			onclick={() => deviceStore.closeConnectModal()}
		></button>

		<div
			in:fly={{ y: 14, duration: 220 }}
			class="relative z-10 w-full max-w-lg rounded-2xl border border-outline-variant/70 bg-surface-container-low shadow-2xl overflow-hidden"
		>
			<!-- Modal Header -->
			<div class="flex items-center justify-between px-6 py-4 border-b border-outline-variant/50 bg-surface-container-lowest">
				<div class="flex items-center gap-2.5">
					<div class="h-8 w-8 rounded-lg bg-primary/15 border border-primary/40 flex items-center justify-center text-primary">
						<Icon name={deviceStore.mode === 'ble' ? 'bluetooth' : 'developer_board'} class="w-4 h-4" />
					</div>
					<div>
						<h2 class="text-sm font-bold text-on-surface tracking-tight">
							{deviceStore.isConnected && !showSwitchOptions
								? 'Connected Humbled Device'
								: 'Connect Humbled Device'}
						</h2>
						<p class="text-[11px] font-mono text-on-surface-variant">
							{deviceStore.isConnected && !showSwitchOptions
								? `${deviceStore.transportBadge} • ${deviceStore.statusText}`
								: 'Choose how to connect your enclave or simulator'}
						</p>
					</div>
				</div>

				<button
					type="button"
					onclick={() => deviceStore.closeConnectModal()}
					aria-label="Close connection modal"
					class="w-8 h-8 rounded-lg border border-outline-variant/60 bg-surface-container hover:border-primary/40 text-on-surface-variant hover:text-on-surface flex items-center justify-center cursor-pointer transition-colors"
				>
					<Icon name="close" class="w-4 h-4" />
				</button>
			</div>

			<div class="p-6 space-y-4 max-h-[82vh] overflow-y-auto">
				{#if deviceStore.error}
					<div class="p-3 rounded-xl border border-error/40 bg-error-container/25 text-xs font-mono text-error">
						{deviceStore.error}
					</div>
				{/if}

				{#if deviceStore.isConnected && !showSwitchOptions}
					<!-- Connected dApp Account-Style View -->
					<div class="rounded-xl border border-primary/35 bg-surface-container-lowest p-4 space-y-3">
						<div class="flex items-center justify-between gap-2">
							<div class="flex items-center gap-2 min-w-0">
								<span
									class="h-2.5 w-2.5 rounded-full shrink-0 {deviceStore.statusText === 'TAMPERED'
										? 'bg-error'
										: deviceStore.mode === 'wasm'
											? 'bg-amber-400 animate-pulse'
											: 'bg-primary animate-pulse'}"
								></span>
								<span class="font-mono text-xs font-bold text-on-surface truncate">
									{deviceStore.deviceName}
								</span>
							</div>
							<span
								class="px-2 py-0.5 rounded-full text-[10px] font-mono font-bold uppercase border {deviceStore.mode === 'wasm'
									? 'bg-[var(--color-wasm-bg)] text-[var(--color-wasm)] border-[var(--color-wasm-border)]'
									: 'bg-primary/15 text-primary border-primary/40'}"
							>
								{deviceStore.transportBadge}
							</span>
						</div>

						<div class="grid grid-cols-2 gap-2.5 text-xs font-mono">
							<div class="p-2.5 rounded-lg bg-surface-container border border-outline-variant/40">
								<span class="block text-[10px] uppercase text-on-surface-variant">Dabao Status</span>
								<span class="font-bold {deviceStore.dabaoOnline ? 'text-primary' : 'text-[var(--color-wasm)]'}">
									{deviceStore.statusText}
								</span>
							</div>
							<div class="p-2.5 rounded-lg bg-surface-container border border-outline-variant/40">
								<span class="block text-[10px] uppercase text-on-surface-variant">OWC Counter</span>
								<span class="font-bold text-on-surface tabular-nums">
									{deviceStore.owcCounter !== null ? `#${deviceStore.owcCounter}` : '—'}
								</span>
							</div>
						</div>

						{#if deviceStore.fingerprint || deviceStore.authorizedKeysLine}
							<div class="p-3 rounded-lg bg-surface-container border border-outline-variant/40 space-y-1.5 font-mono text-xs">
								<div class="flex items-center justify-between text-[10px] uppercase text-on-surface-variant">
									<span>{deviceStore.isSimulated ? 'Simulated Identity' : 'Hardware Ed25519 Key'}</span>
									<button
										type="button"
										onclick={copyAuthorizedKey}
										class="text-primary hover:underline cursor-pointer"
									>
										{copied ? 'Copied!' : 'Copy SSH Key'}
									</button>
								</div>
								{#if deviceStore.fingerprint}
									<div class="text-primary truncate select-all">{deviceStore.fingerprint}</div>
								{/if}
								{#if deviceStore.authorizedKeysLine}
									<div class="text-[10px] text-on-surface-variant break-all line-clamp-2 select-all">
										{deviceStore.authorizedKeysLine}
									</div>
								{/if}
							</div>
						{/if}

						{#if deviceStore.firmwareVersion}
							<div class="text-[11px] font-mono text-outline flex justify-between">
								<span>Firmware / Target</span>
								<span class="text-on-surface-variant">{deviceStore.firmwareVersion}</span>
							</div>
						{/if}
					</div>

					{#if deviceStore.mode === 'wasm'}
						<div class="p-3 rounded-xl border border-amber-500/45 bg-amber-500/20 text-[11px] font-mono text-amber-100 leading-relaxed">
							<strong>Simulation Mode:</strong> Running the Rust enclave compiled to WebAssembly in browser RAM. Great for testing 1P* visual challenges and WASM signing — connect USB-C for real Baochip hardware SSH &amp; silicon fault labs.
						</div>
					{/if}

					<div class="grid grid-cols-1 sm:grid-cols-3 gap-2.5 pt-1 font-mono text-xs">
						<button
							type="button"
							onclick={() => deviceStore.refresh()}
							class="py-2.5 px-3 rounded-xl border border-outline-variant/60 bg-surface-container hover:border-primary/40 text-on-surface flex items-center justify-center gap-1.5 cursor-pointer transition-colors"
						>
							<Icon name="refresh" class="w-3.5 h-3.5 text-primary" />
							<span>Re-probe</span>
						</button>
						<button
							type="button"
							onclick={() => (showSwitchOptions = true)}
							class="py-2.5 px-3 rounded-xl border border-outline-variant/60 bg-surface-container hover:border-primary/40 text-on-surface flex items-center justify-center gap-1.5 cursor-pointer transition-colors"
						>
							<Icon name="tune" class="w-3.5 h-3.5 text-primary" />
							<span>Switch</span>
						</button>
						<button
							type="button"
							onclick={() => {
								deviceStore.disconnect();
								deviceStore.closeConnectModal();
							}}
							class="py-2.5 px-3 rounded-xl border border-error/45 bg-error-container/30 hover:bg-error-container/50 text-error font-semibold flex items-center justify-center gap-1.5 cursor-pointer transition-colors"
						>
							<Icon name="power" class="w-3.5 h-3.5" />
							<span>Disconnect</span>
						</button>
					</div>
				{:else}
					<!-- 3 Transport Options (dApp Wallet Picker Style) -->
					<div class="space-y-3">
						<!-- Option 1: Wireless BLE -->
						<div
							class="w-full p-4 rounded-xl border text-left transition-all {deviceStore.mode === 'ble'
								? 'border-primary bg-primary/10'
								: 'border-primary/40 bg-surface-container-lowest hover:border-primary hover:bg-surface-container'}"
						>
							<div class="flex items-start justify-between gap-3">
								<div class="flex items-start gap-3">
									<div class="h-10 w-10 rounded-xl bg-primary/15 border border-primary/40 flex items-center justify-center text-primary shrink-0">
										<Icon name="bluetooth" class="w-5 h-5" />
									</div>
									<div class="space-y-1">
										<div class="flex items-center gap-2">
											<span class="font-semibold text-sm text-on-surface">
												Wireless BLE (ESP32 Bridge)
											</span>
											<span class="px-2 py-0.5 rounded-full bg-primary/15 border border-primary/35 text-primary font-mono text-[10px] font-bold uppercase">
												Hardware
											</span>
										</div>
										<p class="text-xs text-on-surface-variant leading-relaxed">
											{deviceStore.webBluetoothSupported
												? 'Pair wirelessly via Chrome Web Bluetooth to Humbled-ESP32-BLE, or use ESP32 BLE Simulator.'
												: 'Use ESP32 BLE Simulator on localhost:8080, or Chrome / Edge for Web Bluetooth.'}
										</p>
									</div>
								</div>
								<div class="flex items-center gap-2 shrink-0 self-center">
									<button
										type="button"
										disabled={deviceStore.connecting}
										onclick={handleConnectBleSim}
										class="px-2.5 py-1.5 rounded-lg border border-primary/40 bg-primary/10 hover:bg-primary/20 font-mono text-xs font-semibold text-primary cursor-pointer transition-colors"
									>
										BLE Sim
									</button>
									<button
										type="button"
										disabled={!deviceStore.webBluetoothSupported || deviceStore.connecting}
										onclick={handleConnectBle}
										class="px-3 py-1.5 rounded-lg bg-primary text-on-primary font-mono text-xs font-semibold cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
									>
										{deviceStore.connectingTarget === 'ble' ? 'Pairing...' : 'Pair →'}
									</button>
								</div>
							</div>
						</div>

						<!-- Option 2: USB-C Hardware (Strict Physical Baochip Only) -->
						<div class="p-4 rounded-xl border border-outline-variant/60 bg-surface-container-lowest space-y-3">
							<div class="flex items-start justify-between gap-3">
								<div class="flex items-start gap-3">
									<div class="h-10 w-10 rounded-xl bg-surface-container border border-outline-variant/60 flex items-center justify-center text-primary shrink-0">
										<Icon name="usb" class="w-5 h-5" />
									</div>
									<div class="space-y-1">
										<div class="flex items-center gap-2">
											<span class="font-semibold text-sm text-on-surface">
												USB-C Hardware (Baochip Dabao)
											</span>
											<span class="px-2 py-0.5 rounded-full bg-surface-container border border-outline-variant/60 text-on-surface-variant font-mono text-[10px] uppercase">
												Direct Silicon
											</span>
										</div>
										<p class="text-xs text-on-surface-variant leading-relaxed">
											Wired USB-C connection: use <strong class="text-on-surface">Direct WebHID</strong> (browser-only, no daemon) or <strong class="text-on-surface">Local Daemon</strong> (<code class="font-mono text-on-surface">humbled start</code>, required for OpenSSH).
										</p>
									</div>
								</div>
								<div class="flex items-center gap-2 shrink-0 self-center">
									{#if deviceStore.webHidSupported}
										<button
											type="button"
											disabled={deviceStore.connecting}
											onclick={handleConnectWebHid}
											title="Connect directly from browser via WebHID (no humbled daemon needed)"
											class="px-3 py-1.5 rounded-lg bg-primary/15 hover:bg-primary/25 border border-primary/50 font-mono text-xs font-semibold text-primary cursor-pointer transition-colors"
										>
											{deviceStore.connectingTarget === 'webhid' ? 'Pairing HID...' : 'Direct WebHID'}
										</button>
									{/if}
									<button
										type="button"
										disabled={deviceStore.connecting}
										onclick={() => handleConnectLocal(undefined)}
										title="Connect via local humbled daemon (required for OpenSSH)"
										class="px-3 py-1.5 rounded-lg bg-surface-container hover:bg-primary-container hover:text-on-primary-container border border-outline-variant/70 font-mono text-xs font-semibold text-on-surface cursor-pointer transition-colors"
									>
										{deviceStore.connectingTarget === 'local' ? 'Probing...' : 'Local Daemon'}
									</button>
								</div>
							</div>

							<form
								onsubmit={(e) => {
									e.preventDefault();
									void handleConnectLocal(customRelayUrl);
								}}
								class="flex gap-2 pt-1"
							>
								<input
									type="text"
									bind:value={customRelayUrl}
									placeholder="http://127.0.0.1:44556"
									aria-label="Local agent or ESP32 bridge URL"
									class="flex-1 px-3 py-1.5 rounded-lg bg-surface-container border border-outline-variant/60 font-mono text-xs text-on-surface focus:outline-none focus:border-primary"
								/>
								<button
									type="submit"
									disabled={deviceStore.connecting}
									class="px-3 py-1.5 rounded-lg border border-primary/40 bg-primary/10 hover:bg-primary/20 text-primary font-mono text-xs font-semibold cursor-pointer transition-colors"
								>
									Connect
								</button>
							</form>
						</div>

						<!-- Option 3: Baochip Simulator (Explicit Local Dev Simulator) -->
						<button
							type="button"
							disabled={deviceStore.connecting}
							onclick={() => handleConnectSimulator(undefined)}
							class="w-full p-4 rounded-xl border text-left transition-all cursor-pointer disabled:opacity-50 group {deviceStore.mode === 'simulator'
								? 'border-primary bg-primary/10'
								: 'border-outline-variant/60 bg-surface-container-lowest hover:border-primary/50 hover:bg-surface-container'}"
						>
							<div class="flex items-start justify-between gap-3">
								<div class="flex items-start gap-3">
									<div class="h-10 w-10 rounded-xl bg-surface-container border border-outline-variant/60 flex items-center justify-center text-primary shrink-0">
										<Icon name="terminal" class="w-5 h-5" />
									</div>
									<div class="space-y-1">
										<div class="flex flex-wrap items-center gap-2">
											<span class="font-semibold text-sm text-on-surface group-hover:text-primary transition-colors">
												Baochip Simulator (Local Dev)
											</span>
											<span class="px-2 py-0.5 rounded-full bg-surface-container border border-outline-variant/60 text-on-surface-variant font-mono text-[10px] font-bold uppercase">
												Dev Sim
											</span>
										</div>
										<p class="text-xs text-on-surface-variant leading-relaxed">
											Connect to <code class="font-mono text-on-surface">humbled simulator</code> (<code class="font-mono text-on-surface">DabaoEnclave</code>). Opens setup assistant if not running.
										</p>
									</div>
								</div>
								<span class="font-mono text-xs text-primary font-semibold shrink-0 self-center">
									{deviceStore.connectingTarget === 'simulator' ? 'Checking...' : 'Connect →'}
								</span>
							</div>
						</button>

						<!-- Option 4: Browser WASM Enclave Emulator -->
						<button
							type="button"
							disabled={deviceStore.connecting}
							onclick={handleConnectWasm}
							class="w-full p-4 rounded-xl border text-left transition-all cursor-pointer disabled:opacity-50 group {deviceStore.mode === 'wasm'
								? 'border-amber-400/70 bg-amber-500/10'
								: 'border-outline-variant/60 bg-surface-container-lowest hover:border-amber-400/60 hover:bg-surface-container'}"
						>
							<div class="flex items-start justify-between gap-3">
								<div class="flex items-start gap-3">
									<div class="h-10 w-10 rounded-xl bg-[var(--color-wasm-bg)] border border-[var(--color-wasm-border)] flex items-center justify-center text-[var(--color-wasm)] shrink-0">
										<Icon name="developer_board" class="w-5 h-5" />
									</div>
									<div class="space-y-1">
										<div class="flex flex-wrap items-center gap-2">
											<span class="font-semibold text-sm text-on-surface group-hover:text-[var(--color-wasm)] transition-colors">
												Browser Enclave Emulator (WASM)
											</span>
											<span class="px-2 py-0.5 rounded-full bg-[var(--color-wasm-bg)] border border-[var(--color-wasm-border)] text-[var(--color-wasm)] font-mono text-[10px] font-bold uppercase">
												Sandbox Only
											</span>
										</div>
										<p class="text-xs text-on-surface-variant leading-relaxed">
											Runs the Rust signer, multi-round 1P* engine, &amp; Ed25519 challenge flow directly in WebAssembly RAM — zero hardware required.
										</p>
									</div>
								</div>
								<span class="font-mono text-xs text-[var(--color-wasm)] font-semibold shrink-0 self-center">
									{deviceStore.connectingTarget === 'wasm' ? 'Loading...' : 'Launch →'}
								</span>
							</div>
						</button>
					</div>

					{#if !deviceStore.isConnected}
						<div class="pt-2 flex flex-wrap justify-between items-center gap-2 border-t border-outline-variant/40 text-xs font-mono">
							<button
								type="button"
								onclick={() => deviceStore.openAssistant()}
								class="text-primary hover:underline cursor-pointer"
							>
								Open Bluetooth Setup Assistant…
							</button>
							{#if deviceStore.assistantDismissed}
								<button
									type="button"
									onclick={() => {
										deviceStore.resetAssistantPreference();
										deviceStore.openAssistant();
									}}
									class="text-on-surface-variant hover:text-on-surface cursor-pointer"
								>
									Re-enable Startup Prompt
								</button>
							{/if}
						</div>
					{:else}
						<div class="pt-2 flex justify-between items-center border-t border-outline-variant/40 text-xs font-mono">
							<button
								type="button"
								onclick={() => (showSwitchOptions = false)}
								class="text-on-surface-variant hover:text-on-surface cursor-pointer"
							>
								← Back to connected device
							</button>
							<button
								type="button"
								onclick={() => {
									deviceStore.disconnect();
									deviceStore.closeConnectModal();
								}}
								class="text-error hover:underline cursor-pointer"
							>
								Disconnect current
							</button>
						</div>
					{/if}
				{/if}
			</div>
		</div>
	</div>
{/if}
