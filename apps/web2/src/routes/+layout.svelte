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
	import BluetoothAssistant from '#lib/components/BluetoothAssistant.svelte';
	import ConnectDeviceModal from '#lib/components/ConnectDeviceModal.svelte';
	import HardwareDaemonAssistant from '#lib/components/HardwareDaemonAssistant.svelte';
	import HumbledMark from '#lib/components/HumbledMark.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import LaunchpadModal from '#lib/components/LaunchpadModal.svelte';
	import ProtocolGuideModal from '#lib/components/ProtocolGuideModal.svelte';
	import SimulatorAssistant from '#lib/components/SimulatorAssistant.svelte';
	import StoryCrawlModal from '#lib/components/StoryCrawlModal.svelte';
	import ToastContainer from '#lib/components/ToastContainer.svelte';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import { paletteStore } from '#lib/stores/palette.svelte.js';
	import type { LayoutProps } from './$types.js';

	let { children }: LayoutProps = $props();

	type AppearanceMode = 'dark' | 'light';

	let mobileMenuOpen = $state(false);
	let appearance = $state<AppearanceMode>('light');
	let nowText = $state('—');

	const pinnedDockApps = [
		{ href: '/', label: 'Desktop', icon: 'overview' as AppIconKind, match: (p: string) => p === '/' },
		{
			href: '/oauth/device',
			label: '1P* Auth.app',
			icon: 'auth' as AppIconKind,
			match: (p: string) => p.startsWith('/oauth/device') || p.startsWith('/auth/device')
		},
		{
			href: '/sandbox',
			label: 'Sandbox.app',
			icon: 'sandbox' as AppIconKind,
			match: (p: string) => p === '/sandbox' || p.startsWith('/playground')
		}
	];

	const secondaryApps = [
		{ href: '/home', label: 'Home.app', icon: 'home' as AppIconKind, match: (p: string) => p.startsWith('/home') },
		{ href: '/mission', label: 'Mission.app', icon: 'mission' as AppIconKind, match: (p: string) => p.startsWith('/mission') },
		{ href: '/github', label: 'GitHub.app', icon: 'github' as AppIconKind, match: (p: string) => p.startsWith('/github') },
		{
			href: '/onboarding',
			label: 'Onboarding.app',
			icon: 'onboarding' as AppIconKind,
			match: (p: string) => p.startsWith('/onboarding') || p.startsWith('/configuration')
		},
		{
			href: '/terminal',
			label: 'Terminal.app',
			icon: 'terminal' as AppIconKind,
			match: (p: string) => p.startsWith('/terminal')
		},
		{
			href: '/sandbox-bao',
			label: 'Sandbox-Bao.app',
			icon: 'sandbox-bao' as AppIconKind,
			match: (p: string) => p.startsWith('/sandbox-bao')
		},
		{
			href: '/activity',
			label: 'Activity Monitor.app',
			icon: 'activity' as AppIconKind,
			match: (p: string) => p.startsWith('/activity')
		}
	];

	const dockApps = [...pinnedDockApps, ...secondaryApps];

	const baoForbidden = $derived(!deviceStore.isLocalRelay);
	const activityForbidden = $derived(deviceStore.mode === 'wasm' || deviceStore.mode === 'disconnected');
	const activityReasonShort = $derived(
		deviceStore.mode === 'wasm' ? 'Disabled in Sim' : 'Connect Hardware'
	);
	const activityTooltip = $derived(
		deviceStore.mode === 'wasm'
			? 'Activity Monitor.app — Disabled in WASM Simulation (connect via USB-C, BLE, or Bao Simulator)'
			: 'Activity Monitor.app — Disabled until connected via USB-C, BLE, or Bao Simulator'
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
	const baoReasonShort = $derived(
		deviceStore.mode === 'ble'
			? 'USB-C / Sim req.'
			: deviceStore.mode === 'wasm'
				? 'Run `humbled simulator`'
				: baoForbidden
					? 'Connect Bao / Sim'
					: deviceStore.mode === 'local'
						? 'USB-C Ready'
						: 'Dev Bao Sim'
	);
	const baoTooltip = $derived(
		deviceStore.mode === 'ble'
			? 'Sandbox-Bao.app — Disabled over BLE GATT (requires direct USB-C or local `humbled simulator`).'
			: deviceStore.mode === 'wasm'
				? 'Sandbox-Bao.app — Disabled in browser WASM mode. Run `humbled simulator` or connect Baochip via USB-C.'
				: baoForbidden
					? 'Sandbox-Bao.app — Connect Baochip via USB-C or start `humbled simulator`.'
					: deviceStore.mode === 'local'
						? 'Sandbox-Bao.app — Baochip Dabao USB-C Hardware Lab'
						: 'Sandbox-Bao.app — Dev Baochip Simulator Lab (DabaoEnclave)'
	);

	// Dynamic trailing Dock app slot (shows currently open secondary app or Sandbox-Bao.app when hardware attached)
	const dynamicDockApp = $derived.by(() => {
		const p = page.url.pathname;
		const activeSecondary = secondaryApps.find((a) => a.match(p));
		if (activeSecondary) return activeSecondary;
		if (aboutActive) {
			return { href: '/settings/about', label: 'About.app', icon: 'about' as AppIconKind, match: () => true };
		}
		if (!baoForbidden) {
			return secondaryApps.find((a) => a.href === '/sandbox-bao') ?? null;
		}
		return null;
	});

	const activeAppName = $derived.by(() => {
		const p = page.url.pathname;
		if (p === '/') return 'Desktop';
		if (p.startsWith('/home')) return 'Home.app';
		if (p.startsWith('/mission')) return 'Mission.app';
		if (p.startsWith('/github')) return 'GitHub.app';
		if (p.startsWith('/onboarding') || p.startsWith('/configuration')) return 'Onboarding.app';
		if (p.startsWith('/terminal')) return 'Terminal.app';
		if (p.startsWith('/oauth/device') || p.startsWith('/auth/device')) return '1P* Auth.app';
		if (p.startsWith('/sign')) return 'BleSign.app';
		if (p.startsWith('/sandbox-bao')) return 'Sandbox-Bao.app';
		if (p.startsWith('/activity')) return 'Activity Monitor.app';
		if (p.startsWith('/sandbox') || p.startsWith('/playground')) return 'Sandbox.app';
		if (p.startsWith('/settings/about')) return 'About.app';
		if (p.startsWith('/settings/usb') || p.startsWith('/usb')) return 'USB-C Direct';
		if (p.startsWith('/settings/esp32') || p.startsWith('/esp32')) return 'ESP32 Bridge';
		if (p.startsWith('/settings')) return 'Settings.app';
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
		const next: AppearanceMode = appearance === 'dark' ? 'light' : 'dark';
		applyAppearance(next);
	}

	const isDark = $derived(appearance === 'dark');
	const appearanceLabel = $derived(isDark ? 'Dark' : 'Light');
	const isLightChrome = $derived(!isDark);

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

	// Idle screensaver timer (defaults to 5m; 0 disables)
	$effect(() => {
		if (typeof window === 'undefined') return;
		const idleMinutes = desktopStore.screensaverIdleMinutes;
		if (
			idleMinutes <= 0 ||
			desktopStore.storyOpen ||
			isFocusedPrompt ||
			(typeof navigator !== 'undefined' && navigator.webdriver)
		) {
			return;
		}

		const idleMs = idleMinutes * 60_000;
		let idleTimer: ReturnType<typeof setTimeout> | undefined;

		const resetIdleTimer = () => {
			if (idleTimer) clearTimeout(idleTimer);
			idleTimer = setTimeout(() => {
				if (!desktopStore.storyOpen && !isFocusedPrompt) {
					desktopStore.openScreensaver();
				}
			}, idleMs);
		};

		const events: (keyof WindowEventMap)[] = [
			'mousemove',
			'mousedown',
			'keydown',
			'touchstart',
			'wheel',
			'scroll'
		];
		for (const evt of events) {
			window.addEventListener(evt, resetIdleTimer, { passive: true });
		}
		resetIdleTimer();

		return () => {
			if (idleTimer) clearTimeout(idleTimer);
			for (const evt of events) {
				window.removeEventListener(evt, resetIdleTimer);
			}
		};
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
				if (saved === 'dark' || saved === 'light') {
					applyAppearance(saved);
				} else {
					applyAppearance('light');
				}
			} catch {
				applyAppearance('light');
			}

			if (
				page.url.pathname === '/' &&
				!page.url.searchParams.get('code') &&
				!window.location.hash &&
				desktopStore.shouldAutoLaunchStory(Boolean(deviceStore.rememberedHardware))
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
		title={deviceStore.isConnected
			? `${deviceStore.deviceName || 'Hardware'} · ${deviceStore.transportBadge}${deviceStore.shortFingerprint ? ` · ${deviceStore.shortFingerprint}` : ''}`
			: 'Connect Hardware or WASM Sim'}
		class="inline-flex items-center gap-1.5 rounded-full font-mono font-medium transition-colors cursor-pointer whitespace-nowrap {compact
			? 'px-2 py-0.5 text-[11px]'
			: 'px-2.5 py-0.5 text-[11px]'} {deviceStore.isConnected
			? deviceStore.mode === 'wasm'
				? 'wasm-badge hover:opacity-90'
				: 'bg-primary/14 hover:bg-primary/22 text-primary'
			: 'text-on-surface-variant hover:text-on-surface hover:bg-surface-container/70'}"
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
		{:else}
			<span>Connect</span>
		{/if}
	</button>
{/snippet}

<div class="min-h-screen {isFocusedPrompt ? '' : 'md:h-dvh md:overflow-hidden'} bg-background text-on-surface flex flex-col selection:bg-primary/25 selection:text-primary font-sans antialiased transition-colors duration-200 die-pattern">
	<!-- Subtle Cryptographic Obsidian Radial Glow -->
	<div class="fixed inset-0 pointer-events-none overflow-hidden z-0">
		<div class="absolute -top-48 left-1/2 -translate-x-1/2 w-[900px] h-[420px] bg-primary/[0.06] blur-[150px] rounded-full"></div>
	</div>

	<!-- Slim macOS Menu Bar -->
	{#if isFocusedPrompt}
		<header
			data-chrome={isLightChrome ? 'light' : 'dark'}
			data-layout-mode="prompt"
			class="sticky top-0 z-40 w-full border-b border-outline-variant/50 bg-surface-container-lowest/85 backdrop-blur-xl transition-colors duration-200"
		>
			<div class="w-full px-3 sm:px-4 h-9 flex items-center justify-between gap-3">
				<a
					href="/"
					title="Return to Humbled OS Desktop"
					class="inline-flex items-center gap-2 group"
				>
					<div class="h-5 w-5 rounded-md text-on-surface group-hover:text-primary flex items-center justify-center transition-colors shrink-0">
						<HumbledMark variant="mark" class="h-4 w-4" />
					</div>
					<span class="text-[13px] font-bold tracking-tight text-on-surface group-hover:text-primary transition-colors">
						{page.url.pathname.startsWith('/sign') ? '1P* Sign' : '1P* Auth'}
					</span>
				</a>

				<div class="flex items-center gap-1.5">
					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						title={deviceStore.mode === 'ble' ? `Bluetooth: ${deviceStore.deviceName || 'Connected'}` : 'Bluetooth (BLE GATT)'}
						aria-label={deviceStore.mode === 'ble' ? `Bluetooth connected: ${deviceStore.deviceName}` : 'Bluetooth BLE status'}
						class="hidden sm:inline-flex items-center justify-center w-7 h-7 rounded-md transition-colors cursor-pointer {deviceStore.mode === 'ble'
							? 'text-primary bg-primary/12'
							: 'text-on-surface-variant/80 hover:text-on-surface hover:bg-surface-container/70'}"
					>
						<Icon name="bluetooth" class="w-3.5 h-3.5 shrink-0" />
					</button>

					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						title={deviceStore.mode === 'local' ? `USB-C / Local: ${deviceStore.deviceName || 'Connected'}` : 'USB-C / Local Agent'}
						aria-label={deviceStore.mode === 'local' ? `USB connected: ${deviceStore.deviceName}` : 'USB-C wired status'}
						class="hidden sm:inline-flex items-center justify-center w-7 h-7 rounded-md transition-colors cursor-pointer {deviceStore.mode === 'local'
							? 'text-primary bg-primary/12'
							: 'text-on-surface-variant/80 hover:text-on-surface hover:bg-surface-container/70'}"
					>
						<Icon name="usb" class="w-3.5 h-3.5 shrink-0" />
					</button>

					{@render walletPill(true)}

					<button
						type="button"
						onclick={cycleAppearance}
						title={isDark ? 'Dark theme (click for Light)' : 'Light theme (click for Dark)'}
						aria-label="Theme mode: {appearanceLabel}"
						class="inline-flex items-center justify-center w-7 h-7 rounded-md text-on-surface-variant hover:text-on-surface hover:bg-surface-container/70 cursor-pointer transition-colors shrink-0"
					>
						<Icon name={isDark ? 'moon' : 'sun'} class="w-3.5 h-3.5" />
					</button>

					<span class="hidden sm:inline font-medium text-[11px] text-on-surface-variant tabular-nums pl-1">
						{nowText}
					</span>
				</div>
			</div>
		</header>
	{:else}
		<header
			data-chrome={isLightChrome ? 'light' : 'dark'}
			data-layout-mode="console"
			class="sticky top-0 z-40 w-full bg-surface-container-lowest/85 backdrop-blur-xl border-b border-outline-variant/50 transition-colors duration-200"
		>
			<div class="w-full px-3 sm:px-4 h-9 flex items-center justify-between gap-3">
				<!-- Left: Apple-Style Menu Icon + Active App Name -->
				<div class="flex items-center gap-2 min-w-0">
					<div class="relative flex items-center gap-1.5 shrink-0">
						<button
							type="button"
							onclick={() => desktopStore.toggleAppleMenu()}
							aria-haspopup="menu"
							aria-expanded={desktopStore.appleMenuOpen}
							aria-label="Humbled Menu"
							title="Humbled Menu"
							class="h-6 w-6 rounded-md flex items-center justify-center transition-colors shrink-0 cursor-pointer {desktopStore.appleMenuOpen
								? 'bg-primary text-on-primary'
								: 'text-on-surface hover:bg-surface-container/80'}"
						>
							<HumbledMark variant="mark" class="h-4 w-4" />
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
								class="absolute left-0 top-8 z-50 w-56 rounded-xl border border-outline-variant/80 bg-surface-container-low/98 backdrop-blur-xl shadow-[0_18px_48px_rgba(0,0,0,0.5)] p-1.5 font-sans text-xs text-on-surface"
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
								<a
									href="/"
									role="menuitem"
									onclick={() => desktopStore.closeAppleMenu()}
									class="block px-3 py-1.5 rounded-lg hover:bg-primary/15 hover:text-primary transition-colors"
								>
									Desktop
								</a>
								<button
									type="button"
									role="menuitem"
									onclick={() => {
										desktopStore.closeAppleMenu();
										desktopStore.openLaunchpad();
									}}
									class="w-full text-left px-3 py-1.5 rounded-lg hover:bg-primary/15 hover:text-primary transition-colors cursor-pointer flex items-center justify-between"
								>
									<span>Launchpad…</span>
									<span class="font-mono text-[10px] text-on-surface-variant">⌘K</span>
								</button>
								<button
									type="button"
									role="menuitem"
									onclick={() => {
										desktopStore.closeAppleMenu();
										desktopStore.openGuide();
									}}
									class="w-full text-left px-3 py-1.5 rounded-lg hover:bg-primary/15 hover:text-primary transition-colors cursor-pointer"
								>
									1P* Guide…
								</button>
								<button
									type="button"
									role="menuitem"
									onclick={() => desktopStore.openStory()}
									class="w-full text-left px-3 py-1.5 rounded-lg hover:bg-primary/15 hover:text-primary transition-colors cursor-pointer flex items-center justify-between"
								>
									<span>Replay Story Intro</span>
									<span class="font-mono text-[10px] text-primary">▶</span>
								</button>
								<div class="my-1 border-t border-outline-variant/50"></div>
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
										deviceStore.openAssistant();
									}}
									class="w-full text-left px-3 py-1.5 rounded-lg hover:bg-primary/15 hover:text-primary transition-colors cursor-pointer"
								>
									Bluetooth Assistant…
								</button>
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

						<span class="text-[13px] font-bold text-on-surface tracking-tight whitespace-nowrap pl-1">
							{activeAppName === 'Desktop' ? 'Humbled' : activeAppName}
						</span>
					</div>
				</div>

				<!-- Right: Sleek macOS System Tray (BLE, USB, Compact Device Pill, Sun/Moon Icon, Clock) -->
				<div class="flex items-center gap-1 sm:gap-1.5 shrink-0">
					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						title={deviceStore.mode === 'ble' ? `Bluetooth: ${deviceStore.deviceName || 'BLE Bridge'}` : 'Bluetooth (BLE GATT)'}
						aria-label={deviceStore.mode === 'ble' ? `Bluetooth connected: ${deviceStore.deviceName}` : 'Bluetooth BLE status'}
						class="hidden sm:inline-flex items-center justify-center w-7 h-7 rounded-md transition-colors cursor-pointer {deviceStore.mode === 'ble'
							? 'text-primary bg-primary/12'
							: 'text-on-surface-variant/80 hover:text-on-surface hover:bg-surface-container/70'}"
					>
						<Icon name="bluetooth" class="w-3.5 h-3.5 shrink-0" />
					</button>

					<button
						type="button"
						onclick={() => deviceStore.openConnectModal()}
						title={deviceStore.mode === 'local' ? `USB-C / Local: ${deviceStore.deviceName || 'Local Enclave'}` : 'USB-C / Wired Agent'}
						aria-label={deviceStore.mode === 'local' ? `USB connected: ${deviceStore.deviceName}` : 'USB-C wired status'}
						class="hidden sm:inline-flex items-center justify-center w-7 h-7 rounded-md transition-colors cursor-pointer {deviceStore.mode === 'local'
							? 'text-primary bg-primary/12'
							: 'text-on-surface-variant/80 hover:text-on-surface hover:bg-surface-container/70'}"
					>
						<Icon name="usb" class="w-3.5 h-3.5 shrink-0" />
					</button>

					{@render walletPill(true)}

					<button
						type="button"
						onclick={cycleAppearance}
						title={isDark ? 'Dark theme (click for Light)' : 'Light theme (click for Dark)'}
						aria-label="Theme mode: {appearanceLabel}"
						class="inline-flex items-center justify-center w-7 h-7 rounded-md text-on-surface-variant hover:text-on-surface hover:bg-surface-container/70 cursor-pointer transition-colors shrink-0"
					>
						<Icon name={isDark ? 'moon' : 'sun'} class="w-3.5 h-3.5" />
					</button>

					<span class="hidden sm:inline font-medium text-[11px] text-on-surface-variant tabular-nums pl-1 whitespace-nowrap">
						{nowText}
					</span>

					<button
						type="button"
						onclick={() => (mobileMenuOpen = !mobileMenuOpen)}
						class="md:hidden inline-flex items-center justify-center w-7 h-7 rounded-md text-on-surface hover:bg-surface-container/70 transition-colors cursor-pointer"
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
						<button
							type="button"
							onclick={() => {
								mobileMenuOpen = false;
								desktopStore.openLaunchpad();
							}}
							class="px-3 py-2 rounded-lg border border-primary/40 bg-primary/10 text-primary font-semibold flex items-center justify-between gap-2 cursor-pointer"
						>
							<span>Launchpad (All Apps)</span>
							<span>⌘K</span>
						</button>
						{#each dockApps as item (item.href)}
							{@const active = item.match(page.url.pathname)}
							{@const isBaoForbidden = item.href === '/sandbox-bao' && baoForbidden}
							{@const isActivityForbidden = item.href === '/activity' && activityForbidden}
							{@const isOnboardingDisabled = false}
							{#if isOnboardingDisabled}
								<button
									type="button"
									disabled
									aria-disabled="true"
									class="px-3 py-2 rounded-lg border border-transparent opacity-55 cursor-not-allowed flex items-center justify-between gap-2 text-on-surface-variant"
								>
									<span>{item.label}</span>
									<span class="text-[10px] font-mono text-outline">{onboardingDisabledReason}</span>
								</button>
							{:else if isBaoForbidden}
								<button
									type="button"
									disabled
									aria-disabled="true"
									title={baoTooltip}
									class="px-3 py-2 rounded-lg border border-transparent opacity-55 cursor-not-allowed flex items-center justify-between gap-2 text-on-surface-variant"
								>
									<span>{item.label}</span>
									<span class="text-[10px] font-mono text-outline">⊘ {baoReasonShort}</span>
								</button>
							{:else if isActivityForbidden}
								<button
									type="button"
									disabled
									aria-disabled="true"
									title={activityTooltip}
									class="px-3 py-2 rounded-lg border border-transparent opacity-55 cursor-not-allowed flex items-center justify-between gap-2 text-on-surface-variant"
								>
									<span>{item.label}</span>
									<span class="text-[10px] font-mono text-outline">⊘ {activityReasonShort}</span>
								</button>
							{:else}
								<a
									href={item.href}
									onclick={() => (mobileMenuOpen = false)}
									aria-current={active ? 'page' : undefined}
									class="px-3 py-2 rounded-lg border transition-colors flex items-center justify-between gap-2 {active
										? 'bg-primary/12 text-primary border-primary/45 font-semibold'
										: 'text-on-surface-variant border-transparent hover:text-on-surface hover:bg-surface-container'}"
								>
									<span>{item.label}</span>
								</a>
							{/if}
						{/each}
						<a
							href="/settings"
							onclick={() => (mobileMenuOpen = false)}
							class="px-3 py-2 rounded-lg border transition-colors {settingsOnlyActive
								? 'bg-primary/12 text-primary border-primary/45 font-semibold'
								: 'text-on-surface-variant border-transparent hover:text-on-surface hover:bg-surface-container'}"
						>
							Settings.app
						</a>
						<a
							href="/settings/about"
							onclick={() => (mobileMenuOpen = false)}
							class="px-3 py-2 rounded-lg border transition-colors {aboutActive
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
								title={isDark ? 'Dark theme (click for Light)' : 'Light theme (click for Dark)'}
								class="inline-flex items-center justify-center w-8 h-8 rounded-lg border border-outline-variant/70 bg-surface-container-low text-on-surface cursor-pointer"
							>
								<Icon name={isDark ? 'moon' : 'sun'} class="w-4 h-4" />
							</button>
						</div>
					</nav>
				</div>
			{/if}
		</header>
	{/if}

	<!-- macOS Desktop Canvas (Full viewport dimensions between top menu bar and Dock) -->
	{#if isFocusedPrompt}
		<main class="w-full px-3 sm:px-6 py-4 sm:py-6 relative z-10 flex-1 flex flex-col justify-center">
			{@render children()}
		</main>
	{:else if !deviceStore.isConnected}
		<main class="w-full px-3 sm:px-6 py-8 relative z-10 flex-1 flex flex-col items-center justify-center">
			<div class="max-w-md w-full rounded-2xl border border-outline-variant/60 bg-surface-container-low/90 backdrop-blur-xl p-7 text-center space-y-5 shadow-xl">
				<div class="mx-auto w-12 h-12 rounded-2xl bg-primary/15 border border-primary/30 flex items-center justify-center text-primary">
					<Icon name="usb" class="w-6 h-6" />
				</div>
				<div class="space-y-1.5">
					<h1 class="text-base font-semibold text-on-surface">Connect a Humbled Device</h1>
					<p class="text-xs font-mono text-on-surface-variant">
						Connect via USB-C / WebHID, ESP32 Bluetooth LE, or WASM Sandbox to load Humbled OS apps.
					</p>
				</div>
				<button
					type="button"
					onclick={() => deviceStore.openConnectModal()}
					class="w-full py-2.5 px-4 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold cursor-pointer transition-colors"
				>
					Connect Device →
				</button>
			</div>
		</main>
	{:else}
		<main class="w-full px-2.5 sm:px-4 pt-2 pb-1.5 relative z-10 flex-1 md:min-h-0 flex flex-col">
			<div class="flex-1 md:min-h-0 flex flex-col gap-3 min-w-0">
				{@render children()}
			</div>
		</main>

		<!-- Fixed Minimal macOS Bottom Dock -->
		<footer class="shrink-0 w-full px-4 pt-1 pb-2.5 flex flex-col items-center relative z-30">
			<nav
				data-chrome={isLightChrome ? 'light' : 'dark'}
				aria-label="macOS Dock"
				class="hidden md:flex bg-surface-container-lowest/95 backdrop-blur-xl border border-outline-variant/75 rounded-2xl px-3 py-2 shadow-[0_14px_40px_rgba(0,0,0,0.45)] items-center gap-2.5"
			>
				{#each pinnedDockApps as app (app.href)}
					{@const active = app.match(page.url.pathname)}
					<a
						href={app.href}
						title={app.label}
						aria-label={app.label}
						class="relative group flex flex-col items-center transition-transform duration-150 hover:-translate-y-0.5"
					>
						<AppIcon kind={app.icon} {active} />
						{#if active}
							<span class="absolute -bottom-1.5 w-1 h-1 rounded-full bg-primary"></span>
						{/if}
					</a>
				{/each}

				<button
					type="button"
					title="Launchpad — View All Apps (Ctrl/Cmd + K)"
					aria-label="Launchpad"
					onclick={() => desktopStore.toggleLaunchpad()}
					class="relative group flex flex-col items-center transition-transform duration-150 hover:-translate-y-0.5 cursor-pointer"
				>
					<AppIcon kind="launchpad" active={desktopStore.launchpadOpen} />
					{#if desktopStore.launchpadOpen}
						<span class="absolute -bottom-1.5 w-1 h-1 rounded-full bg-primary"></span>
					{/if}
				</button>

				<a
					href="/settings"
					title="Settings.app"
					aria-label="System Settings"
					class="relative group flex flex-col items-center transition-transform duration-150 hover:-translate-y-0.5"
				>
					<AppIcon kind="settings" active={settingsOnlyActive} />
					{#if settingsOnlyActive}
						<span class="absolute -bottom-1.5 w-1 h-1 rounded-full bg-primary"></span>
					{/if}
				</a>

				{#if dynamicDockApp}
					{@const dynActive = dynamicDockApp.match(page.url.pathname)}
					{@const isBaoForbidden = dynamicDockApp.href === '/sandbox-bao' && baoForbidden}
					{@const isActivityForbidden = dynamicDockApp.href === '/activity' && activityForbidden}
					<span class="w-px h-7 bg-outline-variant/60 mx-0.5" aria-hidden="true"></span>
					{#if isBaoForbidden}
						<button
							type="button"
							disabled
							aria-disabled="true"
							title={baoTooltip}
							aria-label={`${dynamicDockApp.label} (${baoReasonShort})`}
							class="relative group flex flex-col items-center opacity-55 cursor-not-allowed"
						>
							<AppIcon kind={dynamicDockApp.icon} active={dynActive} forbidden={true} />
							{#if dynActive}
								<span class="absolute -bottom-1.5 w-1 h-1 rounded-full bg-primary"></span>
							{/if}
						</button>
					{:else if isActivityForbidden}
						<button
							type="button"
							disabled
							aria-disabled="true"
							title={activityTooltip}
							aria-label={`${dynamicDockApp.label} (${activityReasonShort})`}
							class="relative group flex flex-col items-center opacity-55 cursor-not-allowed"
						>
							<AppIcon kind={dynamicDockApp.icon} active={dynActive} forbidden={true} />
							{#if dynActive}
								<span class="absolute -bottom-1.5 w-1 h-1 rounded-full bg-primary"></span>
							{/if}
						</button>
					{:else}
						<a
							href={dynamicDockApp.href}
							title={dynamicDockApp.href === '/sandbox-bao'
								? baoTooltip
								: dynamicDockApp.href === '/activity'
									? activityTooltip
									: dynamicDockApp.label}
							aria-label={dynamicDockApp.label}
							class="relative group flex flex-col items-center transition-transform duration-150 hover:-translate-y-0.5"
						>
							<AppIcon kind={dynamicDockApp.icon} active={dynActive} />
							{#if dynActive}
								<span class="absolute -bottom-1.5 w-1 h-1 rounded-full bg-primary"></span>
							{/if}
						</a>
					{/if}
				{/if}
			</nav>
		</footer>
	{/if}

	<ConnectDeviceModal />
	{#if !isFocusedPrompt}
		<BluetoothAssistant />
		<SimulatorAssistant />
		<HardwareDaemonAssistant />
	{/if}
	<LaunchpadModal />
	<ProtocolGuideModal />
	<StoryCrawlModal />
	<ToastContainer />
</div>
