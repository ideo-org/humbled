<script lang="ts">
	import { slide } from 'svelte/transition';
	import HumbledLogo from '#lib/components/HumbledLogo.svelte';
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
	class="fixed top-0 left-0 right-0 z-50 bg-obsidian-canvas/85 backdrop-blur-md border-b border-hairline-border"
>
	<div class="h-16 max-w-7xl mx-auto px-margin lg:px-8 flex items-center justify-between gap-4">
		<!-- Logo + v2.0 Pill -->
		<div class="flex items-center gap-2.5 shrink-0">
			<a class="flex items-center gap-2 group shrink-0" href="/" aria-label="Humbled landing page">
				<HumbledLogo class="h-6 w-auto text-light-ink transition-transform duration-150 group-hover:scale-105" />
			</a>
			<span
				class="hidden sm:inline-flex items-center gap-1.5 px-2 py-0.5 rounded-xs border border-silicon-teal-dim bg-silicon-teal-tint text-silicon-teal font-mono text-[11px] font-semibold uppercase tracking-wider shrink-0"
			>
				<span class="w-1.5 h-1.5 rounded-full bg-silicon-teal animate-pulse"></span>
				<span>v2.0</span>
			</span>
		</div>

		<!-- Primary Desktop Nav -->
		<nav class="hidden lg:flex items-center gap-1 text-body-sm font-mono-sm" aria-label="Primary">
			{#each HEADER_NAV_LINKS as item (item.href)}
				{@const isActive = activeSection === item.id}
				<a
					class="px-2.5 py-1.5 rounded-sm transition-colors whitespace-nowrap {isActive
						? 'text-silicon-teal bg-silicon-teal-tint border border-silicon-teal-dim font-semibold'
						: 'text-slate-body hover:text-light-ink hover:bg-carbon-card border border-transparent'}"
					href="/{item.href}"
					aria-current={isActive ? 'location' : undefined}
				>
					{item.label}
				</a>
			{/each}
		</nav>

		<!-- Action Cluster + Hamburger -->
		<div class="flex items-center gap-2 shrink-0">
			<a
				href="/llms.txt"
				target="_blank"
				rel="noopener noreferrer"
				class="hidden xl:inline-flex items-center font-mono text-mono-sm text-slate-muted bg-carbon-card border border-hairline-border px-2.5 py-1.5 rounded-sm hover:text-light-ink hover:border-slate-muted transition-colors"
				title="Machine-readable AI agent instructions"
			>
				/llms.txt
			</a>

			<a
				class="hidden sm:inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-sm border border-hairline-border bg-carbon-card hover:bg-carbon-elevated hover:border-silicon-teal/40 text-slate-body hover:text-light-ink text-mono-sm font-mono transition-colors"
				href={GITHUB_REPO_URL}
				rel="noopener noreferrer"
				target="_blank"
				title="Inspect open-source GPLv3 repository on GitHub"
			>
				<Icon name="code" class="w-3.5 h-3.5 text-silicon-teal" />
				<span>GPLv3</span>
			</a>

			<a
				class="hidden sm:inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-sm bg-silicon-teal text-on-primary hover:opacity-90 font-sans text-body-sm font-semibold transition-opacity whitespace-nowrap"
				href={APP_URL}
				target="_blank"
				rel="noopener noreferrer"
			>
				<span>Launch App</span>
				<Icon name="open_in_new" class="w-3.5 h-3.5" />
			</a>

			<button
				type="button"
				class="lg:hidden inline-flex items-center justify-center w-10 h-10 rounded-sm border border-hairline-border bg-carbon-card text-light-ink hover:border-silicon-teal/60 hover:text-silicon-teal transition-colors cursor-pointer"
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
			class="lg:hidden border-t border-hairline-border bg-obsidian-canvas/98 backdrop-blur-xl shadow-2xl"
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
						class="py-2.5 px-3 rounded-sm transition-colors flex items-center justify-between {isActive
							? 'text-silicon-teal bg-silicon-teal-tint font-semibold border border-silicon-teal-dim'
							: 'text-slate-body hover:text-silicon-teal hover:bg-carbon-card'}"
					>
						<span>{item.label}</span>
					</a>
				{/each}

				<div class="grid grid-cols-1 sm:grid-cols-2 gap-2 pt-2 mt-1 border-t border-hairline-border">
					<a
						href={APP_URL}
						target="_blank"
						rel="noopener noreferrer"
						onclick={closeMenu}
						class="inline-flex items-center justify-center gap-2 py-2.5 px-3 rounded-sm bg-silicon-teal text-on-primary font-semibold"
					>
						<span>Launch Web App</span>
						<Icon name="open_in_new" class="w-3.5 h-3.5 shrink-0" />
					</a>
					<a
						href="/#request-access"
						onclick={closeMenu}
						class="inline-flex items-center justify-center gap-2 py-2.5 px-3 rounded-sm border border-signal-gold-dim bg-signal-gold-tint text-signal-gold font-semibold"
					>
						<Icon name="bolt" class="w-4 h-4 shrink-0" />
						<span>Request Early Access</span>
					</a>
				</div>

				<div class="grid grid-cols-2 gap-2">
					<a
						href={GITHUB_REPO_URL}
						rel="noopener noreferrer"
						target="_blank"
						onclick={closeMenu}
						class="inline-flex items-center justify-center gap-2 py-2 px-3 rounded-sm border border-hairline-border bg-carbon-card text-slate-body hover:text-light-ink"
					>
						<Icon name="code" class="w-4 h-4 text-silicon-teal" />
						<span>GitHub (GPLv3)</span>
					</a>
					<a
						href="/llms.txt"
						rel="noopener noreferrer"
						target="_blank"
						onclick={closeMenu}
						class="inline-flex items-center justify-center gap-2 py-2 px-3 rounded-sm border border-hairline-border bg-carbon-card text-slate-muted hover:text-light-ink"
					>
						<span>/llms.txt</span>
					</a>
				</div>
			</nav>
		</div>
	{/if}
</header>
