<script lang="ts">
	import { glow } from '#lib/actions/glow.js';
	import Icon from '#lib/components/Icon.svelte';
	import { APP_URL, PIPELINE_STEPS } from '#lib/data/landing.js';

	const CONFIG_SNIPPET = 'IdentityAgent /tmp/humbled-ssh-agent.sock';
	let copied = $state(false);

	async function copyConfig() {
		try {
			await navigator.clipboard.writeText(CONFIG_SNIPPET);
			copied = true;
			setTimeout(() => {
				copied = false;
			}, 1800);
		} catch {
			// Fallback ignored if clipboard permission unavailable
		}
	}
</script>

<section
	id="how-it-works"
	class="w-full bg-surface-container-lowest py-space-xl lg:py-24 border-b border-outline-variant/30"
>
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop">
		<div class="flex flex-col md:flex-row md:items-end justify-between mb-space-xl gap-space-md">
			<div>
				<div class="font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-2">
					EXECUTION TRACE // SECURE PIPE
				</div>
				<h2 class="font-headline-lg text-headline-lg text-on-surface font-semibold tracking-tight">
					Four steps to verifiable enclave signing.
				</h2>
			</div>
			<p class="font-body-md text-body-md text-on-surface-variant max-w-md">
				Standard OpenSSH compatibility with zero proprietary wrapper binaries. Native Windows Named Pipes and POSIX Unix domain sockets backed by Baochip-1x hardware or local simulators.
			</p>
		</div>

		<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-space-md">
			{#each PIPELINE_STEPS as item (item.step)}
				<div
					use:glow
					class="glow-card p-space-lg rounded-xl bg-surface-container-low border border-outline-variant/60 flex flex-col justify-between hover:border-primary/40"
				>
					<div>
						<div class="flex items-center justify-between mb-space-md">
							<span class="font-mono-lg text-mono-lg text-primary font-bold">{item.step}</span>
							<Icon name={item.icon} class="w-5 h-5 text-outline" />
						</div>
						<h3 class="font-headline-sm text-headline-sm text-on-surface font-medium mb-space-xs">
							{item.title}
						</h3>
						<p class="font-body-sm text-body-sm text-on-surface-variant leading-relaxed mb-space-md">
							{item.description}
						</p>
					</div>
					<div
						class="p-space-xs rounded bg-surface-container-lowest border border-outline-variant/40 font-mono-sm text-mono-sm truncate {item.commandTone ===
						'primary'
							? 'text-primary'
							: 'text-secondary'}"
					>
						{item.command}
					</div>
				</div>
			{/each}
		</div>

		<!-- Config Snippet & Web App Callout -->
		<div
			class="mt-space-lg p-space-md rounded-xl bg-surface-container border border-outline-variant/60 flex flex-col lg:flex-row items-start lg:items-center justify-between gap-space-md"
		>
			<div class="flex items-center gap-space-sm">
				<Icon name="tune" class="w-6 h-6 text-primary shrink-0" />
				<div>
					<div class="font-headline-sm text-body-md text-on-surface font-medium">
						Single-line OpenSSH Configuration + Browser BLE Console
					</div>
					<p class="font-body-sm text-body-sm text-on-surface-variant">
						Paste into <code class="text-primary font-mono-sm text-mono-sm">~/.ssh/config</code>
						and approve wirelessly in Chrome at
						<a href={APP_URL} target="_blank" rel="noopener noreferrer" class="text-primary underline">app.humbled.ideomind.org</a>.
					</p>
				</div>
			</div>

			<div
				class="flex items-center justify-between gap-2 w-full lg:w-auto bg-surface-container-lowest border border-outline-variant/40 p-space-sm rounded font-mono-sm text-mono-sm text-on-surface overflow-x-auto"
			>
				<div class="whitespace-nowrap">
					<span class="text-primary">IdentityAgent</span>
					<span> /tmp/humbled-ssh-agent.sock</span>
				</div>
				<button
					type="button"
					onclick={copyConfig}
					class="ml-2 inline-flex items-center gap-1 text-outline hover:text-primary transition-colors cursor-pointer shrink-0"
					title="Copy to clipboard"
					aria-label="Copy OpenSSH IdentityAgent snippet"
				>
					<Icon name={copied ? 'check' : 'content_copy'} class="w-4 h-4 {copied ? 'text-primary' : ''}" />
					{#if copied}
						<span class="text-[10px] text-primary uppercase">Copied</span>
					{/if}
				</button>
			</div>
		</div>
	</div>
</section>
