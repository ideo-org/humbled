<script lang="ts">
	import HumbledMark from './HumbledMark.svelte';

	export type AppIconKind =
		| 'overview'
		| 'onboarding'
		| 'auth'
		| 'sandbox'
		| 'settings'
		| 'about'
		| 'guide'
		| 'key';

	interface Props {
		kind: AppIconKind;
		active?: boolean;
		size?: 'sm' | 'md' | 'lg';
		class?: string;
	}

	let { kind, active = false, size = 'md', class: className = '' }: Props = $props();

	const boxSize = $derived(
		size === 'sm' ? 'w-9 h-9 rounded-xl' : size === 'lg' ? 'w-12 h-12 rounded-2xl' : 'w-10 h-10 rounded-xl'
	);
	const glyphSize = $derived(size === 'sm' ? 'w-4 h-4' : size === 'lg' ? 'w-6 h-6' : 'w-5 h-5');
</script>

<span
	class="relative inline-flex items-center justify-center shrink-0 border transition-all duration-150 {boxSize} {active
		? 'bg-primary/18 border-primary/70 text-primary shadow-[0_0_18px_rgba(34,229,139,0.22)]'
		: 'bg-gradient-to-b from-surface-container-high to-surface-container-lowest border-outline-variant/80 text-on-surface group-hover:border-primary/60 group-hover:text-primary'} {className}"
	aria-hidden="true"
>
	{#if kind === 'overview'}
		<!-- Official Humbled Arch Mark -->
		<HumbledMark variant="mark" class={glyphSize} />
	{:else if kind === 'onboarding'}
		<!-- 1P* 4-Quadrant CVD-Safe Shape Matrix (◆ ▲ ● ■) -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none">
			<path d="M7 3.8 10.2 7 7 10.2 3.8 7 7 3.8Z" fill="#E69F00" />
			<path d="M17 4.2 20.2 9.8h-6.4L17 4.2Z" fill="#56B4E9" />
			<circle cx="7" cy="17" r="3" fill="#009E73" />
			<rect x="14.2" y="14.2" width="5.6" height="5.6" rx="1.1" fill="#D55E00" />
		</svg>
	{:else if kind === 'auth'}
		<!-- 1P* Surveillance-Hardened Neutral Crosshair Keypad -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
			<rect x="3.5" y="3.5" width="17" height="17" rx="4" />
			<path d="M12 7.5v9M7.5 12h9" />
			<circle cx="12" cy="12" r="2" fill="currentColor" />
		</svg>
	{:else if kind === 'sandbox'}
		<!-- Dabao Silicon Enclave Terminal Die -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
			<rect x="4.5" y="4.5" width="15" height="15" rx="2.5" />
			<path d="M9 2v2.5M15 2v2.5M9 19.5V22M15 19.5V22M2 9h2.5M2 15h2.5M19.5 9H22M19.5 15H22" opacity="0.65" />
			<polyline points="8.5 10 11 12.2 8.5 14.5" />
			<line x1="12.5" y1="14.5" x2="15.8" y2="14.5" />
		</svg>
	{:else if kind === 'settings'}
		<!-- Transport & Policy Precision Sliders -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
			<line x1="4" y1="7" x2="20" y2="7" />
			<circle cx="9" cy="7" r="2.2" fill="currentColor" />
			<line x1="4" y1="12" x2="20" y2="12" />
			<circle cx="15.5" cy="12" r="2.2" fill="currentColor" />
			<line x1="4" y1="17" x2="20" y2="17" />
			<circle cx="10.5" cy="17" r="2.2" fill="currentColor" />
		</svg>
	{:else if kind === 'about'}
		<!-- About.app (Motivation & 1P/1P* Whitepapers) -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
			<path d="M14 2.5H6.5A2.5 2.5 0 0 0 4 5v14a2.5 2.5 0 0 0 2.5 2.5h11A2.5 2.5 0 0 0 20 19V8.5L14 2.5Z" />
			<polyline points="14 2.5 14 8.5 20 8.5" />
			<line x1="8" y1="13" x2="16" y2="13" />
			<line x1="8" y1="16.5" x2="13.5" y2="16.5" />
		</svg>
	{:else if kind === 'guide'}
		<!-- 1P* Protocol Quick-Look Schematic -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
			<circle cx="12" cy="12" r="8.5" />
			<path d="M12 11.2v4.8" />
			<circle cx="12" cy="8.2" r="0.9" fill="currentColor" stroke="none" />
		</svg>
	{:else if kind === 'key'}
		<!-- Ed25519 Hardware Public Key -->
		<svg viewBox="0 0 24 24" class={glyphSize} fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
			<circle cx="8" cy="15" r="4" />
			<path d="m11 12 8.5-8.5M17 6l2.5 2.5M14.5 8.5l2 2" />
		</svg>
	{/if}
</span>
