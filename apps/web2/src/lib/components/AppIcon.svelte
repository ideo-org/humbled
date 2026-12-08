<script lang="ts">
	import HumbledMark from './HumbledMark.svelte';

	export type AppIconKind =
		| 'overview'
		| 'home'
		| 'mission'
		| 'github'
		| 'launchpad'
		| 'folder'
		| 'onboarding'
		| 'auth'
		| 'sandbox'
		| 'sandbox-bao'
		| 'activity'
		| 'settings'
		| 'about'
		| 'guide'
		| 'story'
		| 'key'
		| 'terminal';

	interface Props {
		kind: AppIconKind;
		active?: boolean;
		forbidden?: boolean;
		size?: 'sm' | 'md' | 'lg';
		class?: string;
	}

	let {
		kind,
		active = false,
		forbidden = false,
		size = 'md',
		class: className = ''
	}: Props = $props();

	const boxSize = $derived(
		size === 'sm' ? 'w-9 h-9 rounded-xl' : size === 'lg' ? 'w-12 h-12 rounded-2xl' : 'w-10 h-10 rounded-xl'
	);
	const glyphSize = $derived(size === 'sm' ? 'w-4 h-4' : size === 'lg' ? 'w-6 h-6' : 'w-5 h-5');
	const badgeSize = $derived(
		size === 'sm' ? 'w-4 h-4 -bottom-1 -right-1' : size === 'lg' ? 'w-5 h-5 -bottom-1 -right-1' : 'w-4 h-4 -bottom-1 -right-1'
	);
</script>

<span
	class="relative inline-flex items-center justify-center shrink-0 border transition-all duration-150 {boxSize} {forbidden
		? 'bg-surface-container-low/75 border-outline-variant/60 text-on-surface-variant/75 opacity-80 group-hover:opacity-95 group-hover:border-outline'
		: active
			? 'bg-primary/18 border-primary/70 text-primary shadow-[0_0_18px_rgba(34,229,139,0.22)]'
			: 'bg-gradient-to-b from-surface-container-high to-surface-container-lowest border-outline-variant/80 text-on-surface group-hover:border-primary/60 group-hover:text-primary'} {className}"
	aria-hidden="true"
