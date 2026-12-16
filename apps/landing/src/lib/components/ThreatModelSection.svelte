<script lang="ts">
	import { glow } from '#lib/actions/glow.js';
	import Icon from '#lib/components/Icon.svelte';
	import { APP_URL, BREACH_CALLOUTS, PIPELINE_STEPS, THREAT_CARDS } from '#lib/data/landing.js';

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
			// Fallback ignored
		}
	}
</script>

<section id="how-it-works" class="w-full bg-carbon-card/30 py-space-xl lg:py-20 border-b border-hairline-border">
	<div class="max-w-7xl mx-auto px-margin lg:px-8 flex flex-col gap-10">
		<!-- Section Header -->
		<div class="flex flex-col lg:flex-row lg:items-end justify-between gap-4">
			<div class="max-w-3xl space-y-2">
				<div class="inline-flex items-center gap-2 font-mono text-mono-sm text-alert-orange uppercase tracking-wider font-semibold">
					<Icon name="warning" class="w-4 h-4" />
					<span>WHY HUMBLED EXISTS // HOST COMPROMISE</span>
				</div>
				<h2 class="font-headline-lg text-[28px] leading-[34px] lg:text-headline-lg text-light-ink font-bold tracking-tight">
					The developer laptop is the weak link in every breach.
				</h2>
				<p class="font-body-lg text-body-lg text-slate-body">
					An SSH key on disk is only as safe as everything running on that machine. Humbled moves signing authority off the host and plugs into stock OpenSSH with zero custom wrappers.
				</p>
			</div>
		</div>

		<!-- Real-World Breach Callouts -->
		<div class="grid grid-cols-1 md:grid-cols-3 gap-4 items-stretch">
			{#each BREACH_CALLOUTS as callout (callout.badge)}
				<article
					class="bg-carbon-card rounded-lg p-5 flex flex-col gap-2 border {callout.tone === 'orange'
						? 'border-alert-orange-dim bg-alert-orange-tint/35'
						: 'border-signal-gold-dim bg-signal-gold-tint/30'}"
				>
					<span
						class="font-mono text-mono-sm font-semibold tabular-nums {callout.tone === 'orange'
							? 'text-alert-orange'
							: 'text-signal-gold'}"
					>
						{callout.badge}
					</span>
					<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">{callout.headline}</h3>
					<p class="font-body-sm text-body-sm text-slate-body leading-relaxed">{callout.summary}</p>
				</article>
			{/each}
		</div>

		<!-- 3 Host Vulnerability Mitigations -->
		<div class="grid grid-cols-1 md:grid-cols-3 gap-4">
			{#each THREAT_CARDS as card (card.indexLabel)}
				<div
					use:glow
					class="glow-card p-5 rounded-lg bg-obsidian-canvas border border-hairline-border flex flex-col justify-between hover:border-silicon-teal/40 group"
				>
					<div>
						<div class="flex items-center justify-between mb-3">
							<div class="w-9 h-9 rounded-sm bg-alert-orange-tint flex items-center justify-center text-alert-orange border border-alert-orange-dim">
								<Icon name={card.icon} class="w-5 h-5" />
							</div>
							<span class="font-mono text-[11px] text-slate-muted uppercase tracking-wider">{card.indexLabel}</span>
						</div>
						<h3 class="font-headline-sm text-headline-sm text-light-ink font-semibold mb-1.5">{card.title}</h3>
						<p class="font-body-sm text-body-sm text-slate-body leading-relaxed">
							{card.descriptionBeforeCode}{#if card.codeToken}<code
									class="font-mono text-[12px] text-signal-gold bg-carbon-card px-1.5 py-0.5 rounded-xs border border-hairline-border"
									>{card.codeToken}</code
								>{/if}{card.descriptionAfterCode}
						</p>
					</div>

					<div class="mt-4 pt-3 border-t border-hairline-border font-mono text-[12px] text-silicon-teal flex items-center gap-2">
						<Icon name="verified" class="w-4 h-4 shrink-0" />
						<span>{card.mitigation}</span>
					</div>
				</div>
			{/each}
		</div>

		<!-- 4-Step Zero-Wrapper Pipeline -->
		<div class="space-y-4">
			<div class="flex items-center justify-between gap-2">
				<span class="font-mono text-mono-sm text-silicon-teal font-semibold uppercase tracking-wider">
					ZERO-WRAPPER PIPELINE · TRUST BOUNDARY FLOW
				</span>
				<span class="hidden sm:inline font-mono text-[11px] text-slate-muted">
					Stock OpenSSH → Untrusted Wire → Trusted Silicon
				</span>
			</div>

			<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4 items-stretch">
				{#each PIPELINE_STEPS as item (item.step)}
					{@const borderCls =
						item.tone === 'orange'
							? 'border-alert-orange-dim bg-carbon-card'
							: item.tone === 'teal'
								? 'border-silicon-teal-dim bg-silicon-teal-tint/60'
								: 'border-hairline-border bg-carbon-card'}
					{@const badgeCls =
						item.tone === 'orange'
							? 'text-alert-orange'
							: item.tone === 'teal'
								? 'text-silicon-teal'
								: 'text-slate-muted'}
					<div
						use:glow
						class="glow-card p-5 rounded-lg border {borderCls} flex flex-col justify-between gap-4"
					>
						<div>
							<div class="flex items-center justify-between gap-2 mb-3">
								<span class="font-mono text-[11px] font-semibold uppercase {badgeCls}">
									{item.step} · {item.badge}
								</span>
								<Icon name={item.icon} class="w-4 h-4 {badgeCls}" />
							</div>
							<h3 class="font-headline-sm text-body-lg text-light-ink font-semibold mb-1.5">{item.title}</h3>
							<p class="font-body-sm text-body-sm text-slate-body leading-relaxed">{item.description}</p>
						</div>
						<div class="px-2.5 py-1.5 rounded-xs bg-obsidian-canvas border border-hairline-border font-mono text-[11px] truncate {item.tone === 'teal' ? 'text-silicon-teal' : item.tone === 'orange' ? 'text-alert-orange' : 'text-signal-gold'}">
							{item.command}
						</div>
					</div>
				{/each}
			</div>

			<!-- Single-line IdentityAgent Config Bar -->
			<div class="p-4 rounded-lg bg-carbon-card border border-hairline-border flex flex-col lg:flex-row items-start lg:items-center justify-between gap-4">
				<div class="flex items-center gap-3">
					<Icon name="tune" class="w-5 h-5 text-silicon-teal shrink-0" />
					<div>
						<div class="font-headline-sm text-body-md text-light-ink font-semibold">
							Single-line OpenSSH Config + Browser Console
						</div>
						<p class="font-body-sm text-body-sm text-slate-body">
							Add to <code class="text-silicon-teal font-mono">~/.ssh/config</code> and approve via WebHID or BLE at
							<a href={APP_URL} target="_blank" rel="noopener noreferrer" class="text-silicon-teal underline">app.humbled.ideomind.org</a>.
						</p>
					</div>
				</div>

				<div class="flex items-center justify-between gap-2 w-full lg:w-auto bg-obsidian-canvas border border-hairline-border px-3 py-2 rounded-xs font-mono text-mono-sm text-light-ink overflow-x-auto">
					<div class="whitespace-nowrap">
						<span class="text-silicon-teal">IdentityAgent</span>
						<span> /tmp/humbled-ssh-agent.sock</span>
					</div>
					<button
						type="button"
						onclick={copyConfig}
						class="ml-2 inline-flex items-center gap-1 text-slate-muted hover:text-silicon-teal transition-colors cursor-pointer shrink-0"
						aria-label="Copy OpenSSH IdentityAgent snippet"
					>
						<Icon name={copied ? 'check' : 'content_copy'} class="w-4 h-4 {copied ? 'text-silicon-teal' : ''}" />
						{#if copied}
							<span class="text-[10px] text-silicon-teal uppercase">Copied</span>
						{/if}
					</button>
				</div>
			</div>
		</div>
	</div>
</section>
