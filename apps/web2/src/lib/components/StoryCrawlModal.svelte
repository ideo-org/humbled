<script lang="ts">
	import { goto } from '$app/navigation';
	import { fade } from 'svelte/transition';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
	import HumbledMark from './HumbledMark.svelte';

	let paused = $state(false);
	const isScreensaver = $derived(desktopStore.storyMode === 'screensaver');

	$effect(() => {
		if (desktopStore.storyOpen) {
			paused = false;
		}
	});

	function handleKeydown(e: KeyboardEvent) {
		if (!desktopStore.storyOpen) return;
		if (e.key === 'Escape') {
			e.preventDefault();
			desktopStore.closeStory(true);
		} else if (e.key === ' ') {
			e.preventDefault();
			paused = !paused;
		}
	}

	function openWhitepapers() {
		desktopStore.closeStory(true);
		goto('/settings/about#whitepapers');
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if desktopStore.storyOpen}
	<div
		transition:fade={{ duration: 240 }}
		role="dialog"
		aria-modal="true"
		aria-label="Humbled Origin Story"
		class="fixed inset-0 z-50 bg-[#050706] text-[#e2e3e0] flex flex-col justify-between overflow-hidden die-pattern"
	>
		<!-- Radial Space / Silicon Glow + Top Fade Mask -->
		<div class="pointer-events-none fixed inset-0 bg-[radial-gradient(ellipse_at_center,#0b130f_0%,#050706_68%,#030404_100%)]"></div>

		<!-- Top Fullscreen Boot/Intro Bar -->
		<div class="relative z-20 px-4 sm:px-8 pt-4 sm:pt-5 flex items-center justify-between gap-3 border-b border-outline-variant/30 pb-3 bg-[#050706]/80 backdrop-blur-md">
			<div class="flex items-center gap-2.5 text-primary">
				<span class="w-2.5 h-2.5 rounded-full bg-primary {desktopStore.osReady ? '' : 'animate-pulse'}"></span>
				<HumbledMark variant="mark" class="h-4 w-auto" />
				<span class="font-mono text-[11px] uppercase tracking-[0.2em] text-on-surface-variant">
					{isScreensaver ? 'Screensaver · Origin.app' : 'Origin.app'} · {desktopStore.osReady ? 'OS Ready' : 'Booting OS…'}
				</span>
			</div>

			<div class="flex items-center gap-2 shrink-0">
				<button
					type="button"
					onclick={() => (paused = !paused)}
					class="px-3 py-1.5 rounded-lg border border-outline-variant/60 bg-surface-container-low/80 hover:border-primary/50 font-mono text-[11px] text-on-surface-variant hover:text-on-surface cursor-pointer transition-colors whitespace-nowrap"
				>
					{paused ? 'Resume' : 'Pause'}
				</button>
				<button
					type="button"
					onclick={() => desktopStore.closeStory(true)}
					class="px-3.5 py-1.5 rounded-lg border border-outline-variant/70 bg-surface-container hover:border-primary/60 font-mono text-[11px] font-semibold text-on-surface cursor-pointer transition-colors whitespace-nowrap"
				>
					{isScreensaver ? 'Wake [Esc]' : 'Skip [Esc]'}
				</button>
			</div>
		</div>

		<!-- Star Wars Perspective Crawl Stage -->
		<div
			class="relative z-10 flex-1 flex items-center justify-center overflow-hidden px-4"
			onmouseenter={() => (paused = true)}
			onmouseleave={() => (paused = false)}
			role="presentation"
		>
			<!-- Top & Bottom Gradient Horizon Fade -->
			<div class="pointer-events-none absolute inset-x-0 top-0 h-14 sm:h-20 bg-gradient-to-b from-[#050706] via-[#050706]/80 to-transparent z-20"></div>
			<div class="pointer-events-none absolute inset-x-0 bottom-0 h-16 sm:h-24 bg-gradient-to-t from-[#050706] via-[#050706]/80 to-transparent z-20"></div>

			<div class="crawl-stage w-full max-w-2xl h-full flex justify-center">
				<article
					class="crawl-track {paused ? 'crawl-paused' : ''} w-full text-center space-y-8 px-4 sm:px-8"
				>
					<p class="font-mono text-xs sm:text-sm uppercase tracking-[0.35em] text-primary">
						A short time ago, on a developer's laptop...
					</p>

					<header class="space-y-2 py-2">
						<div class="font-mono text-xs uppercase tracking-[0.28em] text-[#fcd34d]">
							Episode I* · The Silicon Boundary
						</div>
						<div class="flex justify-center text-primary pt-1">
							<HumbledMark variant="wordmark" class="h-8 sm:h-10 w-auto" />
						</div>
					</header>

					<div class="space-y-6 text-base sm:text-xl font-medium leading-relaxed text-[#e2e3e0] text-balance">
						<p>
							THE LAPTOP IS THE WEAKEST LINK in every major breach — and your SSH private key lives on it.
						</p>

						<p class="text-[#d4dfd7]">
							From CoinDCX (July 2025, ~$44M) to supply-chain workstation breaches, the entry point stays the same: a developer's laptop compromised by poisoned dependencies and credential stealers.
						</p>

						<p>
							An SSH key on disk is only as safe as everything running on that machine. In the AI era, attackers read repos, forge approvals, and move faster than humans can audit.
						</p>

						<p class="text-[#73ffad]">
							So HUMBLED drew a physical line: move the private key off the laptop and into open Baochip-1x Dabao silicon. Your laptop can ask. The chip decides.
						</p>

						<p class="text-[#d4dfd7]">
							Born from Hiro's 2025 1P whitepaper and hardened into 1P*, every challenge shuffles characters across 12 hues against your sealed legend, stays blind to CCTV behind a color-neutral pad, and rejects replays with monotonic silicon counters.
						</p>

						<p class="font-mono text-sm sm:text-base uppercase tracking-[0.2em] text-[#fcd34d] pt-2">
							Make stealing a key from a laptop stop being enough.
						</p>
					</div>
				</article>
			</div>
		</div>

		<!-- Bottom Action Bar -->
		<div class="relative z-20 px-4 sm:px-8 pb-6 pt-3 flex flex-wrap items-center justify-center gap-3">
			<button
				type="button"
				onclick={() => desktopStore.closeStory(true)}
				class="px-6 py-2.5 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs sm:text-sm font-bold shadow-[0_0_28px_rgba(34,229,139,0.3)] cursor-pointer transition-all"
			>
				{isScreensaver ? 'Wake & Return to Humbled OS →' : 'Start & Enter Humbled OS →'}
			</button>

			<button
				type="button"
				onclick={openWhitepapers}
				class="px-4 py-2.5 rounded-xl border border-outline-variant/70 bg-surface-container-low/90 hover:border-primary/50 text-on-surface font-mono text-xs cursor-pointer transition-colors"
			>
				1P &amp; 1P* Whitepapers
			</button>

			<button
				type="button"
				onclick={() => desktopStore.closeStory(true)}
				class="px-4 py-2.5 rounded-xl text-on-surface-variant hover:text-on-surface font-mono text-xs cursor-pointer transition-colors"
			>
				{isScreensaver ? 'Dismiss' : 'Skip Intro'}
			</button>
		</div>
	</div>
{/if}

<style>
	.crawl-stage {
		perspective: 440px;
		overflow: hidden;
	}

	.crawl-track {
		transform-origin: 50% 100%;
		animation: starwars-crawl 46s linear infinite;
	}

	.crawl-paused {
		animation-play-state: paused;
	}

	@keyframes starwars-crawl {
		0% {
			transform: rotateX(20deg) translateY(52vh);
			opacity: 0.35;
		}
		6% {
			opacity: 1;
		}
		90% {
			opacity: 1;
		}
		100% {
			transform: rotateX(22deg) translateY(-130%);
			opacity: 0;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.crawl-stage {
			perspective: none;
			overflow-y: auto;
			align-items: flex-start;
		}
		.crawl-track {
			animation: none;
			transform: none;
			padding-top: 2rem;
			padding-bottom: 2rem;
		}
	}
</style>
