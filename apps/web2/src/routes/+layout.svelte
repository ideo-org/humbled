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
	import { relayStore } from '#lib/stores/relay.svelte.js';
	import type { LayoutProps } from './$types.js';

	let { children }: LayoutProps = $props();

	let mobileMenuOpen = $state(false);
	let isEnclaveOnline = $state<boolean | null>(null);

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

	onMount(async () => {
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

<div class="min-h-screen bg-[#0d0f0e] text-on-surface flex flex-col selection:bg-primary/25 selection:text-primary font-sans antialiased">
	<!-- Subtle Cryptographic Obsidian Backdrop -->
	<div class="fixed inset-0 pointer-events-none overflow-hidden z-0">
		<div class="absolute -top-48 left-1/2 -translate-x-1/2 w-[820px] h-[380px] bg-primary/[0.06] blur-[150px] rounded-full"></div>
	</div>

	<!-- Enterprise MPA Top Navigation Bar -->
	<header class="sticky top-0 z-40 w-full bg-surface-container-lowest/85 backdrop-blur-xl border-b border-outline-variant/40">
		<div class="max-w-6xl mx-auto px-4 sm:px-6 h-16 flex items-center justify-between gap-4">
			<div class="flex items-center gap-3 shrink-0">
				<a href="/" class="flex items-center gap-3 group">
					<div class="h-9 w-9 rounded-lg bg-surface-container-low border border-outline-variant/60 p-1.5 flex items-center justify-center group-hover:border-primary/40 transition-colors">
						<img src={logo} alt="Humbled Logo" class="h-full w-full object-contain brightness-110" />
					</div>
					<div>
						<div class="flex items-center gap-2">
							<h1 class="text-sm font-bold tracking-[0.2em] text-on-surface font-mono">
								HUMBLED
							</h1>
							<span class="hidden sm:inline-flex items-center gap-1.5 text-[10px] font-mono px-2 py-0.5 rounded border border-outline-variant/50 bg-surface-container-low text-on-surface-variant uppercase tracking-wider">
								<span
									class="h-1.5 w-1.5 rounded-full {isEnclaveOnline === true
										? 'bg-primary'
										: isEnclaveOnline === false
											? 'bg-outline'
											: 'bg-secondary animate-pulse'}"
								></span>
								<span>{isEnclaveOnline ? 'Enclave Online' : isEnclaveOnline === false ? 'Standalone' : 'Checking'}</span>
							</span>
						</div>
						<p class="hidden sm:block text-[11px] text-on-surface-variant font-mono">
							Your laptop can ask. The chip decides.
						</p>
					</div>
				</a>
			</div>

			<!-- Desktop MPA Links -->
			<nav class="hidden md:flex items-center gap-1.5 font-mono text-xs" aria-label="Primary navigation">
				{#each navItems as item (item.href)}
					{@const active = item.match(page.url.pathname)}
					<a
						href={item.href}
						aria-current={active ? 'page' : undefined}
						class="px-3 py-1.5 rounded-lg transition-all border {active
							? 'bg-primary/10 text-primary border-primary/40 font-semibold shadow-[0_0_12px_rgba(34,229,139,0.12)]'
							: 'text-on-surface-variant border-transparent hover:text-on-surface hover:bg-surface-container-low'}"
					>
						{item.label}
					</a>
				{/each}
			</nav>

			<!-- Mobile Nav Toggle -->
			<button
				type="button"
				onclick={() => (mobileMenuOpen = !mobileMenuOpen)}
				class="md:hidden inline-flex items-center justify-center w-9 h-9 rounded-lg border border-outline-variant/60 bg-surface-container-low text-on-surface hover:border-primary/40 hover:text-primary transition-colors cursor-pointer"
				aria-label={mobileMenuOpen ? 'Close menu' : 'Open menu'}
				aria-expanded={mobileMenuOpen}
			>
				<Icon name={mobileMenuOpen ? 'close' : 'menu'} class="w-5 h-5" />
			</button>
		</div>

		{#if mobileMenuOpen}
			<div class="md:hidden border-t border-outline-variant/40 bg-surface-container-lowest/95 px-4 py-3">
				<nav class="flex flex-col gap-1.5 font-mono text-xs" aria-label="Mobile navigation">
					{#each navItems as item (item.href)}
						{@const active = item.match(page.url.pathname)}
						<a
							href={item.href}
							onclick={() => (mobileMenuOpen = false)}
							aria-current={active ? 'page' : undefined}
							class="px-3 py-2 rounded-lg border transition-colors {active
								? 'bg-primary/10 text-primary border-primary/40 font-semibold'
								: 'text-on-surface-variant border-transparent hover:text-on-surface hover:bg-surface-container-low'}"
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
	<footer class="w-full border-t border-outline-variant/40 bg-surface-container-lowest/60 relative z-10">
		<div class="max-w-6xl mx-auto px-4 sm:px-6 py-5 flex flex-col sm:flex-row items-center justify-between gap-2 text-xs font-mono text-on-surface-variant">
			<div class="flex items-center gap-2">
				<span class="text-on-surface font-semibold">Humbled</span>
				<span class="text-outline">•</span>
				<span>Hardware-Enforced SSH Authentication</span>
			</div>
			<div class="flex items-center gap-3 text-[11px] text-outline">
				<a
					href="https://humbled.ideomind.org"
					target="_blank"
					rel="noopener noreferrer"
					class="hover:text-primary transition-colors"
				>
					humbled.ideomind.org
				</a>
				<span>•</span>
				<a href="/onboarding" class="hover:text-primary transition-colors">
					Onboarding
				</a>
				<span>•</span>
				<a href="/sandbox" class="hover:text-primary transition-colors">
					Sandbox
				</a>
			</div>
		</div>
	</footer>
</div>
