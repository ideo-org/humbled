<script lang="ts">
	import Footer from '#lib/components/Footer.svelte';
	import Header from '#lib/components/Header.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import { GITHUB_REPO_URL, SECURITY_EMAIL } from '#lib/data/landing.js';
</script>

<svelte:head>
	<title>Security &amp; Prototype Status — Humbled</title>
	<meta
		name="description"
		content="Security disclosure contact and honest prototype validation status for Humbled."
	/>
</svelte:head>

<Header />

<main class="w-full pt-24 pb-space-xl bg-surface min-h-[calc(100vh-14rem)]">
	<div class="max-w-3xl mx-auto px-margin lg:px-margin-desktop space-y-space-lg">
		<a
			href="/"
			class="inline-flex items-center gap-2 font-mono-sm text-mono-sm text-primary hover:underline"
		>
			<Icon name="arrow_back" class="w-4 h-4" />
			<span>Back to Humbled landing page</span>
		</a>

		<header class="border-b border-outline-variant/40 pb-space-md">
			<div class="font-mono-sm text-mono-sm text-primary uppercase tracking-wider mb-2">
				SECURITY POLICY &amp; PROTOTYPE DISCLOSURE
			</div>
			<h1 class="font-headline-lg text-headline-lg text-on-surface font-semibold">
				Security &amp; Validation Status
			</h1>
			<p class="font-body-sm text-body-sm text-outline mt-2">
				Target repository:
				<a
					class="text-primary hover:underline"
					href={GITHUB_REPO_URL}
					target="_blank"
					rel="noopener noreferrer"
				>
					ideo-org/humbled
				</a>
			</p>
		</header>

		<section class="space-y-space-sm">
			<h2 class="font-headline-sm text-headline-sm text-on-surface font-medium">
				Prototype &amp; Simulator-Based Testing Statement
			</h2>
			<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
				Humbled is an open-source prototype (v0.7.0). All current test coverage — including the 120
				Rust workspace tests, OpenSSH Named Pipe / Unix domain socket integration, HMBL v1 framing,
				Visual Challenge + RFC 6238 TOTP evaluation, Dabao security models (TRNG health checks,
				monotonically increasing OWC rollback guards, DPA chaff masking, and tamper zeroization),
				ESP32 SPIFFS bridge simulation, and Playwright end-to-end suites — is simulator-based and
				host-tested. Physical Baochip-1x / Dabao and ESP32-WROOM-32 hardware validation is in
				progress.
			</p>
			<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
				Do not treat pre-hardware prototype builds as certified or formally audited for regulated
				production environments.
			</p>
		</section>

		<section class="space-y-space-sm">
			<h2 class="font-headline-sm text-headline-sm text-on-surface font-medium">
				Reporting a Vulnerability
			</h2>
			<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
				If you discover a vulnerability in the Humbled agent, signer protocol, firmware bridge, or
				this landing site, please report it privately before public disclosure:
			</p>
			<div
				class="p-space-md rounded-lg bg-surface-container-low border border-outline-variant/60 font-mono-sm text-mono-sm space-y-1"
			>
				<div>
					<span class="text-outline">Security Contact: </span>
					<a class="text-primary hover:underline" href="mailto:{SECURITY_EMAIL}">
						{SECURITY_EMAIL}
					</a>
				</div>
				<div>
					<span class="text-outline">Threat Model Docs: </span>
					<a
						class="text-secondary hover:text-primary hover:underline"
						href="{GITHUB_REPO_URL}/blob/main/docs/humbled/threat-model.md"
						target="_blank"
						rel="noopener noreferrer"
					>
						docs/humbled/threat-model.md
					</a>
				</div>
			</div>
		</section>
	</div>
</main>

<Footer />
