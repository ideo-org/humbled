<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import {
		GALLERY_ITEMS,
		type GalleryCategory,
		type GalleryItem
	} from '#lib/data/landing.js';

	const CATEGORIES: Array<{ id: GalleryCategory; label: string }> = [
		{ id: 'all', label: 'All Media' },
		{ id: 'app-ui', label: 'App Screenshots' },
		{ id: 'auth-ui', label: 'Onboarding & 1P*' },
		{ id: 'ssh-e2e', label: 'SSH & Silicon E2E' },
		{ id: 'hardware-photo', label: 'Hardware Photos' },
		{ id: 'hardware-video', label: 'Assembly Videos' }
	];

	function countForCategory(cat: GalleryCategory): number {
		if (cat === 'all') return GALLERY_ITEMS.length;
		return GALLERY_ITEMS.filter((item) => item.category === cat).length;
	}

	let activeCategory = $state<GalleryCategory>('all');
	let filteredItems = $derived<GalleryItem[]>(
		activeCategory === 'all'
			? GALLERY_ITEMS
			: GALLERY_ITEMS.filter((item) => item.category === activeCategory)
	);

	let activeIndex = $state(0);
	let activeItem = $derived(filteredItems[activeIndex] ?? filteredItems[0]);

	let contextPanel = $state<'hardware' | 'terminal'>('terminal');
	let terminalTab = $state<'success' | 'failure'>('success');
	let announcement = $state('');
	let stripTrack: HTMLDivElement | undefined = $state();

	function syncContextForItem(item: GalleryItem | undefined) {
		if (!item) return;
		contextPanel = item.contextMode;
		if (item.outcome) {
			terminalTab = item.outcome;
		}
	}

	function announceSlide(index: number, item: GalleryItem | undefined, total: number) {
		if (!item) return;
		announcement = `Showing slide ${index + 1} of ${total}: ${item.title}`;
	}

	function scrollCardIntoTrack(idx: number) {
		if (!stripTrack) return;
		const card = stripTrack.querySelector<HTMLElement>(`[data-slide-idx="${idx}"]`);
		if (!card) return;
		const cardLeft = card.offsetLeft;
		const cardRight = cardLeft + card.offsetWidth;
		const trackLeft = stripTrack.scrollLeft;
		const trackRight = trackLeft + stripTrack.clientWidth;

		if (cardLeft < trackLeft) {
			stripTrack.scrollBy({ left: cardLeft - trackLeft - 12 });
		} else if (cardRight > trackRight) {
			stripTrack.scrollBy({ left: cardRight - trackRight + 12 });
		}
	}

	function selectCategory(category: GalleryCategory) {
		activeCategory = category;
		activeIndex = 0;
		const nextItems =
			category === 'all'
				? GALLERY_ITEMS
				: GALLERY_ITEMS.filter((item) => item.category === category);
		const first = nextItems[0];
		syncContextForItem(first);
		announceSlide(0, first, nextItems.length);
		if (stripTrack) {
			stripTrack.scrollTo({ left: 0 });
		}
	}

	function selectSlide(idx: number) {
		if (filteredItems.length === 0) return;
		const normalized = ((idx % filteredItems.length) + filteredItems.length) % filteredItems.length;
		activeIndex = normalized;
		const item = filteredItems[normalized];
		syncContextForItem(item);
		announceSlide(normalized, item, filteredItems.length);
		scrollCardIntoTrack(normalized);
	}

	function prevSlide() {
		selectSlide(activeIndex - 1);
	}

	function nextSlide() {
		selectSlide(activeIndex + 1);
	}

	function shuffleSlide() {
		if (filteredItems.length <= 1) return;
		let next = activeIndex;
		while (next === activeIndex) {
			next = Math.floor(Math.random() * filteredItems.length);
		}
		selectSlide(next);
	}

	function scrollCarouselStrip(direction: 'prev' | 'next') {
		if (!stripTrack) return;
		const step = Math.max(stripTrack.clientWidth * 0.72, 260);
		stripTrack.scrollBy({ left: direction === 'next' ? step : -step });
	}
</script>

