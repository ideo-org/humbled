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

<div class="min-h-screen bg-[#070b13] text-slate-100 flex flex-col items-center justify-between selection:bg-indigo-500/30 selection:text-indigo-200">
	<!-- Background subtle ambient glow -->
	<div class="fixed inset-0 pointer-events-none overflow-hidden z-0">
		<div class="absolute -top-40 left-1/2 -translate-x-1/2 w-[720px] h-[360px] bg-indigo-600/10 blur-[130px] rounded-full"></div>
		<div class="absolute top-1/3 -right-40 w-[400px] h-[400px] bg-purple-600/5 blur-[120px] rounded-full"></div>
		<div class="absolute bottom-10 -left-40 w-[400px] h-[400px] bg-cyan-600/5 blur-[120px] rounded-full"></div>
	</div>

	<!-- Top Navigation & Brand Header -->
	<header class="w-full max-w-3xl px-4 pt-6 pb-2 relative z-10">
		<div class="flex items-center justify-between border-b border-slate-800/80 pb-4">
			<a href="/" class="flex items-center gap-3 group text-left">
				<div class="h-10 w-10 rounded-xl bg-gradient-to-tr from-indigo-600 via-indigo-500 to-purple-500 p-0.5 shadow-lg shadow-indigo-500/20 group-hover:scale-105 transition-transform">
					<div class="h-full w-full bg-slate-950 rounded-[10px] flex items-center justify-center">
						<svg class="h-5 w-5 text-indigo-400 group-hover:text-indigo-300" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
							<rect x="3" y="11" width="18" height="11" rx="2" ry="2" />
							<path d="M7 11V7a5 5 0 0 1 10 0v4" />
						</svg>
					</div>
				</div>
				<div>
					<h1 class="text-xl font-black tracking-tight bg-gradient-to-r from-sky-400 via-indigo-300 to-purple-400 bg-clip-text text-transparent">
						HUMBLED
					</h1>
					<p class="text-xs text-slate-400 tracking-normal font-sans">
						Your laptop can ask. The chip decides.
					</p>
				</div>
			</a>

			<nav class="flex items-center gap-2">
				<a
					href="/sandbox"
					class="px-3 py-1.5 rounded-lg text-xs font-semibold bg-indigo-950/60 hover:bg-indigo-900/60 text-indigo-300 border border-indigo-500/30 transition-all flex items-center gap-1.5 shadow-sm"
				>
					<span class="inline-block h-1.5 w-1.5 rounded-full bg-indigo-400 animate-pulse"></span>
					<span>Sandbox</span>
				</a>
				<a
					href="/"
					class="px-3 py-1.5 rounded-lg text-xs font-semibold bg-slate-900/80 hover:bg-slate-800 text-slate-300 border border-slate-700/80 transition-all"
				>
					Dashboard
				</a>
			</nav>
		</div>

		<!-- Protocol Mode Banner -->
		<div class="mt-3 py-1.5 px-3 rounded-lg bg-red-950/20 border border-red-500/30 text-red-300 text-[11px] font-mono font-semibold tracking-wide text-center uppercase shadow-sm">
			DEVELOPMENT MODE — CHALLENGE-GATED SIGNING (PRD v0.2)
		</div>
	</header>

	<!-- Main Body Layout (Optimized for 13-inch displays) -->
	<main class="w-full max-w-3xl px-4 py-4 relative z-10 flex-1">
		{@render children()}
	</main>

	<!-- Footer -->
	<footer class="w-full max-w-3xl px-4 py-6 border-t border-slate-900/90 text-center space-y-1 relative z-10 text-xs text-slate-400 font-mono">
		<div class="flex items-center justify-center gap-2 text-slate-400">
			<span>Humbled v2 (SvelteKit + Svelte 5)</span>
			<span>•</span>
			<span>Hardware Enclave Relay: 127.0.0.1:44555</span>
		</div>
		<p class="text-[11px] text-slate-400">
			Zero-trust local signing protocol. SSH private keys never cross the microkernel bus.
		</p>
	</footer>
</div>
