<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import {
		DEMO_CHAPTERS,
		DEMO_YOUTUBE_ID,
		DEMO_YOUTUBE_URL,
		type DemoChapter
	} from '#lib/data/landing.js';

	let activeChapter = $state<DemoChapter>(DEMO_CHAPTERS[0]);
	let hasInteracted = $state(false);
	let isPlaying = $state(false);
	let playerFrame: HTMLIFrameElement | undefined = $state();
	let playerContainer: HTMLDivElement | undefined = $state();

	let embedUrl = $derived(
		`https://www.youtube-nocookie.com/embed/${DEMO_YOUTUBE_ID}?start=${activeChapter.seconds}&rel=0&modestbranding=1&enablejsapi=1${hasInteracted ? '&autoplay=1' : ''}`
	);

	let directTimestampUrl = $derived(
		activeChapter.seconds > 0
			? `${DEMO_YOUTUBE_URL}?t=${activeChapter.seconds}`
			: DEMO_YOUTUBE_URL
	);

	function selectChapter(chapter: DemoChapter) {
		activeChapter = chapter;
		hasInteracted = true;
	}

	function registerYouTubeListener() {
		if (!playerFrame?.contentWindow) return;
		playerFrame.contentWindow.postMessage(
			JSON.stringify({ event: 'listening', id: 'humbled-demo-player' }),
			'*'
		);
	}

	function toggleFullscreen() {
		if (!playerContainer) return;
		if (document.fullscreenElement) {
			document.exitFullscreen().catch(() => {});
		} else {
			playerContainer.requestFullscreen?.().catch(() => {});
		}
	}

	$effect(() => {
		if (typeof window === 'undefined') return;
		function handleMessage(event: MessageEvent) {
			if (
				event.origin !== 'https://www.youtube-nocookie.com' &&
				event.origin !== 'https://www.youtube.com'
			) {
				return;
			}
			try {
				const data = typeof event.data === 'string' ? JSON.parse(event.data) : event.data;
				const state = data?.info?.playerState;
				if (state === 1) {
					isPlaying = true;
				} else if (state === 2 || state === 0) {
					isPlaying = false;
				}
			} catch {
				// Ignore non-JSON postMessage payloads
			}
		}
		window.addEventListener('message', handleMessage);
		return () => window.removeEventListener('message', handleMessage);
	});
</script>

