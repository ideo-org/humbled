<script lang="ts">
	import type { Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { fly } from 'svelte/transition';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';

	interface Props {
		title: string;
		subtitle?: string;
		badge?: string;
		focused?: boolean;
		onClose?: () => void;
		headerRight?: Snippet;
		children: Snippet;
	}

	let {
		title,
		subtitle,
		badge,
		focused = false,
		onClose,
		headerRight,
		children
	}: Props = $props();

	const liveBadge = $derived(
		badge ?? (deviceStore.isConnected ? deviceStore.transportBadge : 'UNPAIRED')
	);

	function handleClose() {
		if (onClose) {
			onClose();
			return;
		}
		if (focused) {
			goto('/');
		} else {
			desktopStore.minimize();
		}
	}
</script>

<section
	in:fly={{ y: 8, duration: 180 }}
	aria-label={title}
	class="w-full rounded-2xl bg-surface-container-low/95 backdrop-blur-xl border border-outline-variant/75 shadow-[0_24px_64px_rgba(0,0,0,0.45)] overflow-hidden flex flex-col transition-all duration-200"
>
	<!-- macOS Window Titlebar -->
	<div class="bg-surface-container-lowest/95 border-b border-outline-variant/60 px-4 py-2.5 flex items-center justify-between gap-3 select-none">
		<!-- Traffic Lights -->
		<div class="flex items-center gap-2 shrink-0">
			<button
				type="button"
				onclick={handleClose}
				title={focused ? 'Return to Overview' : 'Show Desktop'}
				aria-label={focused ? 'Close and return to Overview' : 'Close to Desktop'}
				class="w-3 h-3 rounded-full bg-[#ff5f57] hover:brightness-110 transition-all cursor-pointer border border-black/20"
			></button>
			<button
				type="button"
				onclick={() => (focused ? goto('/') : desktopStore.minimize())}
				title="Minimize to Desktop"
				aria-label="Minimize to Desktop"
				class="w-3 h-3 rounded-full bg-[#febc2e] hover:brightness-110 transition-all cursor-pointer border border-black/20"
			></button>
			<span
				title="Maximized"
				aria-hidden="true"
				class="w-3 h-3 rounded-full bg-[#28c840] border border-black/20 opacity-85"
			></span>
		</div>

		<!-- Centered Window Title -->
		<div class="min-w-0 flex items-center gap-2 text-center truncate">
			<span class="text-xs sm:text-[13px] font-semibold text-on-surface truncate">{title}</span>
			{#if subtitle}
				<span class="hidden sm:inline text-[11px] font-mono text-on-surface-variant truncate">
					— {subtitle}
				</span>
			{/if}
		</div>

		<!-- Right Transport / Status Pill -->
		<div class="flex items-center gap-2 shrink-0">
			{#if headerRight}
				{@render headerRight()}
			{:else}
				<button
					type="button"
					onclick={() => deviceStore.openConnectModal()}
					class="inline-flex items-center gap-1.5 px-2 py-0.5 rounded-md border text-[10px] font-mono uppercase tracking-wider cursor-pointer transition-colors {deviceStore.isConnected
						? deviceStore.mode === 'wasm'
							? 'border-[var(--color-wasm-border)] bg-[var(--color-wasm-bg)] text-[var(--color-wasm)]'
							: 'border-primary/40 bg-primary/10 text-primary'
						: 'border-outline-variant/70 bg-surface-container text-on-surface-variant hover:border-primary/40'}"
				>
					<span
						class="w-1.5 h-1.5 rounded-full {deviceStore.isConnected
							? deviceStore.mode === 'wasm'
								? 'bg-[var(--color-wasm)]'
								: 'bg-primary'
							: 'bg-outline'}"
					></span>
					<span>{liveBadge}</span>
				</button>
			{/if}
		</div>
	</div>

	<!-- Window Body -->
	<div class="p-4 sm:p-6">
		{@render children()}
	</div>
</section>
