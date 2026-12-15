<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import {
		buildGoogleFormUrl,
		FORM_CONFIG,
		SECURITY_EMAIL
	} from '#lib/data/landing.js';

	const embedSrc = buildGoogleFormUrl({ embedded: true });
	const newTabHref = buildGoogleFormUrl({ embedded: false });

	const directMailHref = (() => {
		const subject = encodeURIComponent('Humbled — Request Early Access');
		const body = encodeURIComponent(
			`Hi Humbled team,\n\nI would like to request early access for Humbled hardware / evaluation updates.\n\nName:\nEmail:\nOrganization / Project:\nUnits needed:\nPrimary use (SSH signing / Git commit signing / Dev / Research):\nOperating systems (Linux / Windows / macOS):\n`
		);
		return `mailto:${SECURITY_EMAIL}?subject=${subject}&body=${body}`;
	})();
</script>

<section
	id="request-access"
	class="w-full bg-surface-container-lowest py-space-xl lg:py-24 border-b border-outline-variant/30"
>
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop">
		<div class="grid grid-cols-1 lg:grid-cols-12 gap-space-xl items-start">
			<!-- Left Overview -->
			<div class="lg:col-span-5">
				<div class="font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-2">
					REQUEST EARLY ACCESS
				</div>
				<h2
					class="font-headline-lg text-headline-lg text-on-surface font-semibold tracking-tight mb-space-md"
				>
					Reserve pre-flashed hardware or join early access.
				</h2>
				<p class="font-body-lg text-body-lg text-on-surface-variant mb-space-md">
					Humbled runs today on physical Baochip-1x / Dabao silicon with standalone Xous firmware,
					USB-C HID, ESP32 BLE wireless transport, and open-source host tooling. Use this form to
					request assembled pilot units or early-access batch updates.
				</p>

				<div
					class="p-space-md rounded-xl bg-surface-container-low border border-outline-variant/50 space-y-space-sm mb-space-lg"
				>
					<div class="flex items-start gap-space-xs">
						<Icon name="developer_board" class="w-5 h-5 text-primary mt-0.5 shrink-0" />
						<p class="font-body-sm text-body-sm text-on-surface">
							Physical Baochip-1x / Dabao hardware supported via <code class="font-mono-sm text-primary">HMBL-HID</code> (`0x1D50:0x6197`), Chrome WebHID, and wireless ESP32 BLE (`UART2`).
						</p>
					</div>
					<div class="flex items-start gap-space-xs">
						<Icon name="verified_user" class="w-5 h-5 text-primary mt-0.5 shrink-0" />
						<p class="font-body-sm text-body-sm text-on-surface">
							Open-source GPLv3 stack verified across 161 Rust workspace tests and full Playwright + stock OpenSSH E2E suites, with public audits in <code class="font-mono-sm text-primary">docs/audit/</code> and <code class="font-mono-sm text-primary">docs/security/</code>.
						</p>
					</div>
					<div class="flex items-start gap-space-xs">
						<Icon name="security" class="w-5 h-5 text-primary mt-0.5 shrink-0" />
						<p class="font-body-sm text-body-sm text-on-surface">
							Works directly with unmodified <code class="font-mono-sm text-primary">ssh</code> and <code class="font-mono-sm text-primary">git</code> over native Unix domain sockets and Windows Named Pipes.
						</p>
					</div>
				</div>

				<div class="text-on-surface-variant font-mono-sm text-mono-sm flex items-center gap-2">
					<Icon name="mail" class="w-4 h-4 text-primary shrink-0" />
					<span>
						Prefer direct email? Write to
						<a class="text-primary hover:underline" href={directMailHref}>
							{SECURITY_EMAIL}
						</a>
					</span>
				</div>
			</div>

			<!-- Right Request Early Access Form Card -->
			<div class="lg:col-span-7">
				<div
					class="p-space-md sm:p-space-lg rounded-xl bg-surface-container border border-outline-variant/60 shadow-xl"
				>
					<div
						class="flex flex-wrap items-center justify-between gap-2 pb-space-md mb-space-md border-b border-outline-variant/40"
					>
						<div>
							<h3 class="font-headline-sm text-headline-sm text-on-surface font-medium">
								Humbled — Early Access Request Form
							</h3>
							<p class="font-body-sm text-body-sm text-on-surface-variant mt-0.5">
								Share your workflow and OS setup to register for hardware kits and release updates.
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
								title="Humbled Request Early Access Form"
								class="w-full min-h-[760px] sm:min-h-[820px] border-0 block"
								loading="lazy"
							>
								Loading Early Access form…
							</iframe>
						</div>
					{:else}
						<div
							class="p-space-lg rounded-lg bg-surface-container-lowest border border-outline-variant/50 space-y-space-md"
						>
							<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
								Open the early-access request form in a new tab or send your request directly via email.
							</p>
							<div class="flex flex-wrap items-center gap-space-sm pt-1">
								<a
									href={newTabHref}
									target="_blank"
									rel="noopener noreferrer"
									class="inline-flex items-center justify-center gap-2 px-5 py-2.5 rounded bg-primary-container text-on-primary-container hover:bg-primary font-headline-sm text-body-md font-semibold transition-colors"
								>
									<span>Open form in a new tab</span>
									<Icon name="open_in_new" class="w-4 h-4" />
								</a>
								<a
									href={directMailHref}
									class="inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded border border-outline-variant/60 bg-surface-container hover:border-primary/40 text-on-surface font-mono-sm text-mono-sm transition-colors"
								>
									<span>Send request via email</span>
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