<section id="demo" class="w-full bg-obsidian-canvas py-space-xl lg:py-20 border-b border-hairline-border">
	<div class="max-w-7xl mx-auto px-margin lg:px-8 flex flex-col gap-6">
		<!-- Section Header -->
		<div class="flex flex-col lg:flex-row lg:items-end justify-between gap-4">
			<div class="space-y-2 max-w-3xl">
				<span class="font-mono text-mono-sm text-silicon-teal font-semibold uppercase tracking-wider">
					01 · 9-MINUTE FULL HACKATHON DEMO
				</span>
				<h2 class="font-headline-lg text-[28px] leading-[34px] lg:text-headline-lg text-light-ink font-bold tracking-tight">
					See Stock OpenSSH Authenticate Through Open Silicon
				</h2>
				<p class="font-body-md text-body-md text-slate-body">
					Jump directly to any chapter in our end-to-end hardware walkthrough—from live <code class="font-mono text-silicon-teal">ssh humbled</code> cold open to Dual-SoC UART2 hardware, 1P* math, and why Baochip-1x makes this possible.
				</p>
			</div>

			<div class="flex flex-wrap items-center gap-2 shrink-0">
				<a
					href={directTimestampUrl}
					target="_blank"
					rel="noopener noreferrer"
					class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-sm border border-hairline-border bg-carbon-card hover:bg-carbon-elevated hover:border-silicon-teal/50 text-light-ink font-mono text-mono-sm transition-colors"
				>
					<span>Open at {activeChapter.timestamp} on YouTube</span>
					<Icon name="open_in_new" class="w-3.5 h-3.5 text-silicon-teal" />
				</a>
				<a
					href="#gallery"
					class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-sm border border-signal-gold-dim bg-signal-gold-tint hover:bg-signal-gold/15 text-signal-gold font-mono text-mono-sm font-semibold transition-colors"
				>
					<Icon name="videocam" class="w-3.5 h-3.5" />
					<span>18 Local E2E Clips</span>
				</a>
			</div>
		</div>

		<!-- Widescreen Player + Synchronized Chapter Transcript Card -->
		<div class="grid grid-cols-1 lg:grid-cols-12 gap-5 items-stretch">
			<!-- 16:9 Cinema YouTube Embed (expands to 12 cols on play, shrinks back to 8 cols on pause) -->
			<div
				bind:this={playerContainer}
				class="{isPlaying ? 'lg:col-span-12' : 'lg:col-span-8'} relative rounded-lg overflow-hidden border border-silicon-teal/40 bg-carbon-card blueprint-grid shadow-2xl transition-all duration-300"
			>
				<div class="aspect-video w-full bg-black">
					{#key `${activeChapter.id}-${hasInteracted}`}
						<iframe
							bind:this={playerFrame}
							onload={registerYouTubeListener}
							src={embedUrl}
							title="Humbled v2 — 9-Minute Hardware Enclave &amp; Live SSH Demo"
							class="w-full h-full border-0"
							allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share; fullscreen"
							allowfullscreen
							loading="lazy"
						></iframe>
					{/key}
				</div>
				<div class="px-4 py-2.5 bg-carbon-elevated border-t border-hairline-border flex flex-wrap items-center justify-between gap-2 font-mono text-[11px]">
					<span class="text-slate-body">
						CHAPTER <span class="text-silicon-teal font-semibold">{activeChapter.timestamp}</span> — {activeChapter.label}
					</span>
					<div class="flex items-center gap-3">
						<span class="text-signal-gold tabular-nums">
							{isPlaying ? 'THEATER MODE · PLAYING' : 'TOTAL RUNTIME 08:58'}
						</span>
						<button
							type="button"
							onclick={toggleFullscreen}
							class="px-2 py-0.5 rounded-xs border border-hairline-border bg-obsidian-canvas text-slate-body hover:text-silicon-teal hover:border-silicon-teal/40 cursor-pointer transition-colors"
						>
							Fullscreen ⛶
						</button>
					</div>
				</div>
			</div>

			<!-- Synchronized Chapter Narrative & Quote Card (4 Cols, below when in theater mode) -->
			<div class="{isPlaying ? 'lg:col-span-12' : 'lg:col-span-4'} bg-carbon-card border border-hairline-border rounded-lg p-5 flex flex-col justify-between gap-4">
				<div class="space-y-3">
					<div class="flex items-center justify-between gap-2 pb-2.5 border-b border-hairline-border">
						<span
							class="px-2 py-0.5 rounded-xs font-mono text-[10px] font-semibold uppercase {activeChapter.tone === 'orange'
								? 'bg-alert-orange-tint text-alert-orange border border-alert-orange-dim'
								: activeChapter.tone === 'gold'
									? 'bg-signal-gold-tint text-signal-gold border border-signal-gold-dim'
									: 'bg-silicon-teal-tint text-silicon-teal border border-silicon-teal-dim'}"
						>
							{activeChapter.tag}
						</span>
						<span class="font-mono text-mono-sm text-slate-muted tabular-nums">
							@{activeChapter.timestamp}
						</span>
					</div>

					<h3 class="font-headline-sm text-headline-md text-light-ink font-semibold leading-snug">
						{activeChapter.label}
					</h3>

					<p class="font-body-md text-body-md text-slate-body leading-relaxed">
						{activeChapter.summary}
					</p>

					<blockquote class="p-3 rounded-sm bg-obsidian-canvas border-l-2 border-silicon-teal font-mono text-[12px] text-slate-body italic leading-relaxed">
						{activeChapter.quote}
					</blockquote>
				</div>

				<div class="pt-3 border-t border-hairline-border flex items-center justify-between text-[11px] font-mono text-slate-muted">
					<span>Synced from hackathon-demo.srt</span>
					<button
						type="button"
						onclick={() => {
							const idx = DEMO_CHAPTERS.findIndex((c) => c.id === activeChapter.id);
							const next = DEMO_CHAPTERS[(idx + 1) % DEMO_CHAPTERS.length];
							selectChapter(next);
						}}
						class="text-silicon-teal hover:underline font-semibold cursor-pointer"
					>
						Next Chapter →
					</button>
				</div>
			</div>
		</div>

		<!-- 9 Clickable Timestamp Chapter Jump Chips -->
		<div class="flex flex-wrap items-center gap-2" role="tablist" aria-label="Video timestamp chapters">
			{#each DEMO_CHAPTERS as chapter (chapter.id)}
				{@const selected = activeChapter.id === chapter.id}
				{@const activeStyle =
					chapter.tone === 'orange'
						? 'bg-alert-orange-tint text-alert-orange border-alert-orange font-semibold'
						: chapter.tone === 'gold'
							? 'bg-signal-gold-tint text-signal-gold border-signal-gold font-semibold'
							: 'bg-silicon-teal-tint text-silicon-teal border-silicon-teal font-semibold'}
				<button
					type="button"
					role="tab"
					aria-selected={selected}
					onclick={() => selectChapter(chapter)}
					class="inline-flex items-center gap-1.5 font-mono text-[12px] px-3 py-1.5 rounded-sm border transition-all cursor-pointer tabular-nums {selected
						? activeStyle
						: 'bg-carbon-card text-slate-body border-hairline-border hover:text-light-ink hover:border-slate-muted/60'}"
				>
					<span class={selected ? '' : 'text-slate-muted'}>{chapter.timestamp}</span>
					<span>{chapter.label}</span>
				</button>
			{/each}
		</div>
	</div>
</section>
