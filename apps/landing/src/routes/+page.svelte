<script lang="ts">
	import ArchitectureSection from '#lib/components/ArchitectureSection.svelte';
	import ClosingCta from '#lib/components/ClosingCta.svelte';
	import CompatibilitySection from '#lib/components/CompatibilitySection.svelte';
	import DemoShowcaseSection from '#lib/components/DemoShowcaseSection.svelte';
	import FaqSection from '#lib/components/FaqSection.svelte';
	import FeaturesSection from '#lib/components/FeaturesSection.svelte';
	import Footer from '#lib/components/Footer.svelte';
	import Header from '#lib/components/Header.svelte';
	import HeroSection from '#lib/components/HeroSection.svelte';
	import OpenSourceSection from '#lib/components/OpenSourceSection.svelte';
	import PricingSection from '#lib/components/PricingSection.svelte';
	import RequestAccessSection from '#lib/components/RequestAccessSection.svelte';
	import SiliconExplorer from '#lib/components/SiliconExplorer.svelte';
	import TelemetryCockpit from '#lib/components/TelemetryCockpit.svelte';
	import ThreatModelSection from '#lib/components/ThreatModelSection.svelte';
	import TrustStrip from '#lib/components/TrustStrip.svelte';
	import { NAV_LINKS } from '#lib/data/landing.js';

	let selectedTierHint = $state('');
	let activeSection = $state('');

	function handleSelectTier(tierHint: string) {
		selectedTierHint = tierHint;
	}

	$effect(() => {
		if (typeof IntersectionObserver === 'undefined') return;
		const ids = NAV_LINKS.map((link) => link.id);
		const elements = ids
			.map((id) => document.getElementById(id))
			.filter((el): el is HTMLElement => el !== null);

		if (elements.length === 0) return;

		const observer = new IntersectionObserver(
			(entries) => {
				const visible = entries
					.filter((entry) => entry.isIntersecting)
					.sort((a, b) => b.intersectionRatio - a.intersectionRatio);
				if (visible.length > 0) {
					activeSection = visible[0].target.id;
				}
			},
			{
				rootMargin: '-20% 0px -55% 0px',
				threshold: [0.1, 0.35, 0.6]
			}
		);

		for (const el of elements) observer.observe(el);

		return () => observer.disconnect();
	});
</script>

<svelte:head>
	<title>Humbled — Hardware-Backed SSH Key on Baochip-1x</title>
</svelte:head>

<Header {activeSection} />

<main class="w-full pt-16 bg-surface">
	<div class="flex flex-col w-full">
		<HeroSection />
		<TrustStrip />
		<DemoShowcaseSection />
		<ThreatModelSection />
		<ArchitectureSection />
		<SiliconExplorer />
		<TelemetryCockpit />
		<FeaturesSection />
		<CompatibilitySection />
		<OpenSourceSection />
		<PricingSection onSelectTier={handleSelectTier} />
		<RequestAccessSection tierHint={selectedTierHint} />
		<FaqSection />
		<ClosingCta />
	</div>
</main>

<Footer />
