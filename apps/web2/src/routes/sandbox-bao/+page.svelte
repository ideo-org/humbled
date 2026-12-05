<script lang="ts">
	import AppIcon from '#lib/components/AppIcon.svelte';
	import BaoSandboxPanel from '#lib/components/BaoSandboxPanel.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import WindowFrame from '#lib/components/WindowFrame.svelte';
	import { deviceStore } from '#lib/stores/device.svelte.js';

	const isUsbHardwareAttached = $derived(
		deviceStore.mode === 'local' && deviceStore.hardwareAttached
	);
	const isDevBaoSimulator = $derived(deviceStore.mode === 'simulator');
	const isBaoLabReady = $derived(deviceStore.isLocalRelay);
	const isBleConnected = $derived(deviceStore.mode === 'ble');
	const isUnsupportedSoftware = $derived(deviceStore.mode === 'wasm');

	const windowSubtitle = $derived(
		isUsbHardwareAttached
			? 'USB-C Hardware Lab'
			: isDevBaoSimulator
				? 'Dev Baochip Simulator Lab (DabaoEnclave)'
				: isBleConnected
					? 'Disabled Over BLE — USB-C or Simulator Required'
					: isUnsupportedSoftware
						? 'Browser WASM Mode — Run `humbled simulator`'
						: 'Connect USB-C Hardware or Start `humbled simulator`'
	);

	const windowBadge = $derived(
		isUsbHardwareAttached
			? deviceStore.transportBadge
			: isDevBaoSimulator
				? 'DEV BAO SIM'
				: isBleConnected
					? '⊘ USB-C REQUIRED'
					: isUnsupportedSoftware
						? '⊘ WASM ONLY'
						: '⊘ NO DEVICE'
	);
</script>

<svelte:head>
	<title>Humbled — Sandbox-Bao.app (Physical Baochip USB-C Lab)</title>
</svelte:head>

<WindowFrame title="Sandbox-Bao.app" subtitle={windowSubtitle} badge={windowBadge}>
	<div class="space-y-6">
		<div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 border-b border-outline-variant/40 pb-4">
			<div class="flex items-start gap-3.5">
				<AppIcon kind="sandbox-bao" size="lg" active={isBaoLabReady} forbidden={!isBaoLabReady} />
				<div class="space-y-1">
					<div class="inline-flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
						<Icon name="developer_board" class="w-3.5 h-3.5" />
						<span>Baochip-1x Dabao Physical USB-C Sandbox</span>
					</div>
					<h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-on-surface">
						Sandbox-Bao.app
					</h2>
					<p class="text-xs sm:text-sm text-on-surface-variant max-w-2xl">
						Dedicated hardware instrumentation &amp; glitch/tamper fault-injection console for physical Baochip Dabao silicon connected via direct USB-C (<code class="font-mono text-on-surface">humbled-signer --hardware</code>). Disabled over BLE and software modes.
					</p>
				</div>
			</div>

			<a
				href="/sandbox"
				class="px-3.5 py-2 rounded-lg border border-outline-variant/60 bg-surface-container-low hover:bg-surface-container text-xs font-mono text-on-surface flex items-center gap-2 transition-colors self-start sm:self-auto whitespace-nowrap"
			>
				<span>Open Sandbox.app (WASM) →</span>
			</a>
		</div>

		{#if isBaoLabReady}
			<BaoSandboxPanel />
		{:else}
			<section
				data-testid="sandbox-bao-prohibited"
				class="rounded-2xl border border-outline-variant/70 bg-surface-container-low/95 p-6 sm:p-10 shadow-xl max-w-2xl mx-auto text-center space-y-5"
			>
				<div class="flex justify-center">
					<AppIcon kind="sandbox-bao" size="lg" forbidden={true} class="scale-125" />
				</div>

				<div class="space-y-2">
					<div class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full border border-outline-variant/70 bg-surface-container text-[11px] font-mono uppercase tracking-wider text-on-surface-variant">
						<span>⊘</span>
						<span>
							{isBleConnected
								? 'USB-C Required · BLE Insufficient'
								: isUnsupportedSoftware
									? 'Unsupported Device Connected'
									: 'Connect Hardware Device'}
						</span>
					</div>

					<h3 class="text-lg sm:text-xl font-bold text-on-surface tracking-tight">
						{#if isBleConnected}
							Sandbox-Bao.app is disabled over Bluetooth LE.
						{:else if isUnsupportedSoftware}
							Sandbox-Bao.app requires physical Baochip silicon over USB-C.
						{:else}
							Connect a Baochip Dabao device via USB-C to open Sandbox-Bao.app.
						{/if}
					</h3>

					<p class="text-xs sm:text-sm text-on-surface-variant leading-relaxed max-w-lg mx-auto">
						{#if isBleConnected}
							Currently connected over Wireless BLE GATT (<strong class="text-on-surface font-mono">{deviceStore.deviceName || 'Humbled-ESP32-BLE'}</strong>). Over BLE radio (<code class="font-mono text-on-surface">esp32-ble-bridge</code>), only <code class="font-mono text-on-surface">OP_SIGN</code> and read-only PING/OWC checks are exposed — glitch attacks, active mesh tamper triggers, and fault injection require a direct USB-C connection with <code class="font-mono text-on-surface">humbled-signer --hardware</code>.
						{:else if isUnsupportedSoftware}
							Currently connected to
							<strong class="text-on-surface font-mono">{deviceStore.deviceName || 'Software Enclave'}</strong>
							without physical Baochip Dabao USB-C silicon attached. Attach Baochip over USB-C with
							<code class="font-mono text-on-surface">humbled-signer --hardware</code>, or use
							<strong class="text-on-surface font-mono">Sandbox.app</strong> for 1P* software challenge simulation.
						{:else}
							No physical USB-C Baochip bridge is currently attached. Connect Baochip Dabao over USB-C with
							<code class="font-mono text-on-surface">humbled-agent</code>, or explore 1P* challenge flows in
							<strong class="text-on-surface font-mono">Sandbox.app</strong>.
						{/if}
					</p>
				</div>

				<div class="flex flex-wrap items-center justify-center gap-3 pt-1 font-mono text-xs">
					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						class="px-5 py-2.5 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-semibold cursor-pointer transition-colors whitespace-nowrap"
					>
						{isBleConnected || isUnsupportedSoftware ? 'Switch to USB-C Hardware' : 'Connect USB-C Hardware'}
					</button>
					<a
						href="/sandbox"
						class="px-4 py-2.5 rounded-xl border border-outline-variant/70 bg-surface-container hover:bg-surface-container-high text-on-surface transition-colors whitespace-nowrap"
					>
						Open Sandbox.app (1P* Sim) →
					</a>
				</div>
			</section>
		{/if}
	</div>
</WindowFrame>
