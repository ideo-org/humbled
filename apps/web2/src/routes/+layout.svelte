<script lang="ts">
	import './layout.css';
	import favicon from '#lib/assets/favicon.svg';
	import type { LayoutProps } from './$types.js';

	let { children }: LayoutProps = $props();
</script>

<svelte:head>
	<title>Humbled — Visual SSH Authorization</title>
	<meta name="description" content="Hardware-enforced SSH signing challenge and authorization interface" />
	<link rel="icon" href={favicon} />
</svelte:head>

<div class="min-h-screen bg-[#06070a] text-zinc-100 flex flex-col items-center justify-between selection:bg-white/20 selection:text-white font-sans antialiased">
	<!-- Atmospheric Minimalist Radial Glow -->
	<div class="fixed inset-0 pointer-events-none overflow-hidden z-0">
		<div class="absolute -top-48 left-1/2 -translate-x-1/2 w-[800px] h-[400px] bg-gradient-to-b from-white/[0.04] to-transparent blur-[140px] rounded-full"></div>
		<div class="absolute bottom-0 right-1/4 w-[500px] h-[300px] bg-sky-500/[0.02] blur-[150px] rounded-full"></div>
	</div>

	<!-- Top Luxury Brand Header -->
	<header class="w-full max-w-3xl px-4 pt-7 pb-2 relative z-10">
		<div class="flex items-center justify-between border-b border-white/[0.08] pb-5">
			<a href="/" class="flex items-center gap-3.5 group text-left">
				<div class="h-10 w-10 rounded-2xl bg-white/[0.04] border border-white/10 p-0.5 shadow-2xl group-hover:border-white/30 transition-all flex items-center justify-center">
					<svg class="h-5 w-5 text-zinc-200 group-hover:text-white transition-colors" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
						<rect x="3" y="11" width="18" height="11" rx="2" ry="2" />
						<path d="M7 11V7a5 5 0 0 1 10 0v4" />
					</svg>
				</div>
				<div>
					<div class="flex items-center gap-2">
						<h1 class="text-lg font-black tracking-[0.2em] text-white">
							HUMBLED
						</h1>
						<span class="text-[9px] font-mono px-1.5 py-0.5 rounded bg-white/[0.06] border border-white/[0.1] text-zinc-400 font-semibold tracking-wider">
							v0.2 ENCLAVE
						</span>
					</div>
					<p class="text-xs text-zinc-400 tracking-wide font-mono mt-0.5">
						Your laptop can ask. The chip decides.
					</p>
				</div>
			</a>

			<nav class="flex items-center gap-2 font-mono">
				<a
					href="/sandbox"
					class="px-3 py-1.5 rounded-xl text-xs font-semibold bg-white/[0.04] hover:bg-white/[0.08] text-zinc-300 border border-white/[0.08] hover:border-white/20 transition-all flex items-center gap-1.5"
				>
					<span class="inline-block h-1.5 w-1.5 rounded-full bg-emerald-400 animate-pulse"></span>
					<span>Sandbox</span>
				</a>
				<a
					href="/"
					class="px-3 py-1.5 rounded-xl text-xs font-semibold bg-white/[0.02] hover:bg-white/[0.06] text-zinc-400 hover:text-zinc-200 border border-white/[0.06] hover:border-white/15 transition-all"
				>
					Dashboard
				</a>
			</nav>
		</div>

		<!-- Protocol Mode Banner -->
		<div class="mt-3.5 py-1.5 px-3 rounded-xl bg-white/[0.02] border border-white/[0.06] text-zinc-400 text-[10px] font-mono tracking-[0.18em] text-center uppercase">
			DEVELOPMENT MODE — CHALLENGE-GATED SIGNING (PRD v0.2)
		</div>
	</header>

	<!-- Main Body Layout -->
	<main class="w-full max-w-3xl px-4 py-4 relative z-10 flex-1">
		{@render children()}
	</main>

	<!-- Footer -->
	<footer class="w-full max-w-3xl px-4 py-6 border-t border-white/[0.06] text-center space-y-1 relative z-10 text-xs text-zinc-400 font-mono">
		<div class="flex items-center justify-center gap-2 text-zinc-400">
			<span>Humbled v2 (SvelteKit + Svelte 5)</span>
			<span>•</span>
			<span>Hardware Enclave Relay: 127.0.0.1:44555</span>
		</div>
		<p class="text-[11px] text-zinc-400">
			Zero-trust local signing protocol. SSH private keys never cross the microkernel bus.
		</p>
	</footer>
</div>