>
	{#if kind === 'overview'}
		<!-- Official Humbled Arch Mark -->
		<HumbledMark variant="mark" class={glyphSize} />
	{:else if kind === 'home'}
		<!-- Home.app Browser Globe (humbled.ideomind.org) -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke-linecap="round" stroke-linejoin="round">
			<circle cx="12" cy="12" r="9" fill="#0b2538" stroke="#38bdf8" stroke-width="1.6" />
			<ellipse cx="12" cy="12" rx="4.2" ry="9" stroke="#7dd3fc" stroke-width="1.35" />
			<line x1="3.5" y1="9.2" x2="20.5" y2="9.2" stroke="#7dd3fc" stroke-width="1.3" />
			<line x1="3.5" y1="14.8" x2="20.5" y2="14.8" stroke="#7dd3fc" stroke-width="1.3" />
		</svg>
	{:else if kind === 'mission'}
		<!-- Mission.app Episode I* Silicon Boundary Emblem -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none">
			<path
				d="M12 2.8 14.4 8.9l6.5.6-4.9 4.3 1.5 6.4L12 16.8l-5.5 3.4 1.5-6.4-4.9-4.3 6.5-.6L12 2.8Z"
				fill="#fcd34d"
				stroke="#f59e0b"
				stroke-width="1.2"
				stroke-linejoin="round"
			/>
		</svg>
	{:else if kind === 'github'}
		<!-- Official GitHub Octocat Mark -->
		<svg viewBox="0 0 24 24" class={glyphSize} xmlns="http://www.w3.org/2000/svg">
			<path
				fill="#f8fafc"
				d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12"
			/>
		</svg>
	{:else if kind === 'launchpad'}
		<!-- macOS Launchpad 3x3 Colorful Tile Matrix -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none">
			<rect x="3" y="3" width="4.8" height="4.8" rx="1.2" fill="#38bdf8" />
			<rect x="9.6" y="3" width="4.8" height="4.8" rx="1.2" fill="#73ffad" />
			<rect x="16.2" y="3" width="4.8" height="4.8" rx="1.2" fill="#fcd34d" />
			<rect x="3" y="9.6" width="4.8" height="4.8" rx="1.2" fill="#a78bfa" />
			<rect x="9.6" y="9.6" width="4.8" height="4.8" rx="1.2" fill="#f87171" />
			<rect x="16.2" y="9.6" width="4.8" height="4.8" rx="1.2" fill="#34d399" />
			<rect x="3" y="16.2" width="4.8" height="4.8" rx="1.2" fill="#fb923c" />
			<rect x="9.6" y="16.2" width="4.8" height="4.8" rx="1.2" fill="#60a5fa" />
			<rect x="16.2" y="16.2" width="4.8" height="4.8" rx="1.2" fill="#cbd5e1" />
		</svg>
	{:else if kind === 'folder'}
		<!-- Classic macOS Aqua Blue Folder -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none">
			<path d="M2.5 6.5A2 2 0 0 1 4.5 4.5H9.2l1.8 2H19.5A2 2 0 0 1 21.5 8.5v9a2.5 2.5 0 0 1-2.5 2.5H5a2.5 2.5 0 0 1-2.5-2.5v-11Z" fill="#0284c7" />
			<path d="M2.5 9.2h19v8.3a2.5 2.5 0 0 1-2.5 2.5H5a2.5 2.5 0 0 1-2.5-2.5V9.2Z" fill="#38bdf8" />
		</svg>
	{:else if kind === 'onboarding'}
		<!-- 1P* 4-Quadrant CVD-Safe Shape Matrix (◆ ▲ ● ■) -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none">
			<path d="M7 3.8 10.2 7 7 10.2 3.8 7 7 3.8Z" fill="#E69F00" />
			<path d="M17 4.2 20.2 9.8h-6.4L17 4.2Z" fill="#56B4E9" />
			<circle cx="7" cy="17" r="3" fill="#009E73" />
			<rect x="14.2" y="14.2" width="5.6" height="5.6" rx="1.1" fill="#D55E00" />
		</svg>
	{:else if kind === 'auth'}
		<!-- 1P* Surveillance-Hardened Neutral Crosshair Shield -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke-linecap="round" stroke-linejoin="round">
			<rect x="3" y="3" width="18" height="18" rx="4.5" fill="#0f291e" stroke="#22e58b" stroke-width="1.6" />
			<path d="M12 6.8v10.4M6.8 12h10.4" stroke="#73ffad" stroke-width="1.6" />
			<circle cx="12" cy="12" r="2.4" fill="#73ffad" />
		</svg>
	{:else if kind === 'sandbox'}
		<!-- Official WebAssembly (WASM) Mark -->
		<svg viewBox="0 0 24 24" class={glyphSize} xmlns="http://www.w3.org/2000/svg">
			<path
				fill="#8b7aff"
				d="M14.745,0c0,0.042,0,0.085,0,0.129c0,1.52-1.232,2.752-2.752,2.752c-1.52,0-2.752-1.232-2.752-2.752 c0-0.045,0-0.087,0-0.129H0v24h24V0H14.745z M11.454,21.431l-1.169-5.783h-0.02l-1.264,5.783H7.39l-1.824-8.497h1.59l1.088,5.783 h0.02l1.311-5.783h1.487l1.177,5.854h0.02l1.242-5.854h1.561l-2.027,8.497H11.454z M20.209,21.431l-0.542-1.891h-2.861l-0.417,1.891 h-1.59l2.056-8.497h2.509l2.5,8.497H20.209z M17.812,15.028l-0.694,3.118h2.159l-0.796-3.118H17.812z"
			/>
		</svg>
	{:else if kind === 'sandbox-bao'}
		<!-- Official Baochip-1x Mark (from assets/bao-logo.svg) -->
		<svg viewBox="14 -2 100 127" class={glyphSize} fill="none" xmlns="http://www.w3.org/2000/svg">
			<rect fill="#b7b7b7" x="27.58" y="80.04" width="3.95" height="2.61" />
			<rect fill="#b7b7b7" x="36.45" y="80.04" width="3.95" height="2.61" />
			<rect fill="#b7b7b7" x="45.32" y="80.04" width="3.95" height="2.61" />
			<rect fill="#b7b7b7" x="27.58" y="117.4" width="3.95" height="2.61" />
			<rect fill="#b7b7b7" x="36.45" y="117.4" width="3.95" height="2.61" />
			<rect fill="#b7b7b7" x="45.32" y="117.4" width="3.95" height="2.61" />
			<rect fill="#b7b7b7" x="17.77" y="89.88" width="3.95" height="2.61" transform="translate(110.93 71.45) rotate(90)" />
			<rect fill="#b7b7b7" x="17.77" y="98.75" width="3.95" height="2.61" transform="translate(119.8 80.32) rotate(90)" />
			<rect fill="#b7b7b7" x="17.77" y="107.62" width="3.95" height="2.61" transform="translate(128.67 89.18) rotate(90)" />
			<rect fill="#b7b7b7" x="55.13" y="89.88" width="3.95" height="2.61" transform="translate(148.29 34.09) rotate(90)" />
			<rect fill="#b7b7b7" x="55.13" y="98.75" width="3.95" height="2.61" transform="translate(157.16 42.96) rotate(90)" />
			<rect fill="#b7b7b7" x="55.13" y="107.62" width="3.95" height="2.61" transform="translate(166.02 51.83) rotate(90)" />
			<path fill="#77a4b7" d="M38.42,27.66c-3.45,0-6.71.85-9.58,2.33V0h-11.42v69.66h11.42v-2.33c2.87,1.48,6.13,2.33,9.58,2.33,11.6,0,21-9.4,21-21s-9.4-21-21-21ZM38.42,58.79c-5.59,0-10.12-4.53-10.12-10.12s4.53-10.12,10.12-10.12,10.12,4.53,10.12,10.12-4.53,10.12-10.12,10.12Z" />
			<path fill="#b2a359" d="M88.39,80.38c-11.6,0-21,9.4-21,21s9.4,21,21,21,21-9.4,21-21-9.4-21-21-21ZM88.39,111.51c-5.59,0-10.12-4.53-10.12-10.12s4.53-10.12,10.12-10.12,10.12,4.53,10.12,10.12-4.53,10.12-10.12,10.12Z" />
			<path fill="#709b67" d="M98,27.54v2.46c-2.88-1.49-6.14-2.34-9.61-2.34-11.6,0-21,9.4-21,21h0c0,11.6,9.4,21,21,21,3.47,0,6.73-.85,9.61-2.34v2.46h11.39v-21.12h0v-21.12h-11.39ZM88.39,58.08c-5.59,0-10.12-4.53-10.12-10.12s4.53-10.12,10.12-10.12,10.12,4.53,10.12,10.12-4.53,10.12-10.12,10.12Z" />
			<rect fill="#4b4c4b" x="21.05" y="82.65" width="34.75" height="34.75" rx="4.18" ry="4.18" />
		</svg>
	{:else if kind === 'story'}
		<!-- Origin Story Golden Star-Crawl Emblem -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none">
			<path
				d="M12 2.8 14.4 8.9l6.5.6-4.9 4.3 1.5 6.4L12 16.8l-5.5 3.4 1.5-6.4-4.9-4.3 6.5-.6L12 2.8Z"
				fill="#fcd34d"
				stroke="#f59e0b"
				stroke-width="1.2"
				stroke-linejoin="round"
			/>
		</svg>
	{:else if kind === 'activity'}
		<!-- macOS Activity Monitor.app Pulse Waveform + Heatmap Bars -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke-linecap="round" stroke-linejoin="round">
			<rect x="2.5" y="3" width="19" height="18" rx="4" fill="#0f172a" stroke="#38bdf8" stroke-width="1.5" />
			<polyline points="4.8 13.5 8.2 13.5 10.3 7.8 13.6 16.5 15.8 11.2 19.2 11.2" stroke="#22e58b" stroke-width="1.8" />
		</svg>
	{:else if kind === 'settings'}
		<!-- macOS-style System Settings Gear (Lucide geometry) -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke-linecap="round" stroke-linejoin="round">
			<path
				d="M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915"
				fill="#334155"
				stroke="#cbd5e1"
				stroke-width="1.6"
			/>
			<circle cx="12" cy="12" r="3.2" fill="#0f172a" stroke="#38bdf8" stroke-width="1.6" />
		</svg>
	{:else if kind === 'about'}
		<!-- About.app (Motivation & 1P/1P* Whitepapers) -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke-linecap="round" stroke-linejoin="round">
			<path d="M14 2.5H6.5A2.5 2.5 0 0 0 4 5v14a2.5 2.5 0 0 0 2.5 2.5h11A2.5 2.5 0 0 0 20 19V8.5L14 2.5Z" fill="#1e293b" stroke="#94a3b8" stroke-width="1.6" />
			<polyline points="14 2.5 14 8.5 20 8.5" stroke="#cbd5e1" stroke-width="1.6" />
			<line x1="8" y1="12.5" x2="16" y2="12.5" stroke="#73ffad" stroke-width="1.7" />
			<line x1="8" y1="16.2" x2="13.5" y2="16.2" stroke="#cbd5e1" stroke-width="1.6" />
		</svg>
	{:else if kind === 'guide'}
		<!-- 1P* Protocol Compass (macOS Safari-inspired emblem) -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke-linecap="round" stroke-linejoin="round">
			<circle cx="12" cy="12" r="9" fill="#0c2638" stroke="#38bdf8" stroke-width="1.6" />
			<polygon points="14.8,9.2 13.1,13.1 9.2,14.8 10.9,10.9" fill="#f87171" />
			<polygon points="12,12 13.1,13.1 9.2,14.8 10.9,10.9" fill="#e2e8f0" />
		</svg>
	{:else if kind === 'key'}
		<!-- Ed25519 Hardware Public Key -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
			<circle cx="8" cy="15" r="4" />
			<path d="m11 12 8.5-8.5M17 6l2.5 2.5M14.5 8.5l2 2" />
		</svg>
	{:else if kind === 'terminal'}
		<!-- macOS Terminal.app (>_) -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke-linecap="round" stroke-linejoin="round">
			<rect x="2.5" y="3.5" width="19" height="17" rx="3.5" fill="#0f172a" stroke="#64748b" stroke-width="1.5" />
			<polyline points="6.8 9.2 10.5 12.2 6.8 15.2" stroke="#22e58b" stroke-width="1.9" />
			<line x1="12.5" y1="15.2" x2="17.2" y2="15.2" stroke="#e2e8f0" stroke-width="1.9" />
		</svg>
	{/if}

	{#if forbidden}
		<!-- macOS Prohibited / Forbidden Overlay Sign -->
		<span
			data-testid="macos-forbidden-badge"
			class="absolute {badgeSize} rounded-full bg-[#1a1f1d] border border-white/85 flex items-center justify-center shadow-[0_2px_6px_rgba(0,0,0,0.65)]"
		>
			<svg viewBox="0 0 16 16" class="w-full h-full p-[1.5px]" fill="none">
				<circle cx="8" cy="8" r="6" stroke="#f8fafc" stroke-width="1.8" />
				<line x1="3.8" y1="3.8" x2="12.2" y2="12.2" stroke="#f8fafc" stroke-width="1.8" stroke-linecap="round" />
			</svg>
		</span>
	{/if}
</span>
