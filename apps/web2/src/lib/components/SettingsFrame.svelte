<script lang="ts">
	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import Icon, { type IconName } from './Icon.svelte';
	import WindowFrame from './WindowFrame.svelte';

	interface Props {
		title?: string;
		subtitle?: string;
		children: Snippet;
	}

	let { title = 'Settings.app', subtitle = 'Transport & Policy', children }: Props = $props();

	const sections: { href: string; label: string; icon: IconName; desc: string }[] = [
		{ href: '/settings/about', label: 'About Humbled', icon: 'verified', desc: 'Motivation & 1P* papers' },
		{ href: '/settings', label: 'Policy & Relay', icon: 'sliders', desc: 'Endpoint & 1P* rules' },
		{ href: '/settings/usb', label: 'USB-C Direct', icon: 'usb', desc: 'CDC-ACM serial' },
		{ href: '/settings/esp32', label: 'ESP32 Bridge', icon: 'bluetooth', desc: 'BLE / SPIFFS relay' }
	];
</script>

<WindowFrame {title} {subtitle}>
	<div class="grid grid-cols-1 md:grid-cols-12 gap-6 items-start">
		<!-- macOS System Settings Sidebar -->
		<aside
			aria-label="System Settings Sections"
			class="md:col-span-3 rounded-xl bg-surface-container-lowest/80 border border-outline-variant/60 p-3 flex flex-col gap-1.5"
		>
			<div class="px-2.5 py-1.5 text-[10px] font-mono uppercase tracking-[0.18em] text-on-surface-variant">
				Hardware &amp; Transport
			</div>

			{#each sections as item (item.href)}
				{@const active = page.url.pathname === item.href}
				<a
					href={item.href}
					aria-current={active ? 'page' : undefined}
					class="px-3 py-2.5 rounded-lg border transition-colors flex items-center gap-2.5 {active
						? 'bg-primary/12 border-primary/45 text-primary'
						: 'border-transparent text-on-surface-variant hover:bg-surface-container hover:text-on-surface'}"
				>
					<Icon name={item.icon} class="w-4 h-4 shrink-0" />
					<div class="min-w-0">
						<div class="text-xs font-semibold leading-tight truncate">{item.label}</div>
						<div class="text-[10px] font-mono opacity-75 truncate">{item.desc}</div>
					</div>
				</a>
			{/each}

			<div class="mt-2 pt-2.5 border-t border-outline-variant/50 px-1 space-y-2">
				<button
					type="button"
					onclick={() => deviceStore.openConnectModal()}
					class="w-full px-3 py-2 rounded-lg border border-outline-variant/70 bg-surface-container hover:border-primary/50 text-[11px] font-mono text-on-surface flex items-center justify-between gap-2 cursor-pointer transition-colors"
				>
					<span class="truncate">
						{deviceStore.isConnected ? (deviceStore.deviceName || deviceStore.transportBadge) : 'Device Picker'}
					</span>
					<span class="text-primary shrink-0">{deviceStore.isConnected ? deviceStore.transportBadge : 'Pair'}</span>
				</button>
			</div>
		</aside>

		<!-- Active Settings Pane -->
		<div class="md:col-span-9 min-w-0">
			{@render children()}
		</div>
	</div>
</WindowFrame>