<section
	id="gallery"
	aria-label="Product and demo gallery"
	class="w-full bg-surface-container-lowest py-space-xl lg:py-24 border-b border-outline-variant/40"
>
	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop space-y-8">
		<!-- Section Header + Controls -->
		<div class="flex flex-col lg:flex-row lg:items-end justify-between gap-6">
			<div class="space-y-2.5 max-w-2xl">
				<div
					class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-primary/10 border border-primary/35 text-primary font-mono-sm text-mono-sm font-semibold uppercase tracking-wider"
				>
					<Icon name="photo_camera" class="w-3.5 h-3.5" />
					<span>APP SCREENSHOTS · ONBOARDING · SSH E2E · HARDWARE</span>
				</div>
				<h2 class="font-headline-lg text-headline-lg sm:text-[2.25rem] font-semibold tracking-tight text-on-surface">
					Live App, Onboarding &amp; OpenSSH E2E Recordings.
				</h2>
				<p class="font-body-md sm:font-body-lg text-body-md sm:text-body-lg text-on-surface-variant">
					Inspect live Humbled OS app screenshots (Desktop, Connect Device, Onboarding, 1P*Auth PIN, WASM Sandbox), onboarding &amp; SSH E2E videos, and physical Baochip-1x hardware.
				</p>
			</div>

			<div class="flex flex-wrap items-center gap-2">
				<button
					type="button"
					onclick={shuffleSlide}
					disabled={filteredItems.length <= 1}
					aria-label="Jump to a random slide in the gallery"
					class="inline-flex items-center gap-1.5 min-h-[40px] px-3.5 py-2 rounded-lg border border-primary/40 bg-primary/10 hover:bg-primary/20 disabled:opacity-40 text-mono-sm font-mono-sm font-semibold text-primary cursor-pointer transition-colors"
				>
					<Icon name="shuffle" class="w-4 h-4" />
					<span>Shuffle</span>
				</button>

				<button
					type="button"
					onclick={prevSlide}
					disabled={filteredItems.length <= 1}
					aria-label="Previous gallery item"
					class="inline-flex items-center gap-1 min-h-[40px] px-3.5 py-2 rounded-lg border border-outline-variant/60 bg-surface-container hover:border-primary/50 disabled:opacity-40 text-mono-sm font-mono-sm text-on-surface cursor-pointer transition-colors"
				>
					<Icon name="chevron_left" class="w-4 h-4" />
					<span>Prev</span>
				</button>

				<span class="px-2.5 py-2 font-mono-sm text-mono-sm text-on-surface-variant tabular-nums">
					{activeIndex + 1} / {filteredItems.length}
				</span>

				<button
					type="button"
					onclick={nextSlide}
					disabled={filteredItems.length <= 1}
					aria-label="Next gallery item"
					class="inline-flex items-center gap-1 min-h-[40px] px-3.5 py-2 rounded-lg border border-outline-variant/60 bg-surface-container hover:border-primary/50 disabled:opacity-40 text-mono-sm font-mono-sm text-on-surface cursor-pointer transition-colors"
				>
					<span>Next</span>
					<Icon name="chevron_right" class="w-4 h-4" />
				</button>
			</div>
		</div>

		<!-- Category Filter Toolbar -->
		<div
			role="toolbar"
			aria-label="Filter gallery items by category"
			class="flex flex-wrap items-center gap-2"
		>
			{#each CATEGORIES as cat (cat.id)}
				{@const count = countForCategory(cat.id)}
				{@const selected = activeCategory === cat.id}
				<button
					type="button"
					aria-pressed={selected}
					onclick={() => selectCategory(cat.id)}
					class="inline-flex items-center gap-2 min-h-[40px] px-3.5 py-2 rounded-xl border font-mono-sm text-mono-sm transition-all cursor-pointer touch-manipulation {selected
						? 'border-primary bg-primary/15 text-primary font-semibold ring-1 ring-primary/40'
						: 'border-outline-variant/60 bg-surface-container text-on-surface-variant hover:border-primary/40 hover:text-on-surface'}"
				>
					<span>{cat.label}</span>
					<span
						class="px-1.5 py-0.5 rounded text-[10px] tabular-nums {selected
							? 'bg-primary-container text-on-primary-container font-bold'
							: 'bg-surface-container-high text-outline'}"
					>
						{count}
					</span>
				</button>
			{/each}
		</div>

		<!-- Featured Stage + Contextual Spec / Terminal Card -->
		<div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
			<!-- Primary Viewport (7 Cols) -->
			<figure
				class="lg:col-span-7 rounded-2xl border border-outline-variant/70 bg-surface-container overflow-hidden shadow-2xl m-0"
			>
				<div
					class="flex items-center justify-between gap-3 px-4 py-3 border-b border-outline-variant/50 bg-surface-container-low"
				>
					<div class="flex items-center gap-2 min-w-0">
						<Icon
							name={activeItem.kind === 'image' ? 'photo_camera' : 'videocam'}
							class="w-4 h-4 shrink-0 {activeItem.outcome === 'failure' ? 'text-error' : 'text-primary'}"
						/>
						<span class="font-mono-sm text-mono-md font-semibold text-on-surface truncate">
							{activeItem.title}
						</span>
					</div>
					<span
						class="px-2.5 py-0.5 rounded-full border font-mono-sm text-[10px] font-semibold shrink-0 uppercase tracking-wide {activeItem.outcome === 'failure'
							? 'bg-error-container/30 border-error/40 text-error'
							: 'bg-primary/15 border-primary/35 text-primary'}"
					>
						{activeItem.tag}
					</span>
				</div>

				{#key activeItem.src}
					<div class="bg-black w-full aspect-[16/10] flex items-center justify-center overflow-hidden">
						{#if activeItem.kind === 'image'}
							<img
								src={activeItem.src}
								alt={activeItem.title}
								width="1280"
								height="800"
								loading="eager"
								class="w-full h-full object-contain"
							/>
						{:else}
							<video
								width="1280"
								height="800"
								class="w-full h-full object-contain"
								controls
								playsinline
								preload="none"
								poster={activeItem.poster}
							>
								<source src={activeItem.src} type="video/mp4" />
								{#if activeItem.vtt}
									<track
										kind="subtitles"
										src={activeItem.vtt}
										srclang="en"
										label="English"
										default
									/>
								{/if}
							</video>
						{/if}
					</div>
				{/key}

				<figcaption
					class="px-4 py-3.5 border-t border-outline-variant/50 bg-surface-container-low font-body-sm text-body-sm text-on-surface-variant leading-relaxed"
				>
					{activeItem.caption}
				</figcaption>
			</figure>

			<!-- Contextual Side Panel: Hardware Specs or Sanitized Terminal (5 Cols) -->
			<div
				class="lg:col-span-5 rounded-2xl border border-outline-variant/70 bg-surface-container-low overflow-hidden shadow-xl"
			>
				<div
					class="flex items-center justify-between gap-2 px-4 py-2.5 border-b border-outline-variant/50 bg-surface-container"
				>
					<span class="font-mono-sm text-[11px] uppercase tracking-wider text-on-surface-variant font-semibold">
						{contextPanel === 'hardware' ? 'HARDWARE SPEC & PINOUT' : 'ZSH // SSH HUMBLED'}
					</span>

					<div
						class="inline-flex items-center gap-1 rounded-lg bg-surface-container-lowest p-0.5 border border-outline-variant/50"
					>
						<button
							type="button"
							onclick={() => (contextPanel = 'hardware')}
							class="px-2.5 py-1.5 rounded-md font-mono-sm text-[11px] cursor-pointer transition-colors {contextPanel === 'hardware'
								? 'bg-primary/20 text-primary font-semibold'
								: 'text-on-surface-variant hover:text-on-surface'}"
						>
							Hardware
						</button>
						<button
							type="button"
							onclick={() => (contextPanel = 'terminal')}
							class="px-2.5 py-1.5 rounded-md font-mono-sm text-[11px] cursor-pointer transition-colors {contextPanel === 'terminal'
								? 'bg-primary/20 text-primary font-semibold'
								: 'text-on-surface-variant hover:text-on-surface'}"
						>
							Terminal
						</button>
					</div>
				</div>

				{#if contextPanel === 'hardware'}
					<div class="p-4 sm:p-5 space-y-4">
						<div class="space-y-1">
							<div class="font-mono-sm text-[11px] text-primary uppercase font-semibold">
								Baochip-1x / Dabao + ESP32-WROOM-32 Stack
							</div>
							<p class="font-body-sm text-body-sm text-on-surface-variant">
								Runs the standalone swapless Xous OS enclave (`apps-dabao/humbled-enclave`) directly on Crossbar silicon with untrusted wireless BLE forwarding.
							</p>
						</div>

						<div class="space-y-2 font-mono-sm text-mono-sm">
							<div class="p-2.5 rounded-lg bg-surface-container-lowest border border-outline-variant/40 flex justify-between gap-3">
								<span class="text-outline">Enclave Chip</span>
								<span class="text-on-surface text-right font-medium">Baochip-1x / Dabao (RV32EC)</span>
							</div>
							<div class="p-2.5 rounded-lg bg-surface-container-lowest border border-outline-variant/40 flex justify-between gap-3">
								<span class="text-outline">USB-C HID</span>
								<span class="text-primary text-right font-semibold">HMBL-HID 0x1D50:0x6197</span>
							</div>
							<div class="p-2.5 rounded-lg bg-surface-container-lowest border border-outline-variant/40 flex justify-between gap-3">
								<span class="text-outline">BLE Bridge</span>
								<span class="text-on-surface text-right">ESP32 GATT · UART2 PB13/14</span>
							</div>
							<div class="p-2.5 rounded-lg bg-surface-container-lowest border border-outline-variant/40 flex justify-between gap-3">
								<span class="text-outline">RRAM Vault</span>
								<span class="text-primary text-right font-semibold">HB03 KEK Slot 199 (Slots 200..264)</span>
							</div>
							<div class="p-2.5 rounded-lg bg-surface-container-lowest border border-outline-variant/40 flex justify-between gap-3">
								<span class="text-outline">Entropy Source</span>
								<span class="text-on-surface text-right">bao1x-hal Ring Oscillator TRNG</span>
							</div>
						</div>

						<div class="pt-1 flex items-center justify-between text-[11px] font-mono-sm text-outline border-t border-outline-variant/40">
							<span>Zero Passphrase Re-Entry Post-Reboot</span>
							<a href="#request-access" class="text-primary hover:underline font-semibold">
								Request Unit →
							</a>
						</div>
					</div>
				{:else}
					<div class="bg-[#0B0F17] text-slate-200">
						<div class="flex items-center justify-between px-4 py-2.5 border-b border-slate-800 bg-[#0F1521]">
							<div class="flex items-center gap-2">
								<span class="h-2.5 w-2.5 rounded-full bg-red-500/80"></span>
								<span class="h-2.5 w-2.5 rounded-full bg-amber-500/80"></span>
								<span class="h-2.5 w-2.5 rounded-full bg-emerald-500/80"></span>
								<span class="ml-2 font-mono text-[11px] text-slate-400">zsh — ssh humbled</span>
							</div>
							<div class="flex items-center gap-1 rounded-lg bg-slate-900 p-0.5 border border-slate-800">
								<button
									type="button"
									onclick={() => (terminalTab = 'success')}
									class="px-2.5 py-1 rounded-md font-mono text-[11px] cursor-pointer transition-colors {terminalTab === 'success'
										? 'bg-emerald-500/20 text-emerald-300 font-semibold'
										: 'text-slate-400 hover:text-slate-200'}"
								>
									Authorized
								</button>
								<button
									type="button"
									onclick={() => (terminalTab = 'failure')}
									class="px-2.5 py-1 rounded-md font-mono text-[11px] cursor-pointer transition-colors {terminalTab === 'failure'
										? 'bg-red-500/20 text-red-300 font-semibold'
										: 'text-slate-400 hover:text-slate-200'}"
								>
									Fail-Closed
								</button>
							</div>
						</div>

						<div class="p-4 font-mono text-xs leading-relaxed overflow-x-auto min-h-[250px]">
							{#if terminalTab === 'success'}
								<pre class="whitespace-pre-wrap"><span class="text-cyan-400">humbled</span> on <span class="text-purple-400">main</span> <span class="text-slate-400">[$!?]</span> is <span class="text-amber-300">v1.2.0</span> via <span class="text-orange-400">rustc v1.94.0</span>
<span class="text-emerald-400">❯</span> ssh humbled

<span class="text-amber-300 font-semibold">[HUMBLED AUTH]</span> Complete authorization in your browser:
  <span class="text-sky-400 underline">==&gt; http://127.0.0.1:44556/oauth/device?code=895625</span>

<span class="text-emerald-400">✓ 1P* visual challenge verified on Baochip</span>
<span class="text-emerald-300">humbled-test@x.x.x.x:~$</span> <span class="animate-pulse">▊</span></pre>
							{:else}
								<pre class="whitespace-pre-wrap"><span class="text-cyan-400">humbled</span> on <span class="text-purple-400">main</span> <span class="text-slate-400">[$?]</span> is <span class="text-amber-300">v1.2.0</span> via <span class="text-orange-400">rustc v1.94.0</span>
<span class="text-emerald-400">❯</span> ssh humbled

<span class="text-amber-300 font-semibold">[HUMBLED AUTH]</span> Complete authorization in your browser:
  <span class="text-sky-400 underline">==&gt; http://127.0.0.1:44556/oauth/device?code=708165</span>
<span class="text-red-400">sign_and_send_pubkey: signing failed for ED25519 "~/.ssh/humbled.pub" from agent: agent refused operation</span>
<span class="text-red-400">humbled-test@x.x.x.x: Permission denied (publickey).</span></pre>
							{/if}
						</div>

						<div class="px-4 py-3 border-t border-slate-800 bg-[#0F1521] text-[11px] font-mono text-slate-400">
							Unmodified OpenSSH (`ssh`) talks to `humbled-agent`. Wrong `1P*` inputs or expired windows fail closed with exit code `255`.
						</div>
					</div>
				{/if}
			</div>
		</div>

		<!-- Multi-Slide Horizontal Scroll-Snap Carousel -->
		<div
			role="region"
			aria-roledescription="carousel"
			aria-label="Hardware and video gallery slides"
			class="space-y-3"
		>
			<div class="flex items-center justify-between gap-2">
				<div class="font-mono-sm text-mono-sm text-on-surface-variant">
					<span class="text-primary font-semibold">SLIDE CAROUSEL</span>
					<span class="text-outline"> · Scroll or pick any hardware photo or demo video</span>
				</div>

				<div class="flex items-center gap-1.5">
					<button
						type="button"
						onclick={() => scrollCarouselStrip('prev')}
						aria-label="Scroll carousel strip backward"
						class="inline-flex items-center justify-center w-9 h-9 rounded-lg border border-outline-variant/60 bg-surface-container hover:border-primary/50 text-on-surface cursor-pointer touch-manipulation transition-colors"
					>
						<Icon name="chevron_left" class="w-4 h-4" />
					</button>
					<button
						type="button"
						onclick={() => scrollCarouselStrip('next')}
						aria-label="Scroll carousel strip forward"
						class="inline-flex items-center justify-center w-9 h-9 rounded-lg border border-outline-variant/60 bg-surface-container hover:border-primary/50 text-on-surface cursor-pointer touch-manipulation transition-colors"
					>
						<Icon name="chevron_right" class="w-4 h-4" />
					</button>
				</div>
			</div>

			<p class="visually-hidden" role="status" aria-live="polite">{announcement}</p>

			<div
				bind:this={stripTrack}
				role="group"
				aria-label="Gallery slides"
				class="gallery-carousel-track pb-2"
			>
				{#each filteredItems as item, idx (item.id)}
					{@const isActive = idx === activeIndex}
					<div
						data-slide-idx={idx}
						role="group"
						aria-roledescription="slide"
						aria-label="{idx + 1} of {filteredItems.length}: {item.shortTitle}"
						class="gallery-slide"
					>
						<button
							type="button"
							onclick={() => selectSlide(idx)}
							aria-current={isActive ? 'true' : undefined}
							class="w-full h-full flex flex-col rounded-xl border text-left overflow-hidden transition-all cursor-pointer touch-manipulation {isActive
								? 'border-2 border-primary bg-primary/10 ring-2 ring-primary/30 shadow-[0_0_20px_rgba(34,229,139,0.16)]'
								: 'border-outline-variant/60 bg-surface-container hover:border-primary/45'}"
						>
							<div class="relative w-full aspect-[16/10] bg-black overflow-hidden">
								{#if item.kind === 'image'}
									<img
										src={item.src}
										alt={item.shortTitle}
										width="320"
										height="200"
										loading="lazy"
										fetchpriority="low"
										class="w-full h-full object-cover"
									/>
								{:else if item.poster}
									<img
										src={item.poster}
										alt={item.shortTitle}
										width="320"
										height="200"
										loading="lazy"
										fetchpriority="low"
										class="w-full h-full object-cover opacity-75"
									/>
									<span
										class="absolute inset-0 flex items-center justify-center bg-black/35"
									>
										<span
											class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-surface-container-lowest/90 border border-primary/50 font-mono-sm text-[11px] font-bold text-primary"
										>
											<Icon name="play_arrow" class="w-3.5 h-3.5" />
											<span>{item.duration ?? 'MP4'}</span>
										</span>
									</span>
								{:else}
									<div
										class="w-full h-full flex flex-col items-center justify-center gap-1.5 px-3 text-center {item.outcome === 'failure'
											? 'bg-gradient-to-br from-[#1c1012] to-[#0b0d0e]'
											: 'bg-gradient-to-br from-[#0e1b14] to-[#090c0b]'}"
									>
										<span
											class="inline-flex items-center justify-center w-9 h-9 rounded-full border {item.outcome === 'failure'
												? 'border-error/45 bg-error-container/25 text-error'
												: 'border-primary/45 bg-primary/15 text-primary'}"
										>
											<Icon name="play_arrow" class="w-4 h-4" />
										</span>
										<span class="font-mono-sm text-[10px] uppercase tracking-wider text-on-surface-variant">
											MP4 · {item.duration ?? 'Demo'}
										</span>
									</div>
								{/if}

								{#if isActive}
									<span
										class="absolute top-2 left-2 px-2 py-0.5 rounded bg-primary-container text-on-primary-container font-mono-sm text-[10px] font-bold uppercase tracking-wider"
									>
										Active
									</span>
								{/if}
								<span
									class="absolute top-2 right-2 px-1.5 py-0.5 rounded bg-black/75 border border-outline-variant/50 font-mono-sm text-[10px] text-on-surface tabular-nums"
								>
									{String(idx + 1).padStart(2, '0')}
								</span>
							</div>

							<div class="p-3 flex-1 flex flex-col justify-between gap-1.5">
								<span
									class="font-mono-sm text-[10px] uppercase tracking-wider font-semibold {item.outcome === 'failure'
										? 'text-error'
										: 'text-primary'}"
								>
									{item.tag}
								</span>
								<div class="font-headline-sm text-body-sm font-medium text-on-surface line-clamp-2">
									{item.shortTitle}
								</div>
							</div>
						</button>
					</div>
				{/each}
			</div>
		</div>
	</div>
</section>

<style>
	.visually-hidden {
		position: absolute;
		clip-path: inset(50%);
		overflow: hidden;
		width: 1px;
		height: 1px;
		margin: -1px;
		padding: 0;
		border: 0;
		white-space: nowrap;
	}

	.gallery-carousel-track {
		display: flex;
		gap: 0.875rem;
		overflow-x: auto;
		scroll-snap-type: x mandatory;
		overscroll-behavior-x: contain;
		touch-action: manipulation;
	}

	@media (prefers-reduced-motion: no-preference) {
		.gallery-carousel-track {
			scroll-behavior: smooth;
		}
	}

	.gallery-slide {
		flex: 0 0 76%;
		scroll-snap-align: start;
	}

	@media (min-width: 640px) {
		.gallery-slide {
			flex: 0 0 44%;
		}
	}

	@media (min-width: 1024px) {
		.gallery-slide {
			flex: 0 0 calc((100% - (3 * 0.875rem)) / 4);
		}
	}
</style>
