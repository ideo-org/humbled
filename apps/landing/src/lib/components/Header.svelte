<script lang="ts">
	import { slide } from 'svelte/transition';
	import logo from '#lib/assets/humbled-logo.png';
	import Icon from '#lib/components/Icon.svelte';
	import { APP_URL, GITHUB_REPO_URL, HEADER_NAV_LINKS, NAV_LINKS } from '#lib/data/landing.js';

	interface Props {
		activeSection?: string;
	}

	let { activeSection = '' }: Props = $props();
	let mobileMenuOpen = $state(false);

	function closeMenu() {
		mobileMenuOpen = false;
	}
</script>

<header
	class="fixed top-0 left-0 right-0 z-50 bg-surface-container-lowest/90 backdrop-blur-xl border-b border-outline-variant/40"
>
	<div class="h-16 max-w-7xl mx-auto px-margin lg:px-8 flex items-center justify-between gap-4">
		<!-- Logo always navigates to landing home (/) -->
		<div class="flex items-center gap-3 shrink-0">
			<a class="flex items-center gap-2.5 group shrink-0" href="/" aria-label="Humbled landing page">
				<img
					src={logo}
					alt="Humbled"
					class="h-6 w-auto object-contain transition-transform duration-200 group-hover:scale-105 brightness-0 invert"
				/>
			</a>
			<span
				class="hidden sm:inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full border border-primary/25 bg-primary/10 text-primary font-mono-sm text-[10px] font-semibold uppercase tracking-wider shrink-0"
			>
				<span class="w-1.5 h-1.5 rounded-full bg-primary"></span>
				<span>Baochip-1x · v2</span>
			</span>
		</div>

		<!-- Primary desktop nav -->
		<nav class="hidden lg:flex items-center gap-1.5 text-body-sm font-mono-sm" aria-label="Primary">
			{#each HEADER_NAV_LINKS as item (item.href)}
				{@const isActive = activeSection === item.id}
				<a
					class="px-3 py-1.5 rounded-lg transition-colors whitespace-nowrap {isActive
						? 'text-primary bg-surface-container font-medium border border-outline-variant/50'
						: 'text-on-surface-variant hover:text-on-surface hover:bg-surface-container-low border border-transparent'}"
					href="/{item.href}"
					aria-current={isActive ? 'location' : undefined}
				>
					{item.label}
				</a>
			{/each}
		</nav>

		<!-- Action cluster + Hamburger Menu -->
		<div class="flex items-center gap-2 shrink-0">
			<a
				class="hidden xl:inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container-low hover:bg-surface-container hover:border-primary/40 text-on-surface text-mono-sm font-mono-sm transition-colors"
				href={GITHUB_REPO_URL}
				rel="noopener noreferrer"
				target="_blank"
				title="Inspect open-source repository on GitHub"
			>
				<Icon name="terminal" class="w-3.5 h-3.5 text-primary" />
				<span>GitHub</span>
			</a>

			<a
				class="hidden sm:inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg border border-primary/45 bg-primary/10 hover:bg-primary/20 text-primary font-mono-sm text-mono-sm font-semibold transition-colors whitespace-nowrap"
				href={APP_URL}
				target="_blank"
				rel="noopener noreferrer"
			>
				<span>Open App</span>
				<Icon name="open_in_new" class="w-3.5 h-3.5" />
			</a>

			<a
				class="hidden md:inline-flex items-center justify-center px-3.5 py-1.5 rounded-lg bg-primary-container text-on-primary-container hover:bg-primary font-headline-sm text-body-sm font-semibold transition-colors whitespace-nowrap"
				href="/#request-access"
			>
				Request Early Access
			</a>

			<button
				type="button"
				class="lg:hidden inline-flex items-center justify-center w-10 h-10 rounded-lg border border-outline-variant/60 bg-surface-container-low text-on-surface hover:border-primary/50 hover:text-primary transition-colors cursor-pointer"
				aria-label={mobileMenuOpen ? 'Close navigation menu' : 'Open navigation menu'}
				aria-expanded={mobileMenuOpen}
				onclick={() => (mobileMenuOpen = !mobileMenuOpen)}
			>
				<Icon name={mobileMenuOpen ? 'close' : 'menu'} class="w-5 h-5" />
			</button>
		</div>
	</div>

	{#if mobileMenuOpen}
		<div
			transition:slide={{ duration: 200 }}
			class="lg:hidden border-t border-outline-variant/40 bg-surface-container-lowest/98 backdrop-blur-xl shadow-2xl"
		>
			<nav
				class="max-w-7xl mx-auto px-margin py-space-md flex flex-col gap-1.5 font-mono-sm text-mono-md"
				aria-label="Mobile navigation"
			>
				{#each NAV_LINKS as item (item.href)}
					{@const isActive = activeSection === item.id}
					<a
						href="/{item.href}"
						onclick={closeMenu}
						class="py-2.5 px-3 rounded-lg transition-colors flex items-center justify-between {isActive
							? 'text-primary bg-surface-container font-medium border border-outline-variant/50'
							: 'text-on-surface-variant hover:text-primary hover:bg-surface-container-low'}"
					>
						<span>{item.label}</span>
					</a>
				{/each}

				<div class="grid grid-cols-1 sm:grid-cols-2 gap-2 pt-2 mt-1 border-t border-outline-variant/40">
					<a
						href={APP_URL}
						target="_blank"
						rel="noopener noreferrer"
						onclick={closeMenu}
						class="inline-flex items-center justify-center gap-2 py-2.5 px-3 rounded-lg border border-primary/45 bg-primary/10 text-primary font-semibold"
					>
						<span>Launch Web App</span>
						<Icon name="open_in_new" class="w-3.5 h-3.5 shrink-0" />
					</a>
					<a
						href="/#request-access"
						onclick={closeMenu}
						class="inline-flex items-center justify-center gap-2 py-2.5 px-3 rounded-lg bg-primary-container text-on-primary-container font-semibold"
					>
						<span>Request Early Access</span>
						<Icon name="bolt" class="w-4 h-4 shrink-0" />
					</a>
				</div>

				<a
					href={GITHUB_REPO_URL}
					rel="noopener noreferrer"
					target="_blank"
					onclick={closeMenu}
					class="inline-flex items-center justify-center gap-2 py-2.5 px-3 rounded-lg border border-outline-variant/50 bg-surface-container-low text-on-surface hover:text-primary"
				>
					<Icon name="terminal" class="w-4 h-4 text-primary" />
					<span>Inspect Source on GitHub (ideo-org/humbled)</span>
				</a>
			</nav>
		</div>
	{/if}
</header>
