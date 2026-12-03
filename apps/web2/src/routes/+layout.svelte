<script lang="ts">
	import '@fontsource/geist/latin-400.css';
	import '@fontsource/geist/latin-500.css';
	import '@fontsource/geist/latin-600.css';
	import '@fontsource/geist/latin-700.css';
	import '@fontsource/jetbrains-mono/latin-400.css';
	import '@fontsource/jetbrains-mono/latin-500.css';
	import '@fontsource/jetbrains-mono/latin-600.css';
	import '@fontsource/jetbrains-mono/latin-700.css';
	import './layout.css';
	import { onMount } from 'svelte';
	import { slide } from 'svelte/transition';
	import { page } from '$app/state';
	import favicon from '#lib/assets/favicon.svg';
	import AppIcon, { type AppIconKind } from '#lib/components/AppIcon.svelte';
	import ConnectDeviceModal from '#lib/components/ConnectDeviceModal.svelte';
	import HumbledMark from '#lib/components/HumbledMark.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import ProtocolGuideModal from '#lib/components/ProtocolGuideModal.svelte';
	import StoryCrawlModal from '#lib/components/StoryCrawlModal.svelte';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import type { LayoutProps } from './$types.js';

	let { children }: LayoutProps = $props();

	type AppearanceMode = 'dark' | 'light-header' | 'light';

	let mobileMenuOpen = $state(false);
	let appearance = $state<AppearanceMode>('dark');
	let nowText = $state('—');

	const dockApps = [
		{ href: '/home', label: 'Home.app', icon: 'home' as AppIconKind, match: (p: string) => p.startsWith('/home') },
		{
			href: '/mission',
			label: 'Mission.app',
			icon: 'mission' as AppIconKind,
			match: (p: string) => p.startsWith('/mission')
		},
		{
			href: '/github',
			label: 'GitHub.app',
			icon: 'github' as AppIconKind,
			match: (p: string) => p.startsWith('/github')
		},
		{
			href: '/onboarding',
			label: 'Onboarding',
			icon: 'onboarding' as AppIconKind,
			match: (p: string) => p.startsWith('/onboarding') || p.startsWith('/configuration')
		},
		{
			href: '/oauth/device',
			label: '1P* Auth',
			icon: 'auth' as AppIconKind,
			match: (p: string) => p.startsWith('/oauth/device') || p.startsWith('/auth/device')
		},
		{
			href: '/sandbox',
			label: 'Sandbox.app',
			icon: 'sandbox' as AppIconKind,
			match: (p: string) => p === '/sandbox' || p.startsWith('/playground')
		},
		{
			href: '/sandbox-bao',
			label: 'Sandbox-Bao.app',
			icon: 'sandbox-bao' as AppIconKind,
			match: (p: string) => p.startsWith('/sandbox-bao')
		}
	];

	const baoForbidden = $derived(deviceStore.mode !== 'ble' && deviceStore.mode !== 'local');
	const baoReasonShort = $derived(
		deviceStore.mode === 'wasm'
			? 'Unsupported device'
			: baoForbidden
				? 'Connect device'
				: 'Hardware Ready'
	);
	const baoTooltip = $derived(
		deviceStore.mode === 'wasm'
			? 'Sandbox-Bao.app — Unsupported device connected (WASM Sim). Pair physical Baochip via BLE or USB-C.'
			: baoForbidden
				? 'Sandbox-Bao.app — Connect hardware device (BLE or USB-C) to unlock BaoSandbox.'
				: 'Sandbox-Bao.app — Baochip Dabao Hardware Lab'
	);

	const activeAppName = $derived.by(() => {
		const p = page.url.pathname;
		if (desktopStore.minimized || p === '/') return 'Desktop';
		if (p.startsWith('/home')) return 'Home.app';
		if (p.startsWith('/mission')) return 'Mission.app';
		if (p.startsWith('/github')) return 'GitHub.app';
		if (p.startsWith('/onboarding') || p.startsWith('/configuration')) return 'Onboarding';
		if (p.startsWith('/oauth/device') || p.startsWith('/auth/device')) return '1P* Auth';
		if (p.startsWith('/sign')) return 'BleSign';
		if (p.startsWith('/sandbox-bao')) return 'Sandbox-Bao.app';
		if (p.startsWith('/sandbox') || p.startsWith('/playground')) return 'Sandbox.app';
		if (p.startsWith('/settings/about')) return 'About Humbled';
		if (p.startsWith('/settings/usb') || p.startsWith('/usb')) return 'USB-C Direct';
		if (p.startsWith('/settings/esp32') || p.startsWith('/esp32')) return 'ESP32 Bridge';
		if (p.startsWith('/settings')) return 'Settings';
		return 'Humbled';
	});

	const settingsOnlyActive = $derived(
		(page.url.pathname.startsWith('/settings') ||
			page.url.pathname.startsWith('/usb') ||
			page.url.pathname.startsWith('/esp32')) &&
			!page.url.pathname.startsWith('/settings/about')
	);
	const aboutActive = $derived(
		page.url.pathname.startsWith('/settings/about') || page.url.pathname.startsWith('/about')
	);

	function formatOsClock(date: Date): string {
		const weekday = date.toLocaleDateString('en-US', { weekday: 'short' });
		const month = date.toLocaleDateString('en-US', { month: 'short' });
		const day = date.getDate();
		const time = date.toLocaleTimeString('en-US', {
			hour: '2-digit',
			minute: '2-digit',
			hour12: false
		});
		return `${weekday} ${month} ${day}  ${time}`;
	}

	function applyAppearance(mode: AppearanceMode) {
		appearance = mode;
		if (typeof document !== 'undefined') {
			document.documentElement.dataset.theme = mode === 'light' ? 'light' : 'dark';
		}
		if (typeof window !== 'undefined') {
			try {
				window.localStorage.setItem('humbled_appearance_mode', mode);
			} catch {
				// Ignore storage access restrictions
			}
		}
	}

	function cycleAppearance() {
		const order: AppearanceMode[] = ['dark', 'light-header', 'light'];
		const next = order[(order.indexOf(appearance) + 1) % order.length];
		applyAppearance(next);
	}

	const appearanceLabel = $derived(
		appearance === 'light-header'
			? 'Light Bar'
			: appearance === 'light'
				? 'Daylight'
				: 'Obsidian'
	);

	const isLightChrome = $derived(appearance === 'light-header' || appearance === 'light');

	// Focused single-purpose prompt chrome when opened by CLI/ssh-agent (/oauth/device, /sign)
	const isFocusedPrompt = $derived(
		page.url.pathname.startsWith('/oauth/device') ||
			page.url.pathname.startsWith('/auth/device') ||
			page.url.pathname.startsWith('/sign')
	);

	// Sync default window size (e.g. Onboarding/Auth/Sandbox/Settings maximized) on route navigation
	$effect(() => {
		desktopStore.syncForRoute(page.url.pathname);
	});

	function handleWindowKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape' && desktopStore.appleMenuOpen) {
			desktopStore.closeAppleMenu();
		}
	}

	onMount(() => {
		nowText = formatOsClock(new Date());
		const clockTimer = setInterval(() => {
			nowText = formatOsClock(new Date());
		}, 15_000);

		if (typeof window !== 'undefined') {
			try {
				const saved = window.localStorage.getItem('humbled_appearance_mode');
				if (saved === 'dark' || saved === 'light-header' || saved === 'light') {
					applyAppearance(saved);
				}
			} catch {
				// Ignore storage errors
			}

			if (
				page.url.pathname === '/' &&
				!page.url.searchParams.get('code') &&
				!window.location.hash &&
				desktopStore.shouldAutoLaunchStory()
			) {
				desktopStore.openStory();
			}
			document.getElementById('humbled-boot-splash')?.remove();
		}
		void deviceStore.autoProbeOnStartup().finally(() => {
			desktopStore.markOsReady();
		});

		return () => clearInterval(clockTimer);
	});
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<svelte:head>
	<title>Humbled — Hardware-Enforced SSH Authentication</title>
	<meta
		name="description"
		content="Zero-trust hardware enclave SSH signing and one-time 1P* device authorization"
	/>
	<link rel="icon" type="image/svg+xml" href={favicon} />
