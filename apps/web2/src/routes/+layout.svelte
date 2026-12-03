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
	import logo from '#lib/assets/logo.png';
	import ConnectDeviceModal from '#lib/components/ConnectDeviceModal.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import type { LayoutProps } from './$types.js';

	let { children }: LayoutProps = $props();

	type AppearanceMode = 'dark' | 'light-header' | 'light';

	let mobileMenuOpen = $state(false);
	let appearance = $state<AppearanceMode>('dark');

	const navItems = [
		{ href: '/', label: 'Overview', match: (p: string) => p === '/' },
		{
			href: '/onboarding',
			label: 'Onboarding',
			match: (p: string) => p.startsWith('/onboarding')
		},
		{
			href: '/oauth/device',
			label: 'Device Auth',
			match: (p: string) => p.startsWith('/oauth/device') || p.startsWith('/auth/device')
		},
		{
			href: '/sandbox',
			label: 'Sandbox',
			match: (p: string) => p.startsWith('/sandbox') || p.startsWith('/playground')
		}
		// SOFT-DISABLED ROUTES: Multi-key & ongoing host configuration routes (/settings, /usb, /esp32)
		// remain on disk for future expansion, unmounted in favor of one-time /onboarding + single SSH key.
	];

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

	onMount(async () => {
		if (typeof window !== 'undefined') {
			try {
				const saved = window.localStorage.getItem('humbled_appearance_mode');
				if (saved === 'dark' || saved === 'light-header' || saved === 'light') {
					applyAppearance(saved);
				}
			} catch {
				// Ignore storage errors
			}
		}
		await deviceStore.autoProbeOnStartup();
	});
</script>

<svelte:head>
	<title>Humbled — Hardware-Enforced SSH Authentication</title>
	<meta
		name="description"
		content="Zero-trust hardware enclave SSH signing and one-time device authorization"
	/>
	<link rel="icon" type="image/png" href={logo} />
</svelte:head>

