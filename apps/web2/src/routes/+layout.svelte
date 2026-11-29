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
	import { page } from '$app/state';
	import logo from '#lib/assets/logo.png';
	import Icon from '#lib/components/Icon.svelte';
	import { fetchSignerInfo } from '#lib/stores/api.js';
	import type { LayoutProps } from './$types.js';

	let { children }: LayoutProps = $props();

	type AppearanceMode = 'dark' | 'light-header' | 'light';

	let mobileMenuOpen = $state(false);
	let isEnclaveOnline = $state<boolean | null>(null);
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
		const res = await fetchSignerInfo();
		isEnclaveOnline = Boolean(res.ok && res.data);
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

<div class="min-h-screen bg-background text-on-surface flex flex-col selection:bg-primary/25 selection:text-primary font-sans antialiased transition-colors duration-200">
	<!-- Subtle Cryptographic Obsidian Backdrop -->
	<div class="fixed inset-0 pointer-events-none overflow-hidden z-0">
		<div class="absolute -top-48 left-1/2 -translate-x-1/2 w-[820px] h-[380px] bg-primary/[0.06] blur-[150px] rounded-full"></div>
	</div>

	<!-- Enterprise MPA Top Navigation Bar (supports both Dark Obsidian & crisp Light Header surfaces) -->
	<header
		data-chrome={isLightChrome ? 'light' : 'dark'}
		class="sticky top-0 z-40 w-full bg-surface-container-lowest/95 backdrop-blur-xl border-b border-outline-variant/60 transition-colors duration-200"
	>
		<div class="max-w-6xl mx-auto px-4 sm:px-6 min-h-16 py-1.5 flex items-center justify-between gap-3">
			<div class="flex items-center gap-3 shrink-0">
				<a href="/" class="flex items-center gap-3 group">
					<div class="h-10 w-10 rounded-lg bg-[#0d0f0e] border border-outline-variant/70 p-1.5 flex items-center justify-center group-hover:border-primary/50 transition-colors shrink-0 shadow-sm">
						<img src={logo} alt="Humbled Logo" class="h-full w-full object-contain brightness-110" />
					</div>
					<div>
						<div class="flex items-center gap-2">
							<h1 class="text-base sm:text-lg font-bold tracking-[0.18em] text-on-surface font-mono leading-none whitespace-nowrap">
								HUMBLED
							</h1>
							<span class="hidden sm:inline-flex items-center gap-1.5 text-xs font-mono font-medium px-2 py-0.5 rounded-md border border-outline-variant/70 bg-surface-container-low text-on-surface-variant uppercase tracking-wider whitespace-nowrap">
								<span
									class="h-2 w-2 rounded-full {isEnclaveOnline === true
										? 'bg-primary'
										: isEnclaveOnline === false
											? 'bg-outline'
											: 'bg-secondary animate-pulse'}"
								></span>
								<span>{isEnclaveOnline ? 'Enclave Online' : isEnclaveOnline === false ? 'Standalone' : 'Checking'}</span>
							</span>
						</div>
						<p class="hidden sm:block text-xs text-on-surface-variant font-mono mt-1 whitespace-nowrap">
							Your laptop can ask. The chip decides.
						</p>
					</div>
				</a>
			</div>

			<!-- Desktop MPA Links + Theme Switcher -->
			<div class="hidden md:flex items-center gap-1.5 shrink-0">
				<nav class="flex items-center gap-1 font-mono text-sm" aria-label="Primary navigation">
					{#each navItems as item (item.href)}
						{@const active = item.match(page.url.pathname)}
						<a
							href={item.href}
							aria-current={active ? 'page' : undefined}
							class="px-3 py-1.5 rounded-lg transition-all border whitespace-nowrap {active
								? 'bg-primary/12 text-primary border-primary/45 font-semibold shadow-sm'
								: 'text-on-surface-variant border-transparent hover:text-on-surface hover:bg-surface-container'}"
						>
							{item.label}
						</a>
					{/each}
				</nav>

				<button
					type="button"
					onclick={cycleAppearance}
					title="Switch header & theme appearance (Obsidian Dark, Light Bar, or Daylight)"
					aria-label="Theme mode: {appearanceLabel}"
					class="ml-1 px-2.5 py-1.5 rounded-lg border border-outline-variant/70 bg-surface-container-low hover:border-primary/50 text-xs font-mono font-semibold text-on-surface cursor-pointer transition-colors whitespace-nowrap shrink-0"
				>
					◐ {appearanceLabel}
				</button>
			</div>

			<!-- Mobile Nav & Theme Controls -->
			<div class="md:hidden flex items-center gap-2">
				<button
					type="button"
					onclick={cycleAppearance}
					aria-label="Theme mode: {appearanceLabel}"
					class="px-2.5 py-1.5 rounded-lg border border-outline-variant/70 bg-surface-container-low text-xs font-mono font-semibold text-on-surface cursor-pointer"
				>
					{appearanceLabel}
				</button>
				<button
					type="button"
					onclick={() => (mobileMenuOpen = !mobileMenuOpen)}
					class="inline-flex items-center justify-center w-10 h-10 rounded-lg border border-outline-variant/70 bg-surface-container-low text-on-surface hover:border-primary/40 hover:text-primary transition-colors cursor-pointer"
					aria-label={mobileMenuOpen ? 'Close menu' : 'Open menu'}
					aria-expanded={mobileMenuOpen}
				>
					<Icon name={mobileMenuOpen ? 'close' : 'menu'} class="w-5 h-5" />
				</button>
			</div>
		</div>

		{#if mobileMenuOpen}
			<div class="md:hidden border-t border-outline-variant/50 bg-surface-container-lowest/98 px-4 py-3">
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
				</nav>
			</div>
		{/if}
	</header>

	<!-- Main Content -->
	<main class="w-full max-w-6xl mx-auto px-4 sm:px-6 py-6 sm:py-8 relative z-10 flex-1">
		{@render children()}
	</main>

	<!-- Clean Enterprise Footer -->
	<footer
		data-chrome={isLightChrome ? 'light' : 'dark'}
		class="w-full border-t border-outline-variant/60 bg-surface-container-lowest/90 relative z-10 transition-colors duration-200"
	>
		<div class="max-w-6xl mx-auto px-4 sm:px-6 py-5 flex flex-col sm:flex-row items-center justify-between gap-3 text-xs sm:text-sm font-mono text-on-surface-variant">
			<div class="flex items-center gap-2">
				<span class="text-on-surface font-semibold">Humbled</span>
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
</div>
