<script lang="ts">
	import logo from '#lib/assets/humbled-logo.png';
	import Icon from '#lib/components/Icon.svelte';
	import { GITHUB_REPO_URL, NAV_LINKS } from '#lib/data/landing.js';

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
	class="fixed top-0 left-0 right-0 z-50 bg-surface-container-lowest/85 backdrop-blur-xl border-b border-outline-variant/40"
>
	<div class="h-16 max-w-7xl mx-auto px-margin lg:px-8 flex items-center justify-between gap-space-md">
		<div class="flex items-center gap-3 shrink-0">
			<a class="flex items-center gap-space-xs group shrink-0" href="/#top" aria-label="Humbled home">
				<img
					src={logo}
					alt="Humbled"
					class="h-6 w-auto object-contain transition-transform group-hover:scale-105 brightness-0 invert"
				/>
			</a>
			<div
				class="hidden 2xl:flex items-center gap-1.5 px-2 py-0.5 rounded border border-primary/20 bg-surface-container-low text-primary font-label-caps text-label-caps uppercase shrink-0"
			>
				<span class="w-1.5 h-1.5 rounded-full bg-primary animate-pulse"></span>
				<span>BAOCHIP-1X // RV32EC</span>
			</div>
		</div>

		<nav
			class="hidden xl:flex items-center gap-4 2xl:gap-space-lg text-body-sm font-mono-sm min-w-0"
			aria-label="Primary"
		>
			{#each NAV_LINKS as item (item.href)}
				{@const isActive = activeSection === item.id}
				<a
					class="transition-colors whitespace-nowrap {isActive
						? 'text-primary font-medium'
						: 'text-on-surface-variant hover:text-primary'}"
					href="/{item.href}"
					aria-current={isActive ? 'location' : undefined}
				>
					{item.label}
				</a>
			{/each}
		</nav>

		<div class="flex items-center gap-space-sm shrink-0">
			<a
				class="hidden md:inline-flex items-center gap-1.5 px-3 py-1.5 rounded border border-outline-variant/60 bg-surface-container-low hover:bg-surface-container hover:border-primary/40 text-on-surface text-mono-sm font-mono-sm transition-all"
				href={GITHUB_REPO_URL}
				rel="noopener noreferrer"
				target="_blank"
			>
				<Icon name="terminal" class="w-4 h-4 text-primary" />
				<span>ideo-org/humbled</span>
			</a>

			<a
				class="inline-flex items-center justify-center px-3.5 sm:px-4 py-1.5 rounded bg-primary-container text-on-primary-container hover:bg-primary font-headline-sm text-body-sm font-semibold transition-all shadow-[0_0_16px_rgba(34,229,139,0.3)] hover:shadow-[0_0_24px_rgba(34,229,139,0.5)]"
				href="/#request-access"
			>
				Request early access
			</a>

			<button
				type="button"
				class="xl:hidden inline-flex items-center justify-center w-9 h-9 rounded border border-outline-variant/60 bg-surface-container-low text-on-surface hover:border-primary/40 hover:text-primary transition-colors cursor-pointer"
				aria-label={mobileMenuOpen ? 'Close navigation menu' : 'Open navigation menu'}
				aria-expanded={mobileMenuOpen}
				onclick={() => (mobileMenuOpen = !mobileMenuOpen)}
			>
				<Icon name={mobileMenuOpen ? 'close' : 'menu'} class="w-5 h-5" />
			</button>
		</div>
	</div>

	{#if mobileMenuOpen}
		<div class="xl:hidden border-t border-outline-variant/40 bg-surface-container-lowest/95 backdrop-blur-xl">
			<nav
				class="max-w-7xl mx-auto px-margin py-space-md flex flex-col gap-space-sm font-mono-sm text-mono-md"
				aria-label="Mobile navigation"
			>
				{#each NAV_LINKS as item (item.href)}
					{@const isActive = activeSection === item.id}
					<a
						href="/{item.href}"
						onclick={closeMenu}
						class="py-1.5 px-2 rounded transition-colors {isActive
							? 'text-primary bg-surface-container-low font-medium'
							: 'text-on-surface-variant hover:text-primary hover:bg-surface-container-low'}"
					>
						{item.label}
					</a>
				{/each}
				<a
					href={GITHUB_REPO_URL}
					rel="noopener noreferrer"
					target="_blank"
					onclick={closeMenu}
					class="md:hidden mt-1 inline-flex items-center gap-2 py-2 px-2 rounded border border-outline-variant/50 bg-surface-container-low text-on-surface hover:text-primary"
				>
					<Icon name="terminal" class="w-4 h-4 text-primary" />
					<span>ideo-org/humbled</span>
				</a>
			</nav>
		</div>
	{/if}
</header>
