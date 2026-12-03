<script lang="ts">
	import AppIcon from '#lib/components/AppIcon.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import WindowFrame from '#lib/components/WindowFrame.svelte';

	const TARGET_URL = 'https://humbled.ideomind.org';
	let reloadKey = $state(0);
	let loaded = $state(false);
</script>

<svelte:head>
	<title>Humbled — Home.app (humbled.ideomind.org)</title>
</svelte:head>

<WindowFrame title="Home.app" subtitle="humbled.ideomind.org" badge="BROWSER">
	<div class="space-y-3">
		<!-- macOS Safari-style URL Bar -->
		<div class="flex flex-wrap items-center gap-2 rounded-xl border border-outline-variant/60 bg-surface-container-lowest px-3 py-2">
			<div class="flex items-center gap-2 shrink-0">
				<AppIcon kind="home" size="sm" active={true} />
				<button
					type="button"
					onclick={() => {
						loaded = false;
						reloadKey += 1;
					}}
					title="Reload humbled.ideomind.org"
					aria-label="Reload page"
					class="p-1.5 rounded-lg border border-outline-variant/60 bg-surface-container hover:border-primary/50 text-on-surface-variant hover:text-primary cursor-pointer transition-colors"
				>
					<Icon name="refresh" class="w-3.5 h-3.5" />
				</button>
			</div>

			<div class="flex-1 min-w-[200px] flex items-center gap-2 px-3 py-1.5 rounded-lg bg-surface-container border border-outline-variant/50 font-mono text-xs text-on-surface">
				<Icon name="lock" class="w-3.5 h-3.5 text-primary shrink-0" />
				<input
					type="text"
					readonly
					value={TARGET_URL}
					aria-label="Browser URL"
					class="w-full bg-transparent text-xs font-mono text-on-surface focus:outline-none select-all"
				/>
			</div>

			<a
				href={TARGET_URL}
				target="_blank"
				rel="noopener noreferrer"
				class="px-3.5 py-1.5 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold inline-flex items-center gap-1.5 transition-colors whitespace-nowrap shrink-0"
			>
				<span>Open in New Tab ↗</span>
			</a>
		</div>

		<!-- Embedded Live Landing Frame -->
		<div class="relative rounded-xl border border-outline-variant/60 bg-[#090b0a] overflow-hidden">
			{#if !loaded}
				<div class="absolute inset-x-0 top-0 z-10 px-4 py-2 bg-surface-container-low/90 border-b border-outline-variant/40 text-[11px] font-mono text-on-surface-variant flex items-center justify-between gap-2">
					<span>Loading {TARGET_URL} inside Home.app…</span>
					<a href={TARGET_URL} target="_blank" rel="noopener noreferrer" class="text-primary hover:underline">
						Open directly ↗
					</a>
				</div>
			{/if}

			{#key reloadKey}
				<iframe
					src={TARGET_URL}
					title="Humbled Landing Page (humbled.ideomind.org)"
					onload={() => (loaded = true)}
					sandbox="allow-scripts allow-same-origin allow-forms allow-popups"
					class="w-full h-[64vh] min-h-[460px] bg-[#0d0f0e] border-0"
				></iframe>
			{/key}
		</div>
	</div>
</WindowFrame>
