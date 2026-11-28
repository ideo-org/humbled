<script lang="ts">
	import { page } from '$app/state';
	import Footer from '#lib/components/Footer.svelte';
	import Header from '#lib/components/Header.svelte';
	import Icon from '#lib/components/Icon.svelte';
</script>

<svelte:head>
	<title>{page.status} — Humbled</title>
</svelte:head>

<Header />

<main class="w-full pt-24 pb-space-xl bg-surface min-h-[calc(100vh-14rem)] flex items-center">
	<div class="max-w-2xl mx-auto px-margin lg:px-margin-desktop text-center space-y-space-md">
		<div
			class="inline-flex items-center gap-2 px-3 py-1 rounded-full border border-error/40 bg-surface-container-low text-error font-mono-sm text-mono-sm uppercase"
		>
			<span>ERR // {page.status}</span>
		</div>

		<h1 class="font-headline-xl text-headline-lg sm:text-headline-xl text-on-surface font-semibold">
			{page.status === 404 ? 'Route not found.' : 'Unexpected error.'}
		</h1>

		<p class="font-body-lg text-body-lg text-on-surface-variant">
			{page.error?.message || 'The requested path does not exist on humbled.ideomind.org.'}
		</p>

		<div class="pt-space-sm">
			<a
				href="/"
				class="inline-flex items-center gap-2 px-5 py-2.5 rounded bg-primary-container text-on-primary-container hover:bg-primary font-headline-sm text-body-md font-semibold transition-all"
			>
				<Icon name="arrow_back" class="w-4 h-4" />
				<span>Return to Humbled</span>
			</a>
		</div>
	</div>
</main>

<Footer />