</svelte:head>

{#snippet walletPill(compact = false)}
	<button
		type="button"
		data-testid="connect-wallet-pill"
		onclick={() => deviceStore.openConnectModal()}
		class="inline-flex items-center gap-1.5 rounded-full border font-mono font-semibold transition-shadow cursor-pointer whitespace-nowrap {compact
			? 'px-2.5 py-1 text-[11px]'
			: 'px-3 py-1 text-[11px]'} {deviceStore.isConnected
			? deviceStore.mode === 'wasm'
				? 'wasm-badge hover:opacity-90'
				: 'border-primary/50 bg-primary/12 hover:bg-primary/20 text-primary shadow-[0_0_12px_rgba(34,229,139,0.16)]'
			: compact
				? 'border-outline-variant/70 bg-surface-container-low hover:border-primary/50 text-on-surface'
				: 'border-primary/50 bg-primary-container hover:bg-primary text-on-primary-container shadow-[0_0_12px_rgba(34,229,139,0.22)]'}"
	>
		{#if deviceStore.isConnected}
			<span
				class="rounded-full shrink-0 h-1.5 w-1.5 {deviceStore.mode === 'wasm'
					? 'bg-[var(--color-wasm)] animate-pulse'
					: deviceStore.dabaoOnline
						? 'bg-primary animate-pulse'
						: 'bg-amber-500'}"
			></span>
			<span>{deviceStore.transportBadge}</span>
			{#if deviceStore.shortFingerprint}
				<span class="hidden sm:inline opacity-80">· {deviceStore.shortFingerprint}</span>
			{/if}
		{:else}
			<Icon name="bluetooth" class="w-3 h-3 shrink-0 {compact ? 'text-primary' : ''}" />
			<span>Connect Device</span>
		{/if}
	</button>
{/snippet}

<div class="min-h-screen bg-background text-on-surface flex flex-col selection:bg-primary/25 selection:text-primary font-sans antialiased transition-colors duration-200 die-pattern">
	<!-- Subtle Cryptographic Obsidian Radial Glow -->
	<div class="fixed inset-0 pointer-events-none overflow-hidden z-0">
		<div class="absolute -top-48 left-1/2 -translate-x-1/2 w-[900px] h-[420px] bg-primary/[0.06] blur-[150px] rounded-full"></div>
	</div>

	<!-- Slim macOS Menu Bar -->
	{#if isFocusedPrompt}
		<header
			data-chrome={isLightChrome ? 'light' : 'dark'}
			data-layout-mode="prompt"
			class="sticky top-0 z-40 w-full border-b border-outline-variant/60 bg-surface-container-lowest/90 backdrop-blur-xl transition-colors duration-200"
		>
			<div class="max-w-4xl mx-auto px-4 sm:px-6 h-11 flex items-center justify-between gap-3">
				<a
					href="/"
					title="Return to Humbled OS Desktop"
					class="inline-flex items-center gap-2 group"
				>
					<div class="h-6 w-6 rounded-md bg-primary/12 border border-primary/40 text-primary p-1 flex items-center justify-center group-hover:border-primary transition-colors shrink-0">
						<HumbledMark variant="mark" class="h-full w-full" />
					</div>
					<HumbledMark variant="wordmark" class="h-3.5 w-auto text-on-surface group-hover:text-primary transition-colors" />
					<span class="hidden sm:inline text-[10px] font-mono uppercase tracking-wider text-on-surface-variant border-l border-outline-variant/50 pl-2">
						{page.url.pathname.startsWith('/sign') ? '1P* Hardware Sign' : '1P* Device Auth'}
					</span>
				</a>

				<div class="flex items-center gap-2">
					<!-- Live BLE & USB Tray Indicators -->
					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						title={deviceStore.mode === 'ble' ? `Bluetooth: ${deviceStore.deviceName}` : 'Bluetooth (BLE GATT) — Click to pair'}
						aria-label={deviceStore.mode === 'ble' ? `Bluetooth connected: ${deviceStore.deviceName}` : 'Bluetooth BLE status'}
						class="hidden sm:inline-flex items-center gap-1.5 px-2 py-1 rounded-md border text-[11px] font-mono transition-colors cursor-pointer {deviceStore.mode === 'ble'
							? 'border-primary/45 bg-primary/12 text-primary font-semibold'
							: 'border-transparent text-on-surface-variant/75 hover:text-on-surface hover:bg-surface-container'}"
					>
						<Icon name="bluetooth" class="w-3.5 h-3.5 shrink-0" />
						{#if deviceStore.mode === 'ble'}
							<span class="max-w-[220px] truncate">{deviceStore.deviceName || 'BLE Bridge'}</span>
						{/if}
					</button>

					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						title={deviceStore.mode === 'local' ? `Wired / Local: ${deviceStore.deviceName}` : 'USB-C / Wired Agent — Click to attach'}
						aria-label={deviceStore.mode === 'local' ? `USB connected: ${deviceStore.deviceName}` : 'USB-C wired status'}
						class="hidden sm:inline-flex items-center gap-1.5 px-2 py-1 rounded-md border text-[11px] font-mono transition-colors cursor-pointer {deviceStore.mode === 'local'
							? 'border-primary/45 bg-primary/12 text-primary font-semibold'
							: 'border-transparent text-on-surface-variant/75 hover:text-on-surface hover:bg-surface-container'}"
					>
						<Icon name="usb" class="w-3.5 h-3.5 shrink-0" />
						{#if deviceStore.mode === 'local'}
							<span class="max-w-[240px] truncate">{deviceStore.deviceName || 'USB-C Wired'}</span>
						{/if}
					</button>

					{@render walletPill(true)}
					<span class="hidden sm:inline font-mono text-[11px] text-on-surface-variant tabular-nums">
						{nowText}
					</span>
				</div>
			</div>
		</header>
	{:else}
		<header
			data-chrome={isLightChrome ? 'light' : 'dark'}
			data-layout-mode="console"
			class="sticky top-0 z-40 w-full bg-surface-container-lowest/90 backdrop-blur-xl border-b border-outline-variant/60 transition-colors duration-200"
		>
			<div class="max-w-7xl mx-auto px-3 sm:px-5 h-11 flex items-center justify-between gap-3">
				<!-- Left: Official Humbled Apple-Style Menu + Brand + Compact App Switcher -->
				<div class="flex items-center gap-3 min-w-0">
					<div class="relative flex items-center gap-2 shrink-0">
						<button
							type="button"
							onclick={() => desktopStore.toggleAppleMenu()}
							aria-haspopup="menu"
							aria-expanded={desktopStore.appleMenuOpen}
							aria-label="Humbled Menu"
							title="About Humbled, Motivation & 1P* Whitepapers"
							class="h-6 w-6 rounded-md border p-1 flex items-center justify-center transition-colors shrink-0 cursor-pointer {desktopStore.appleMenuOpen
								? 'bg-primary text-on-primary border-primary'
								: 'bg-primary/12 border-primary/40 text-primary hover:border-primary'}"
						>
							<HumbledMark variant="mark" class="h-full w-full" />
						</button>

						{#if desktopStore.appleMenuOpen}
							<button
								type="button"
								aria-label="Close Humbled menu"
								class="fixed inset-0 z-40 cursor-default"
								onclick={() => desktopStore.closeAppleMenu()}
							></button>
							<div
								role="menu"
								aria-label="Humbled OS Menu"
								class="absolute left-0 top-9 z-50 w-56 rounded-xl border border-outline-variant/80 bg-surface-container-low/98 backdrop-blur-xl shadow-[0_18px_48px_rgba(0,0,0,0.5)] p-1.5 font-sans text-xs text-on-surface"
							>
								<a
									href="/settings/about"
									role="menuitem"
									onclick={() => desktopStore.closeAppleMenu()}
									class="flex items-center justify-between px-3 py-1.5 rounded-lg hover:bg-primary/15 hover:text-primary transition-colors font-medium"
								>
									<span>About Humbled</span>
									<span class="font-mono text-[10px] text-on-surface-variant">1P*</span>
								</a>
								<a
									href="/settings/about#motivation"
									role="menuitem"
									onclick={() => desktopStore.closeAppleMenu()}
									class="block px-3 py-1.5 rounded-lg hover:bg-primary/15 hover:text-primary transition-colors"
								>
									Motivation &amp; Story
								</a>
								<a
									href="/settings/about#whitepapers"
									role="menuitem"
									onclick={() => desktopStore.closeAppleMenu()}
									class="block px-3 py-1.5 rounded-lg hover:bg-primary/15 hover:text-primary transition-colors"
								>
									1P &amp; 1P* Whitepapers
								</a>
								<div class="my-1 border-t border-outline-variant/50"></div>
								<button
									type="button"
									role="menuitem"
									onclick={() => desktopStore.openStory()}
									class="w-full text-left px-3 py-1.5 rounded-lg hover:bg-primary/15 hover:text-primary transition-colors cursor-pointer flex items-center justify-between"
								>
									<span>Replay Story Intro</span>
									<span class="font-mono text-[10px] text-primary">▶</span>
								</button>
								<a
									href="/settings"
									role="menuitem"
									onclick={() => desktopStore.closeAppleMenu()}
									class="block px-3 py-1.5 rounded-lg hover:bg-primary/15 hover:text-primary transition-colors"
								>
									System Settings…
								</a>
								<button
									type="button"
									role="menuitem"
									onclick={() => {
										desktopStore.closeAppleMenu();
										deviceStore.openConnectModal();
									}}
									class="w-full text-left px-3 py-1.5 rounded-lg hover:bg-primary/15 hover:text-primary transition-colors cursor-pointer"
								>
									Connect Device…
								</button>
							</div>
						{/if}

						<a
							href="/"
							title="Humbled OS Desktop"
							class="flex items-center group"
						>
							<h1 class="flex items-center">
								<span class="sr-only">HUMBLED</span>
								<HumbledMark variant="wordmark" class="h-4 w-auto text-on-surface group-hover:text-primary transition-colors" />
							</h1>
						</a>
					</div>

					<!-- Active macOS Application Title (No traditional navbar) -->
					<div class="hidden md:flex items-center border-l border-outline-variant/50 pl-3">
						<span class="text-xs font-semibold text-on-surface tracking-tight whitespace-nowrap">
							{activeAppName}
						</span>
					</div>
				</div>

				<!-- Right: macOS System Tray (BLE, USB, Enclave Pill, Theme, Clock) -->
				<div class="flex items-center gap-1.5 sm:gap-2 shrink-0">
					<!-- Bluetooth (BLE) System Tray Icon + Connected Device Name -->
					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						title={deviceStore.mode === 'ble' ? `Bluetooth: ${deviceStore.deviceName}` : 'Bluetooth (BLE GATT) — Click to pair'}
						aria-label={deviceStore.mode === 'ble' ? `Bluetooth connected: ${deviceStore.deviceName}` : 'Bluetooth BLE status'}
						class="hidden sm:inline-flex items-center gap-1.5 px-2 py-1 rounded-md border text-[11px] font-mono transition-colors cursor-pointer {deviceStore.mode === 'ble'
							? 'border-primary/45 bg-primary/12 text-primary font-semibold'
							: 'border-transparent text-on-surface-variant/80 hover:text-on-surface hover:bg-surface-container'}"
					>
						<Icon name="bluetooth" class="w-3.5 h-3.5 shrink-0" />
						{#if deviceStore.mode === 'ble'}
							<span class="max-w-[220px] truncate">{deviceStore.deviceName || 'BLE Bridge'}</span>
						{/if}
					</button>

					<!-- USB-C / Wired System Tray Icon + Connected Wired Name -->
					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						title={deviceStore.mode === 'local' ? `Wired / Local: ${deviceStore.deviceName}` : 'USB-C / Wired Agent — Click to attach'}
						aria-label={deviceStore.mode === 'local' ? `USB connected: ${deviceStore.deviceName}` : 'USB-C wired status'}
						class="hidden sm:inline-flex items-center gap-1.5 px-2 py-1 rounded-md border text-[11px] font-mono transition-colors cursor-pointer {deviceStore.mode === 'local'
							? 'border-primary/45 bg-primary/12 text-primary font-semibold'
							: 'border-transparent text-on-surface-variant/80 hover:text-on-surface hover:bg-surface-container'}"
					>
						<Icon name="usb" class="w-3.5 h-3.5 shrink-0" />
						{#if deviceStore.mode === 'local'}
							<span class="max-w-[240px] truncate">{deviceStore.deviceName || 'USB-C Wired'}</span>
						{/if}
					</button>

					<button
						type="button"
						onclick={() => desktopStore.openGuide()}
						title="New to Humbled? Quick-look 1P* Protocol Guide"
						class="hidden lg:inline-flex items-center gap-1 px-2 py-1 rounded-full border border-outline-variant/70 bg-surface-container-low hover:border-primary/50 text-[11px] font-mono text-on-surface-variant hover:text-primary cursor-pointer transition-colors whitespace-nowrap"
					>
						<Icon name="compass" class="w-3 h-3 text-primary" />
						<span>1P* Guide</span>
					</button>

					{@render walletPill(false)}

					<button
						type="button"
						onclick={cycleAppearance}
						title="Switch OS theme (Obsidian Dark, Light Bar, or Daylight)"
						aria-label="Theme mode: {appearanceLabel}"
						class="hidden sm:inline-flex px-2 py-1 rounded-full border border-outline-variant/70 bg-surface-container-low hover:border-primary/50 text-[11px] font-mono font-medium text-on-surface cursor-pointer transition-colors whitespace-nowrap shrink-0"
					>
						◐ {appearanceLabel}
					</button>

					<span class="hidden lg:inline font-mono text-[11px] text-on-surface-variant tabular-nums pl-1 border-l border-outline-variant/50 whitespace-nowrap">
						{nowText}
					</span>

					<button
						type="button"
						onclick={() => (mobileMenuOpen = !mobileMenuOpen)}
						class="md:hidden inline-flex items-center justify-center w-8 h-8 rounded-lg border border-outline-variant/70 bg-surface-container-low text-on-surface hover:border-primary/40 hover:text-primary transition-colors cursor-pointer"
						aria-label={mobileMenuOpen ? 'Close menu' : 'Open menu'}
						aria-expanded={mobileMenuOpen}
					>
						<Icon name={mobileMenuOpen ? 'close' : 'menu'} class="w-4 h-4" />
					</button>
				</div>
			</div>

			{#if mobileMenuOpen}
				<div
					transition:slide={{ duration: 160 }}
					class="md:hidden border-t border-outline-variant/50 bg-surface-container-lowest/98 px-4 py-3"
				>
					<nav class="flex flex-col gap-1.5 font-mono text-xs" aria-label="Mobile app switcher">
						{#each dockApps as item (item.href)}
							{@const active = !desktopStore.minimized && item.match(page.url.pathname)}
							{@const isBaoForbidden = item.href === '/sandbox-bao' && baoForbidden}
							<a
								href={item.href}
								onclick={() => {
									mobileMenuOpen = false;
									desktopStore.restore();
								}}
								aria-current={active ? 'page' : undefined}
								class="px-3 py-2 rounded-lg border transition-colors flex items-center justify-between gap-2 {active
									? 'bg-primary/12 text-primary border-primary/45 font-semibold'
									: isBaoForbidden
										? 'text-on-surface-variant/75 border-transparent hover:text-on-surface hover:bg-surface-container'
										: 'text-on-surface-variant border-transparent hover:text-on-surface hover:bg-surface-container'}"
							>
								<span>{item.label}</span>
								{#if isBaoForbidden}
									<span class="text-[10px] font-mono text-outline">⊘ {baoReasonShort}</span>
								{/if}
							</a>
						{/each}
						<a
							href="/settings"
							onclick={() => {
								mobileMenuOpen = false;
								desktopStore.restore();
							}}
							class="px-3 py-2 rounded-lg border transition-colors {!desktopStore.minimized && settingsOnlyActive
								? 'bg-primary/12 text-primary border-primary/45 font-semibold'
								: 'text-on-surface-variant border-transparent hover:text-on-surface hover:bg-surface-container'}"
						>
							Settings
						</a>
						<a
							href="/settings/about"
							onclick={() => {
								mobileMenuOpen = false;
								desktopStore.restore();
							}}
							class="px-3 py-2 rounded-lg border transition-colors {!desktopStore.minimized && aboutActive
								? 'bg-primary/12 text-primary border-primary/45 font-semibold'
								: 'text-on-surface-variant border-transparent hover:text-on-surface hover:bg-surface-container'}"
						>
							About.app
						</a>
						<div class="pt-2 mt-1 border-t border-outline-variant/40 flex items-center justify-between gap-2">
							<button
								type="button"
								onclick={() => {
									mobileMenuOpen = false;
									desktopStore.openGuide();
								}}
								class="text-xs text-primary hover:underline px-2 py-1 cursor-pointer"
							>
								How 1P* Works →
							</button>
							<button
								type="button"
								onclick={cycleAppearance}
								aria-label="Mobile theme mode: {appearanceLabel}"
								class="px-2.5 py-1 rounded-lg border border-outline-variant/70 bg-surface-container-low text-xs font-mono font-semibold text-on-surface cursor-pointer"
							>
								◐ {appearanceLabel}
							</button>
						</div>
					</nav>
				</div>
			{/if}
		</header>
	{/if}

	<!-- macOS Desktop Canvas (Apps open maximized; minimizing shows Desktop App Switcher) -->
	{#if isFocusedPrompt}
		<main class="w-full max-w-6xl mx-auto px-4 sm:px-6 py-5 sm:py-8 relative z-10 flex-1 flex flex-col justify-center">
			{@render children()}
		</main>
	{:else}
		<main class="w-full max-w-7xl mx-auto px-3 sm:px-6 py-4 sm:py-6 relative z-10 flex-1 flex flex-col">
			{#if desktopStore.minimized}
				<!-- Clean macOS Desktop with Switchable Apps -->
				<section
					aria-label="Humbled OS Desktop"
					class="rounded-2xl border border-outline-variant/60 bg-surface-container-lowest/45 backdrop-blur-sm p-6 sm:p-8 flex flex-col justify-start gap-6"
				>
					<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-outline-variant/40 pb-5">
						<div class="space-y-1">
							<span class="text-[11px] font-mono uppercase tracking-[0.2em] text-primary">
								Humbled OS Desktop
							</span>
							<h2 class="text-xl sm:text-2xl font-bold tracking-tight text-on-surface">
								Choose an Application
							</h2>
							<p class="text-xs text-on-surface-variant">
								Every app runs full-width when opened. Minimize anytime to switch here or use the Dock.
							</p>
						</div>

						<button
							type="button"
							onclick={() => desktopStore.restore()}
							class="self-start sm:self-auto px-4 py-2 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold cursor-pointer transition-colors whitespace-nowrap"
						>
							Resume Current App →
						</button>
					</div>

					<!-- Desktop App Grid -->
					<div
						aria-label="Desktop Shortcuts"
						class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 gap-4 sm:gap-5 max-w-4xl mx-auto w-full py-1"
					>
						{#each dockApps as app (app.href)}
							{@const active = app.match(page.url.pathname)}
							{@const isBaoForbidden = app.href === '/sandbox-bao' && baoForbidden}
							<a
								href={app.href}
								title={app.href === '/sandbox-bao' ? baoTooltip : app.label}
								onclick={() => desktopStore.restore()}
								class="p-5 rounded-2xl border transition-all flex flex-col items-center text-center gap-2.5 group {active
									? 'bg-primary/10 border-primary/50'
									: isBaoForbidden
										? 'bg-surface-container-low/65 border-outline-variant/45 hover:border-outline-variant hover:bg-surface-container-low'
										: 'bg-surface-container-low/80 border-outline-variant/60 hover:border-primary/50 hover:bg-surface-container'}"
							>
								<AppIcon kind={app.icon} size="lg" {active} forbidden={isBaoForbidden} />
								<span class="text-xs font-semibold {active ? 'text-primary' : isBaoForbidden ? 'text-on-surface-variant' : 'text-on-surface group-hover:text-primary'}">
									{app.label}
								</span>
								{#if isBaoForbidden}
									<span class="text-[10px] font-mono text-outline leading-tight">
										⊘ {baoReasonShort}
									</span>
								{/if}
							</a>
						{/each}

						<a
							href="/settings"
							onclick={() => desktopStore.restore()}
							class="p-5 rounded-2xl border transition-all flex flex-col items-center text-center gap-2.5 group {settingsOnlyActive
								? 'bg-primary/10 border-primary/50'
								: 'bg-surface-container-low/80 border-outline-variant/60 hover:border-primary/50 hover:bg-surface-container'}"
						>
							<AppIcon kind="settings" size="lg" active={settingsOnlyActive} />
							<span class="text-xs font-semibold {settingsOnlyActive ? 'text-primary' : 'text-on-surface group-hover:text-primary'}">
								Settings
							</span>
						</a>

						<a
							href="/settings/about"
							onclick={() => desktopStore.restore()}
							class="p-5 rounded-2xl border transition-all flex flex-col items-center text-center gap-2.5 group {aboutActive
								? 'bg-primary/10 border-primary/50'
								: 'bg-surface-container-low/80 border-outline-variant/60 hover:border-primary/50 hover:bg-surface-container'}"
						>
							<AppIcon kind="about" size="lg" active={aboutActive} />
							<span class="text-xs font-semibold {aboutActive ? 'text-primary' : 'text-on-surface group-hover:text-primary'}">
								About.app
							</span>
						</a>

						<button
							type="button"
							onclick={() => desktopStore.openGuide()}
							class="p-5 rounded-2xl border bg-surface-container-low/80 border-outline-variant/60 hover:border-primary/50 hover:bg-surface-container transition-all flex flex-col items-center text-center gap-2.5 group cursor-pointer"
						>
							<AppIcon kind="guide" size="lg" active={desktopStore.guideOpen} />
							<span class="text-xs font-semibold text-on-surface group-hover:text-primary">
								1P* Guide
							</span>
						</button>

						<button
							type="button"
							onclick={() => desktopStore.openStory()}
							class="p-5 rounded-2xl border bg-surface-container-low/80 border-outline-variant/60 hover:border-primary/50 hover:bg-surface-container transition-all flex flex-col items-center text-center gap-2.5 group cursor-pointer"
						>
							<AppIcon kind="story" size="lg" active={desktopStore.storyOpen} />
							<span class="text-xs font-semibold text-on-surface group-hover:text-primary">
								Origin Story
							</span>
						</button>
					</div>

					<div class="pt-4 border-t border-outline-variant/40 flex flex-wrap items-center justify-between gap-2 text-xs font-mono text-on-surface-variant">
						<span>
							Status: <strong class="text-on-surface">{deviceStore.isConnected ? (deviceStore.deviceName || deviceStore.transportBadge) : 'No Chip Paired'}</strong>
						</span>
						<button
							type="button"
							onclick={() => deviceStore.openConnectModal()}
							class="text-primary hover:underline cursor-pointer"
						>
							{deviceStore.isConnected ? 'Manage Device Connection →' : 'Connect Hardware / WASM →'}
						</button>
					</div>
				</section>
			{:else}
				<div class="flex flex-col gap-4 min-w-0">
					{@render children()}
				</div>
			{/if}
		</main>

		<!-- Compact macOS Bottom Dock -->
		<footer class="mt-auto w-full px-4 pt-2 pb-5 flex flex-col items-center gap-2.5">
			<nav
				data-chrome={isLightChrome ? 'light' : 'dark'}
				aria-label="macOS Dock"
				class="hidden md:flex bg-surface-container-lowest/95 backdrop-blur-xl border border-outline-variant/75 rounded-2xl px-3 py-2 shadow-[0_14px_40px_rgba(0,0,0,0.45)] items-center gap-2.5"
			>
				{#each dockApps as app (app.href)}
					{@const active = !desktopStore.minimized && app.match(page.url.pathname)}
					{@const isBaoForbidden = app.href === '/sandbox-bao' && baoForbidden}
					<a
						href={app.href}
						title={app.href === '/sandbox-bao' ? baoTooltip : app.label}
						aria-label={app.href === '/sandbox-bao' && isBaoForbidden ? `${app.label} (${baoReasonShort})` : app.label}
						onclick={() => desktopStore.restore()}
						class="relative group flex flex-col items-center transition-transform duration-150 hover:-translate-y-0.5"
					>
						<AppIcon kind={app.icon} {active} forbidden={isBaoForbidden} />
						{#if active}
							<span class="absolute -bottom-1.5 w-1 h-1 rounded-full bg-primary"></span>
						{/if}
					</a>
				{/each}

				<span class="w-px h-7 bg-outline-variant/60 mx-0.5" aria-hidden="true"></span>

				<a
					href="/settings"
					title="Settings"
					aria-label="System Settings"
					onclick={() => desktopStore.restore()}
					class="relative group flex flex-col items-center transition-transform duration-150 hover:-translate-y-0.5"
				>
					<AppIcon kind="settings" active={!desktopStore.minimized && settingsOnlyActive} />
					{#if !desktopStore.minimized && settingsOnlyActive}
						<span class="absolute -bottom-1.5 w-1 h-1 rounded-full bg-primary"></span>
					{/if}
				</a>

				<a
					href="/settings/about"
					title="About.app — Motivation & 1P* Papers"
					aria-label="About.app"
					onclick={() => desktopStore.restore()}
					class="relative group flex flex-col items-center transition-transform duration-150 hover:-translate-y-0.5"
				>
					<AppIcon kind="about" active={!desktopStore.minimized && aboutActive} />
					{#if !desktopStore.minimized && aboutActive}
						<span class="absolute -bottom-1.5 w-1 h-1 rounded-full bg-primary"></span>
					{/if}
				</a>

				<button
					type="button"
					title="What is Humbled & 1P*?"
					aria-label="1P* Protocol Guide"
					onclick={() => desktopStore.openGuide()}
					class="relative group flex flex-col items-center transition-transform duration-150 hover:-translate-y-0.5 cursor-pointer"
				>
					<AppIcon kind="guide" active={desktopStore.guideOpen} />
				</button>
			</nav>

			<div class="flex flex-wrap items-center justify-center gap-2 text-[10px] font-mono text-on-surface-variant/85 text-center">
				<a
					href="https://humbled.ideomind.org"
					target="_blank"
					rel="noopener noreferrer"
					class="hover:text-primary transition-colors"
				>
					humbled.ideomind.org
				</a>
				<span>•</span>
				<span>Hardware-Enforced SSH Authentication</span>
			</div>
		</footer>
	{/if}

	<ConnectDeviceModal />
	<ProtocolGuideModal />
	<StoryCrawlModal />
</div>
