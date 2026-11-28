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
		content="Privacy Notice for Humbled early-access and enterprise enquiry submissions."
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
				LEGAL &amp; DATA HANDLING // DRAFT FOR OWNER REVIEW
			</div>
			<h1 class="font-headline-lg text-headline-lg text-on-surface font-semibold">
				Privacy Notice
			</h1>
			<p class="font-body-sm text-body-sm text-outline mt-2">
				Last updated: November 27, 2026
			</p>
		</header>

		<div
			class="p-space-md rounded-lg bg-surface-container-low border border-primary/30 font-body-sm text-body-sm text-on-surface-variant"
		>
			<strong class="text-primary font-mono-sm uppercase">Review Notice:</strong> This privacy notice
			is a draft prepared for the project owner’s review prior to public launch.
		</div>

		<section class="space-y-space-sm">
			<h2 class="font-headline-sm text-headline-sm text-on-surface font-medium">
				1. Information We Collect
			</h2>
			<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
				This static site sets no tracking cookies and loads no third-party advertising beacons. When
				you submit the Early Access and Enterprise Enquiry Google Form, we collect only the details
				you choose to provide: your full name, work email address, company or organisation, optional
				role, company size, estimated units needed, primary SSH/signing use cases, target operating
				systems, timeline, optional security/compliance notes, optional budget range, and referral
				source (<code class="font-mono-sm text-primary">landing-page</code>).
			</p>
		</section>

		<section class="space-y-space-sm">
			<h2 class="font-headline-sm text-headline-sm text-on-surface font-medium">
				2. Why We Collect It &amp; Who Sees It
			</h2>
			<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
				Submitted responses are used solely to evaluate pilot hardware demand, coordinate early-access
				allocations, and follow up on enterprise or engineering enquiries. Responses are stored in a
				private Google Sheet accessible only to the Humbled project owner and maintainers. We do not
				sell or share your enquiry data with third-party data brokers.
			</p>
		</section>

		<section class="space-y-space-sm">
			<h2 class="font-headline-sm text-headline-sm text-on-surface font-medium">
				3. Retention &amp; Deletion Requests
			</h2>
			<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
				Enquiry records are retained only for as long as needed to coordinate early-access pilot
				batches or ongoing evaluation discussions. To request access, correction, or deletion of your
				submitted information, email
				<a class="text-primary hover:underline" href="mailto:{SECURITY_EMAIL}">
					{SECURITY_EMAIL}
				</a>.
			</p>
		</section>
	</div>
</main>

<Footer />
