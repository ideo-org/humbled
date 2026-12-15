<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import { APP_URL, GITHUB_REPO_URL } from '#lib/data/landing.js';
</script>

<section
	class="w-full bg-surface-container-low py-space-xl relative overflow-hidden border-t border-outline-variant/30"
>
	<div
		class="absolute inset-0 bg-gradient-to-r from-primary-container/10 via-transparent to-primary-container/10 pointer-events-none"
	></div>
	<div
		class="max-w-7xl mx-auto px-margin lg:px-margin-desktop relative z-10 text-center flex flex-col items-center"
	>
		<div
			class="inline-flex items-center gap-2 px-space-sm py-1 rounded-full border border-primary/30 bg-surface-container-lowest text-primary font-mono-sm text-mono-sm uppercase mb-space-md"
		>
			<span class="w-2 h-2 rounded-full bg-primary"></span>
			<span>HARDWARE ENCLAVE · REQUEST EARLY ACCESS</span>
		</div>

		<h2
			class="font-headline-xl text-[32px] leading-[40px] sm:text-headline-xl text-on-surface font-semibold tracking-tight max-w-2xl mb-space-md"
		>
			Keep SSH keys out of host memory.
		</h2>

		<p class="font-body-lg text-body-lg text-on-surface-variant max-w-xl mb-space-lg">
			Launch the WebHID / BLE console, inspect the hardware source on GitHub, or request early access for pilot evaluation kits.
		</p>

		<div class="flex flex-wrap items-center justify-center gap-space-sm w-full sm:w-auto">
			<a
				class="w-full sm:w-auto inline-flex items-center justify-center gap-space-xs px-space-lg py-3 rounded-lg bg-primary-container text-on-primary-container hover:bg-primary font-headline-sm text-body-md font-semibold transition-all shadow-[0_0_24px_rgba(34,229,139,0.35)]"
				href={APP_URL}
				target="_blank"
				rel="noopener noreferrer"
			>
				<span>Open Humbled App</span>
				<Icon name="open_in_new" class="w-[18px] h-[18px]" />
			</a>
			<a
				class="w-full sm:w-auto inline-flex items-center justify-center gap-space-xs px-space-lg py-3 rounded-lg border border-primary/45 bg-primary/10 hover:bg-primary/20 text-primary font-headline-sm text-body-md font-semibold transition-all"
				href="#request-access"
			>
				<span>Request early access</span>
				<Icon name="bolt" class="w-[18px] h-[18px]" />
			</a>
			<a
				class="w-full sm:w-auto inline-flex items-center justify-center gap-space-xs px-space-lg py-3 rounded-lg border border-outline-variant/50 bg-surface-container hover:bg-surface-container-high text-on-surface font-headline-sm text-body-md font-medium transition-colors"
				href={GITHUB_REPO_URL}
				rel="noopener noreferrer"
				target="_blank"
			>
				<Icon name="code" class="w-[18px] h-[18px] text-primary" />
				<span>Inspect Architecture on GitHub</span>
			</a>
		</div>
	</div>
</section>
