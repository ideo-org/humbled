<script lang="ts">
	import { fade, scale } from 'svelte/transition';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import { paletteStore } from '#lib/stores/palette.svelte.js';
	import AppIcon, { type AppIconKind } from './AppIcon.svelte';

	let search = $state('');

	interface LaunchItem {
		href?: string;
		label: string;
		subtitle: string;
		icon: AppIconKind;
		isBao?: boolean;
		isActivity?: boolean;
		isOnboarding?: boolean;
		action?: () => void;
	}

	const baoForbidden = $derived(!deviceStore.isLocalRelay);
	const activityForbidden = $derived(
		deviceStore.mode === 'wasm' || deviceStore.mode === 'disconnected'
	);
	const activityStatus = $derived(
		deviceStore.mode === 'wasm'
			? 'Disabled in WASM sim'
			: deviceStore.mode === 'disconnected'
				? 'Connect Bao / Sim'
				: deviceStore.mode === 'simulator'
					? 'Simulator Telemetry'
					: 'Hardware Telemetry'
	);
	const onboardingLocked = $derived(
		deviceStore.isHardwareOrSimulator
			? deviceStore.backendOnboarded
			: paletteStore.wasmOnboarded || Boolean(paletteStore.onboardingSeal?.sealed)
	);
	const onboardingDisabledReason = $derived(
		onboardingLocked
			? 'Already completed'
			: deviceStore.mode === 'ble'
				? '⊘ USB-C required'
				: null
	);
	const baoStatus = $derived(
		deviceStore.mode === 'ble'
			? 'USB-C / Sim required'
			: deviceStore.mode === 'wasm'
				? 'Run `humbled simulator`'
				: baoForbidden
					? 'Connect Bao / Sim'
					: deviceStore.mode === 'local'
						? 'Baochip USB-C Lab'
						: 'Dev Bao Simulator'
	);

	const allItems: LaunchItem[] = [
		{ href: '/', label: 'Desktop', subtitle: 'Humbled OS workspace', icon: 'overview' },
		{ href: '/home', label: 'Home.app', subtitle: 'humbled.ideomind.org', icon: 'home' },
		{ href: '/mission', label: 'Mission.app', subtitle: 'Episode I* & Origin', icon: 'mission' },
		{ href: '/github', label: 'GitHub.app', subtitle: 'ideo-org/humbled', icon: 'github' },
		{ href: '/onboarding', label: 'Onboarding.app', subtitle: '1P* setup & seal', icon: 'onboarding', isOnboarding: true },
		{ href: '/terminal', label: 'Terminal.app', subtitle: 'ssh -vv & 1P* live test', icon: 'terminal' },
		{ href: '/oauth/device', label: '1P* Auth.app', subtitle: '6-digit PIN authorize', icon: 'auth' },
		{ href: '/sandbox', label: 'Sandbox.app', subtitle: 'In-browser WASM enclave', icon: 'sandbox' },
		{ href: '/sandbox-bao', label: 'Sandbox-Bao.app', subtitle: 'Physical Baochip lab', icon: 'sandbox-bao', isBao: true },
		{ href: '/activity', label: 'Activity Monitor.app', subtitle: 'Year heatmap & difficulty', icon: 'activity', isActivity: true },
		{ href: '/settings', label: 'Settings.app', subtitle: 'USB, BLE & 1P* policy', icon: 'settings' },
		{ href: '/settings/about', label: 'About.app', subtitle: '1P & 1P* whitepapers', icon: 'about' },
		{
			label: '1P* Guide',
			subtitle: 'Interactive explainer',
			icon: 'guide',
			action: () => desktopStore.openGuide()
		}
	];

	const filteredItems = $derived.by(() => {
		const q = search.trim().toLowerCase();
		if (!q) return allItems;
		return allItems.filter(
			(it) =>
				it.label.toLowerCase().includes(q) ||
				it.subtitle.toLowerCase().includes(q)
		);
	});

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape' && desktopStore.launchpadOpen) {
			e.preventDefault();
			desktopStore.closeLaunchpad();
		} else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
			e.preventDefault();
			desktopStore.toggleLaunchpad();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if desktopStore.launchpadOpen}
	<div
		transition:fade={{ duration: 150 }}
		role="dialog"
		aria-modal="true"
		aria-label="Humbled Launchpad"
		class="fixed inset-0 z-50 bg-[#050807]/85 backdrop-blur-2xl flex flex-col items-center justify-between px-4 sm:px-8 py-8 overflow-y-auto"
	>
		<button
			type="button"
			aria-label="Close Launchpad backdrop"
			class="fixed inset-0 cursor-default"
			onclick={() => desktopStore.closeLaunchpad()}
		></button>

		<div
			in:scale={{ start: 0.96, duration: 180 }}
			class="relative z-10 w-full max-w-4xl mx-auto my-auto space-y-8"
		>
			<!-- Centered macOS Launchpad Search Bar -->
			<div class="flex flex-col items-center gap-3">
				<div class="w-full max-w-sm flex items-center gap-2 rounded-xl border border-white/20 focus-within:border-primary/70 bg-white/10 px-3.5 py-2 backdrop-blur-md transition-colors">
					<svg viewBox="0 0 24 24" class="w-4 h-4 text-white/70 shrink-0" fill="none" stroke="currentColor" stroke-width="2">
						<circle cx="11" cy="11" r="7" />
						<path d="m20 20-3.5-3.5" stroke-linecap="round" />
					</svg>
					<input
						type="search"
						bind:value={search}
						placeholder="Search Humbled apps…"
						aria-label="Search Humbled apps"
						class="w-full bg-transparent border-0 text-sm text-white placeholder:text-white/55 focus:outline-none focus:ring-0"
					/>
					<button
						type="button"
						onclick={() => desktopStore.closeLaunchpad()}
						class="text-[11px] font-mono text-white/70 hover:text-white px-1.5 py-0.5 rounded border border-white/20 cursor-pointer shrink-0"
					>
						Esc
					</button>
				</div>
			</div>

			<!-- Clean Interactive Launchpad Grid -->
			<div
				aria-label="Launchpad Applications"
				class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 gap-4 sm:gap-6"
			>
				{#each filteredItems as item (item.label)}
					{@const isBaoLocked = Boolean(item.isBao) && baoForbidden}
					{@const isActivityLocked = Boolean(item.isActivity) && activityForbidden}
					{@const isOnboardingDisabled = Boolean(item.isOnboarding) && Boolean(onboardingDisabledReason)}
					{#if isOnboardingDisabled}
						<button
							type="button"
							disabled
							aria-disabled="true"
							title={`Onboarding.app — ${onboardingDisabledReason} (disabled)`}
							class="p-4 rounded-2xl border border-transparent opacity-60 cursor-not-allowed flex flex-col items-center text-center gap-2.5"
						>
							<AppIcon kind={item.icon} size="lg" forbidden={true} class="scale-110" />
							<div class="space-y-0.5 pt-1">
								<div class="text-xs sm:text-sm font-medium text-white/65">
									{item.label}
								</div>
								<div class="text-[10px] font-mono text-white/50">
									{onboardingDisabledReason}
								</div>
							</div>
						</button>
					{:else if isBaoLocked}
						<button
							type="button"
							disabled
							aria-disabled="true"
							title="Sandbox-Bao.app — Disabled ({baoStatus})"
							class="p-4 rounded-2xl border border-transparent opacity-60 cursor-not-allowed flex flex-col items-center text-center gap-2.5"
						>
							<AppIcon kind={item.icon} size="lg" forbidden={true} class="scale-110" />
							<div class="space-y-0.5 pt-1">
								<div class="text-xs sm:text-sm font-medium text-white/65">
									{item.label}
								</div>
								<div class="text-[10px] font-mono text-white/45">
									⊘ {baoStatus}
								</div>
							</div>
						</button>
					{:else if isActivityLocked}
						<button
							type="button"
							disabled
							aria-disabled="true"
							title="Activity Monitor.app — Disabled ({activityStatus})"
							class="p-4 rounded-2xl border border-transparent opacity-60 cursor-not-allowed flex flex-col items-center text-center gap-2.5"
						>
							<AppIcon kind={item.icon} size="lg" forbidden={true} class="scale-110" />
							<div class="space-y-0.5 pt-1">
								<div class="text-xs sm:text-sm font-medium text-white/65">
									{item.label}
								</div>
								<div class="text-[10px] font-mono text-white/45">
									⊘ {activityStatus}
								</div>
							</div>
						</button>
					{:else if item.href}
						<a
							href={item.href}
							onclick={() => desktopStore.closeLaunchpad()}
							class="p-4 rounded-2xl border border-transparent hover:border-white/20 hover:bg-white/8 transition-all flex flex-col items-center text-center gap-2.5 group"
						>
							<AppIcon kind={item.icon} size="lg" class="scale-110" />
							<div class="space-y-0.5 pt-1">
								<div class="text-xs sm:text-sm font-medium text-white group-hover:text-[#73ffad]">
									{item.label}
								</div>
								<div class="text-[10px] font-mono text-white/60">
									{item.subtitle}
								</div>
							</div>
						</a>
					{:else}
						<button
							type="button"
							onclick={() => item.action?.()}
							class="p-4 rounded-2xl border border-transparent hover:border-white/20 hover:bg-white/8 transition-all flex flex-col items-center text-center gap-2.5 group cursor-pointer"
						>
							<AppIcon kind={item.icon} size="lg" class="scale-110" />
							<div class="space-y-0.5 pt-1">
								<div class="text-xs sm:text-sm font-medium text-white group-hover:text-[#73ffad]">
									{item.label}
								</div>
								<div class="text-[10px] font-mono text-white/60">
									{item.subtitle}
								</div>
							</div>
						</button>
					{/if}
				{/each}
			</div>

			{#if desktopStore.lastRoute}
				<div class="flex justify-center pt-2">
					<a
						href={desktopStore.lastRoute}
						onclick={() => desktopStore.closeLaunchpad()}
						class="px-4 py-2 rounded-full border border-primary/50 bg-primary/15 hover:bg-primary/25 text-xs font-mono text-[#73ffad] transition-colors"
					>
						Resume Last Page ({desktopStore.lastRoute}) →
					</a>
				</div>
			{/if}
		</div>
	</div>
{/if}