{#snippet walletPill(compact = false)}
	<button
		type="button"
		data-testid="connect-wallet-pill"
		onclick={() => deviceStore.openConnectModal()}
		class="inline-flex items-center gap-2 rounded-full border font-mono font-semibold transition-all cursor-pointer whitespace-nowrap {compact
			? 'px-3 py-1 text-[11px]'
			: 'px-3 py-1.5 text-xs'} {deviceStore.isConnected
			? deviceStore.mode === 'wasm'
				? 'border-amber-400/50 bg-amber-500/10 hover:bg-amber-500/20 text-amber-300'
				: 'border-primary/50 bg-primary/12 hover:bg-primary/20 text-primary shadow-[0_0_14px_rgba(34,229,139,0.18)]'
			: compact
				? 'border-outline-variant/70 bg-surface-container-low hover:border-primary/50 text-on-surface'
				: 'border-primary/50 bg-primary-container hover:bg-primary text-on-primary-container shadow-[0_0_16px_rgba(34,229,139,0.28)]'}"
	>
		{#if deviceStore.isConnected}
			<span
				class="rounded-full shrink-0 {compact ? 'h-1.5 w-1.5' : 'h-2 w-2'} {deviceStore.mode === 'wasm'
					? 'bg-amber-400 animate-pulse'
					: deviceStore.dabaoOnline
						? 'bg-primary animate-pulse'
						: 'bg-amber-400'}"
			></span>
			<span>{deviceStore.transportBadge}</span>
			{#if deviceStore.shortFingerprint}
				<span class="hidden sm:inline opacity-80">· {deviceStore.shortFingerprint}</span>
			{/if}
		{:else}
			<Icon name="bluetooth" class="w-3.5 h-3.5 shrink-0 {compact ? 'text-primary' : ''}" />
			<span>Connect Device</span>
		{/if}
	</button>
{/snippet}

<div class="min-h-screen bg-background text-on-surface flex flex-col selection:bg-primary/25 selection:text-primary font-sans antialiased transition-colors duration-200">
	<!-- Subtle Cryptographic Obsidian Backdrop -->
	<div class="fixed inset-0 pointer-events-none overflow-hidden z-0">
		<div class="absolute -top-48 left-1/2 -translate-x-1/2 w-[820px] h-[380px] bg-primary/[0.06] blur-[150px] rounded-full"></div>
	</div>

	<!-- Minimal Prompt Header (/oauth/device, /sign) vs Full Console Header -->
	{#if isFocusedPrompt}
		<header
			data-chrome={isLightChrome ? 'light' : 'dark'}
			data-layout-mode="prompt"
			class="w-full border-b border-outline-variant/40 bg-surface-container-lowest/80 backdrop-blur-md relative z-40"
		>
			<div class="max-w-3xl mx-auto px-4 sm:px-6 h-14 flex items-center justify-between gap-3">
				<a
					href="/"
					title="Open full Humbled Console"
					class="inline-flex items-center gap-2.5 group"
				>
					<div class="h-7 w-7 rounded-md bg-[#0d0f0e] border border-outline-variant/70 p-1 flex items-center justify-center group-hover:border-primary/60 transition-colors shrink-0">
						<img src={logo} alt="Humbled Logo" class="h-full w-full object-contain brightness-110" />
					</div>
					<span class="font-mono text-sm font-bold tracking-[0.16em] text-on-surface group-hover:text-primary transition-colors">
						HUMBLED
					</span>
					<span class="hidden sm:inline text-[10px] font-mono uppercase tracking-wider text-on-surface-variant border-l border-outline-variant/50 pl-2.5">
						{page.url.pathname.startsWith('/sign') ? 'Hardware Sign' : 'Device Auth'}
					</span>
				</a>

				{@render walletPill(true)}
			</div>
		</header>
	{:else}
		<!-- Top Navigation Bar with dApp-style Connect Device Pill & Landing Logo Link -->
		<header
			data-chrome={isLightChrome ? 'light' : 'dark'}
			data-layout-mode="console"
			class="sticky top-0 z-40 w-full bg-surface-container-lowest/95 backdrop-blur-xl border-b border-outline-variant/60 transition-colors duration-200"
		>
			<div class="max-w-6xl mx-auto px-4 sm:px-6 min-h-16 py-2 flex items-center justify-between gap-3">
				<!-- Logo links back to the Humbled landing page -->
				<div class="flex items-center gap-3 shrink-0">
					<a
						href="https://humbled.ideomind.org"
						title="Back to Humbled landing page (humbled.ideomind.org)"
						class="flex items-center gap-3 group"
					>
						<div class="h-9 w-9 rounded-lg bg-[#0d0f0e] border border-outline-variant/70 p-1.5 flex items-center justify-center group-hover:border-primary/60 transition-colors shrink-0 shadow-sm">
							<img src={logo} alt="Humbled Logo" class="h-full w-full object-contain brightness-110" />
						</div>
						<div>
							<div class="flex items-center gap-2">
								<h1 class="text-base font-bold tracking-[0.18em] text-on-surface group-hover:text-primary transition-colors font-mono leading-none whitespace-nowrap">
									HUMBLED
								</h1>
								<span class="hidden xl:inline-flex items-center gap-1 text-[10px] font-mono px-1.5 py-0.5 rounded bg-surface-container-low border border-outline-variant/60 text-on-surface-variant">
									APP
								</span>
							</div>
							<p class="hidden lg:block text-[11px] text-on-surface-variant font-mono mt-0.5 whitespace-nowrap">
								Your laptop can ask. The chip decides.
							</p>
						</div>
					</a>
				</div>

				<!-- Desktop Primary Links -->
				<nav class="hidden md:flex items-center gap-1 font-mono text-xs" aria-label="Primary navigation">
					{#each navItems as item (item.href)}
						{@const active = item.match(page.url.pathname)}
						<a
							href={item.href}
							aria-current={active ? 'page' : undefined}
							class="px-2.5 lg:px-3 py-1.5 rounded-lg transition-all border whitespace-nowrap {active
								? 'bg-primary/12 text-primary border-primary/45 font-semibold shadow-sm'
								: 'text-on-surface-variant border-transparent hover:text-on-surface hover:bg-surface-container'}"
						>
							{item.label}
						</a>
					{/each}
				</nav>

				<!-- Right dApp Connect Pill + Theme + Mobile Hamburger -->
				<div class="flex items-center gap-2 shrink-0">
					{@render walletPill(false)}

					<button
						type="button"
						onclick={cycleAppearance}
						title="Switch header & theme appearance (Obsidian Dark, Light Bar, or Daylight)"
						aria-label="Theme mode: {appearanceLabel}"
						class="hidden sm:inline-flex px-2.5 py-1.5 rounded-lg border border-outline-variant/70 bg-surface-container-low hover:border-primary/50 text-xs font-mono font-semibold text-on-surface cursor-pointer transition-colors whitespace-nowrap shrink-0"
					>
						◐ {appearanceLabel}
					</button>

					<button
						type="button"
						onclick={() => (mobileMenuOpen = !mobileMenuOpen)}
						class="md:hidden inline-flex items-center justify-center w-9 h-9 rounded-lg border border-outline-variant/70 bg-surface-container-low text-on-surface hover:border-primary/40 hover:text-primary transition-colors cursor-pointer"
						aria-label={mobileMenuOpen ? 'Close menu' : 'Open menu'}
						aria-expanded={mobileMenuOpen}
					>
						<Icon name={mobileMenuOpen ? 'close' : 'menu'} class="w-5 h-5" />
					</button>
				</div>
			</div>

			{#if mobileMenuOpen}
				<div
					transition:slide={{ duration: 180 }}
					class="md:hidden border-t border-outline-variant/50 bg-surface-container-lowest/98 px-4 py-3"
				>
					<nav class="flex flex-col gap-1.5 font-mono text-sm" aria-label="Mobile navigation">
						{#each navItems as item (item.href)}
							{@const active = item.match(page.url.pathname)}
							<a
								href={item.href}
								onclick={() => (mobileMenuOpen = false)}
								aria-current={active ? 'page' : undefined}
								class="px-3.5 py-2.5 rounded-lg border transition-colors {active
									? 'bg-primary/12 text-primary border-primary/45 font-semibold'
									: 'text-on-surface-variant border-transparent hover:text-on-surface hover:bg-surface-container'}"
							>
								{item.label}
							</a>
						{/each}
						<div class="pt-2 mt-1 border-t border-outline-variant/40 flex items-center justify-between gap-2">
							<a
								href="https://humbled.ideomind.org"
								onclick={() => (mobileMenuOpen = false)}
								class="text-xs text-primary hover:underline px-2 py-1"
							>
								← humbled.ideomind.org
							</a>
							<button
								type="button"
								onclick={cycleAppearance}
								aria-label="Mobile theme mode: {appearanceLabel}"
								class="px-2.5 py-1.5 rounded-lg border border-outline-variant/70 bg-surface-container-low text-xs font-mono font-semibold text-on-surface cursor-pointer"
							>
								◐ {appearanceLabel}
							</button>
						</div>
					</nav>
				</div>
			{/if}
		</header>
	{/if}

	<!-- Main Content -->
	<main class="w-full {isFocusedPrompt ? 'max-w-3xl flex flex-col justify-center' : 'max-w-6xl'} mx-auto px-4 sm:px-6 py-6 sm:py-8 relative z-10 flex-1">
		{@render children()}
	</main>

	<!-- Footer omitted on distraction-free CLI prompts -->
	{#if !isFocusedPrompt}
		<footer
			data-chrome={isLightChrome ? 'light' : 'dark'}
			class="w-full border-t border-outline-variant/60 bg-surface-container-lowest/90 relative z-10 transition-colors duration-200"
		>
			<div class="max-w-6xl mx-auto px-4 sm:px-6 py-5 flex flex-col sm:flex-row items-center justify-between gap-3 text-xs sm:text-sm font-mono text-on-surface-variant">
				<div class="flex items-center gap-2">
					<a href="https://humbled.ideomind.org" class="text-on-surface font-semibold hover:text-primary transition-colors">Humbled</a>
					<span class="text-outline">•</span>
					<span>Hardware-Enforced SSH Authentication</span>
				</div>
				<div class="flex items-center gap-3 text-xs sm:text-sm text-on-surface-variant">
					<a
						href="https://humbled.ideomind.org"
						target="_blank"
						rel="noopener noreferrer"
						class="hover:text-primary transition-colors"
					>
						humbled.ideomind.org
					</a>
					<span class="text-outline">•</span>
					<a href="/onboarding" class="hover:text-primary transition-colors">
						Onboarding
					</a>
					<span class="text-outline">•</span>
					<a href="/sandbox" class="hover:text-primary transition-colors">
						Sandbox
					</a>
				</div>
			</div>
		</footer>
	{/if}

	<ConnectDeviceModal />
</div>
