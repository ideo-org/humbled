<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import {
		buildGoogleFormUrl,
		FORM_CONFIG,
		SECURITY_EMAIL
	} from '#lib/data/landing.js';

	interface Props {
		tierHint?: string;
	}

	let { tierHint = '' }: Props = $props();

	let embedSrc = $derived(buildGoogleFormUrl({ embedded: true, tierHint }));
	let newTabHref = $derived(buildGoogleFormUrl({ embedded: false, tierHint }));

	let directMailHref = $derived.by(() => {
		const subject = encodeURIComponent('Humbled Early Access & Enterprise Enquiry');
		const body = encodeURIComponent(
			`Hi Humbled team,\n\nWe would like to request early-access evaluation details.${tierHint ? `\nInterested tier: ${tierHint}` : ''}\n\nName:\nCompany:\nCompany size:\nUnits needed:\nPrimary use (SSH signing / Git commit signing / CI/CD / Admin access):\nOperating systems (Linux / Windows / macOS):\n`
		);
		return `mailto:${SECURITY_EMAIL}?subject=${subject}&body=${body}`;
	});
</script>

<section
	id="request-access"
	class="w-full bg-surface-container-lowest py-space-xl lg:py-24 border-b border-outline-variant/30"
>
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop">
		<div class="grid grid-cols-1 lg:grid-cols-12 gap-space-xl items-start">
			<!-- Left Pitch -->
			<div class="lg:col-span-5">
				<div class="font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-2">
					EARLY ACCESS &amp; ENTERPRISE ENQUIRY
				</div>
				<h2
					class="font-headline-lg text-headline-lg text-on-surface font-semibold tracking-tight mb-space-md"
				>
					Evaluate enclave-enforced SSH across your engineering team.
				</h2>
				<p class="font-body-lg text-body-lg text-on-surface-variant mb-space-md">
					Humbled is an open-source prototype tested in simulation with physical Baochip-1x / Dabao
					hardware validation in progress. Share your workflow details to register for pilot
					updates and limited evaluation units.
				</p>

				<div
					class="p-space-md rounded bg-surface-container-low border border-outline-variant/50 space-y-space-sm mb-space-lg"
				>
					<div class="flex items-start gap-space-xs">
						<Icon name="verified_user" class="w-5 h-5 text-primary mt-0.5 shrink-0" />
						<p class="font-body-sm text-body-sm text-on-surface">
							Key-isolation architecture verified across 120 Rust tests and Playwright OpenSSH E2E
							suites; formal security audits and certifications are planned.
						</p>
					</div>
					<div class="flex items-start gap-space-xs">
						<Icon name="security" class="w-5 h-5 text-primary mt-0.5 shrink-0" />
						<p class="font-body-sm text-body-sm text-on-surface">
							Works directly with stock OpenSSH via native Unix domain sockets and Windows Named
							Pipes.
						</p>
					</div>
				</div>

				{#if tierHint}
					<div
						class="mb-space-md px-3 py-2 rounded bg-surface-container border border-primary/40 font-mono-sm text-mono-sm text-primary flex items-center justify-between gap-2"
					>
						<span>SELECTED TIER: {tierHint}</span>
						<span class="text-outline text-[10px]">PREFILL READY</span>
					</div>
				{/if}

				<div class="text-on-surface-variant font-mono-sm text-mono-sm">
					Questions on evaluation or pilot hardware? Write to
					<a class="text-primary hover:underline" href="mailto:{SECURITY_EMAIL}">
						{SECURITY_EMAIL}
					</a>
				</div>
			</div>

			<!-- Right Google Form Integration Card (Option A) -->
			<div class="lg:col-span-7">
				<div
					class="p-space-md sm:p-space-lg rounded-xl bg-surface-container border border-outline-variant/60 shadow-xl"
				>
					<div
						class="flex flex-wrap items-center justify-between gap-2 pb-space-md mb-space-md border-b border-outline-variant/40"
					>
						<div>
							<div class="font-headline-sm text-headline-sm text-on-surface font-medium">
								Humbled: Early Access and Enterprise Enquiry
							</div>
							<p class="font-body-sm text-body-sm text-on-surface-variant mt-0.5">
								Tell us about your team and we'll get back to you. Early-access units are limited.
							</p>
						</div>

						<a
							href={newTabHref}
							target="_blank"
							rel="noopener noreferrer"
							class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded border border-primary/40 bg-surface-container-low hover:bg-surface-container-high text-primary font-mono-sm text-mono-sm font-medium transition-colors shrink-0"
						>
							<span>Open form in a new tab</span>
							<Icon name="open_in_new" class="w-3.5 h-3.5" />
						</a>
					</div>

					{#if FORM_CONFIG.configured}
						<div class="w-full overflow-hidden rounded-lg border border-outline-variant/50 bg-[#0b0d0c]">
							<iframe
								src={embedSrc}
								title="Humbled Early Access and Enterprise Enquiry"
								class="w-full min-h-[760px] sm:min-h-[820px] border-0 block"
								loading="lazy"
							>
								Loading Google Form…
							</iframe>
						</div>
					{:else}
						<div
							class="p-space-lg rounded-lg bg-surface-container-lowest border border-outline-variant/50 space-y-space-md"
						>
							<div class="flex items-center gap-2 text-primary font-mono-sm text-mono-sm uppercase">
								<span class="w-2 h-2 rounded-full bg-primary animate-pulse"></span>
								<span>GOOGLE FORM PENDING PUBLICATION</span>
							</div>

							<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
								The Google Form draft was created and linked in <code
									class="font-mono-sm text-primary bg-surface-container px-1 py-0.5 rounded"
									>config/form.json</code
								>, and is awaiting field setup &amp; publishing. Once published with its entry IDs,
								the embedded form renders automatically here.
							</p>

							<div class="flex flex-wrap items-center gap-space-sm pt-1">
								<a
									href={newTabHref}
									target="_blank"
									rel="noopener noreferrer"
									class="inline-flex items-center justify-center gap-2 px-5 py-2.5 rounded bg-primary-container text-on-primary-container hover:bg-primary font-headline-sm text-body-md font-semibold transition-all shadow-[0_0_16px_rgba(34,229,139,0.3)]"
								>
									<span>Open form in a new tab</span>
									<Icon name="open_in_new" class="w-4 h-4" />
								</a>

								<a
									href={directMailHref}
									class="inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded border border-outline-variant/60 bg-surface-container hover:border-primary/40 text-on-surface font-mono-sm text-mono-sm transition-colors"
								>
									<span>Send enquiry via email</span>
								</a>
							</div>
						</div>
					{/if}

					<div
						class="mt-space-md flex flex-wrap items-center justify-between gap-2 font-mono-sm text-[11px] text-on-surface-variant"
					>
						<span>
							No third-party analytics or ad trackers. See our
							<a href="/privacy" class="text-primary hover:underline">Privacy Notice</a>.
						</span>
						<span class="text-outline">SOURCE: {FORM_CONFIG.sourceValue}</span>
					</div>
				</div>
			</div>
		</div>
	</div>
</section>
