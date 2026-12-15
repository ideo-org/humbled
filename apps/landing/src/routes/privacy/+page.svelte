<script lang="ts">
	import Footer from '#lib/components/Footer.svelte';
	import Header from '#lib/components/Header.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import { SECURITY_EMAIL } from '#lib/data/landing.js';
</script>

<svelte:head>
	<title>Privacy Notice — Humbled</title>
	<meta
		name="description"
		content="Privacy Notice for Humbled early-access hardware and evaluation requests."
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
				DATA HANDLING &amp; PRIVACY
			</div>
			<h1 class="font-headline-lg text-headline-lg text-on-surface font-semibold">
				Privacy Notice
			</h1>
			<p class="font-body-sm text-body-sm text-outline mt-2">
				Last updated: December 15, 2026
			</p>
		</header>

		<section class="space-y-space-sm">
			<h2 class="font-headline-sm text-headline-sm text-on-surface font-medium">
				1. Information We Collect
			</h2>
			<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
				This static site sets no tracking cookies and loads no third-party analytics or advertising
				beacons. When you submit the Request Early Access Google Form, we collect only the details
				you choose to provide: your name, email address, organization or project, estimated units
				needed, primary SSH/signing use cases, target operating systems, timeline, optional notes,
				and referral source (<code class="font-mono-sm text-primary">landing-page</code>).
			</p>
		</section>

		<section class="space-y-space-sm">
			<h2 class="font-headline-sm text-headline-sm text-on-surface font-medium">
				2. Why We Collect It &amp; Who Sees It
			</h2>
			<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
				Submitted responses are used solely to coordinate pilot hardware demand, allocate early-access
				units, and follow up on evaluation requests. Responses are accessible only to the Humbled
				project maintainers and are never sold or shared with third-party data brokers.
			</p>
		</section>

		<section class="space-y-space-sm">
			<h2 class="font-headline-sm text-headline-sm text-on-surface font-medium">
				3. Retention &amp; Deletion Requests
			</h2>
			<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
				Request records are retained only as needed to coordinate hardware batches or ongoing
				evaluation discussions. To request access, correction, or deletion of your submitted
				information, email
				<a class="text-primary hover:underline" href="mailto:{SECURITY_EMAIL}">
					{SECURITY_EMAIL}
				</a>.
			</p>
		</section>
	</div>
</main>

<Footer />
