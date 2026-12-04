<script lang="ts">
	import AppIcon from '#lib/components/AppIcon.svelte';
	import BaoSandboxPanel from '#lib/components/BaoSandboxPanel.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import WindowFrame from '#lib/components/WindowFrame.svelte';
	import { deviceStore } from '#lib/stores/device.svelte.js';

	const isHardwareAttached = $derived(
		deviceStore.mode === 'ble' || (deviceStore.mode === 'local' && deviceStore.hardwareAttached)
	);
	const isUnsupportedSoftware = $derived(
		deviceStore.mode === 'wasm' || (deviceStore.mode === 'local' && !deviceStore.hardwareAttached)
	);

	const windowSubtitle = $derived(
		isHardwareAttached
			? deviceStore.mode === 'ble'
				? 'Physical BLE GATT Lab'
				: 'USB-C Hardware Lab'
			: isUnsupportedSoftware
				? 'Software Mode — No Physical Silicon'
				: 'Connect Hardware Device'
	);

	const windowBadge = $derived(
		isHardwareAttached
			? deviceStore.transportBadge
			: isUnsupportedSoftware
				? '⊘ NO SILICON'
				: '⊘ NO DEVICE'
	);
</script>

<svelte:head>
	<title>Humbled — Sandbox-Bao.app (Physical Baochip Lab)</title>
</svelte:head>

<WindowFrame title="Sandbox-Bao.app" subtitle={windowSubtitle} badge={windowBadge}>
	<div class="space-y-6">
		<div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 border-b border-outline-variant/40 pb-4">
			<div class="flex items-start gap-3.5">
				<AppIcon kind="sandbox-bao" size="lg" active={isHardwareAttached} forbidden={!isHardwareAttached} />
				<div class="space-y-1">
					<div class="inline-flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
						<Icon name="developer_board" class="w-3.5 h-3.5" />
						<span>Baochip-1x Dabao Physical Hardware Sandbox</span>
					</div>
					<h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-on-surface">
						Sandbox-Bao.app
					</h2>
					<p class="text-xs sm:text-sm text-on-surface-variant max-w-2xl">
						Dedicated hardware instrumentation console for attached Baochip Dabao silicon via Wireless BLE GATT or USB-C local bridge.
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

		{#if isHardwareAttached}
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
							{isUnsupportedSoftware ? 'Unsupported Device Connected' : 'Connect Hardware Device'}
						</span>
					</div>

					<h3 class="text-lg sm:text-xl font-bold text-on-surface tracking-tight">
						{#if isUnsupportedSoftware}
							Sandbox-Bao.app requires physical Baochip silicon.
						{:else}
							Connect a Baochip Dabao device to open Sandbox-Bao.app.
						{/if}
					</h3>

					<p class="text-xs sm:text-sm text-on-surface-variant leading-relaxed max-w-lg mx-auto">
						{#if isUnsupportedSoftware}
							Currently connected to
							<strong class="text-on-surface font-mono">{deviceStore.deviceName || 'Software Enclave'}</strong>
							without physical Baochip Dabao silicon attached. Pair an ESP32 BLE GATT bridge or attach Baochip over USB-C with
							<code class="font-mono text-on-surface">humbled-signer --hardware</code>, or use
							<strong class="text-on-surface font-mono">Sandbox.app</strong> for software simulation.
						{:else}
							No physical hardware bridge is currently paired. Pair your ESP32 BLE GATT bridge or attach over USB-C with
							<code class="font-mono text-on-surface">humbled-agent</code>, or explore the in-browser Rust WASM simulator in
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
						{isUnsupportedSoftware ? 'Switch to Hardware Device' : 'Connect Hardware Device'}
					</button>
					<a
						href="/sandbox"
						class="px-4 py-2.5 rounded-xl border border-outline-variant/70 bg-surface-container hover:bg-surface-container-high text-on-surface transition-colors whitespace-nowrap"
					>
						Open Sandbox.app (WASM) →
					</a>
				</div>
			</section>
		{/if}
	</div>
</WindowFrame>
