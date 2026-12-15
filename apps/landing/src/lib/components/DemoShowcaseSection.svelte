<script lang="ts">
	interface DemoSlide {
		id: string;
		label: string;
		badge: string;
		title: string;
		description: string;
		src: string;
		vtt?: string;
		outcome: 'success' | 'failure';
	}

	const slides: DemoSlide[] = [
		{
			id: 'e2e-usb-hid',
			label: '01 · E2E Silicon USB-HID SSH',
			badge: 'Hardware E2E (78s)',
			title: 'Real Baochip Silicon (USB HID) + `ssh humbled` E2E',
			description:
				'Full end-to-end run: `humbled start` attaches physical Baochip Dabao over USB HID (`bao1x, xous-hid`), exports `~/.ssh/humbled.pub`, and authorizes `ssh humbled` via `1P*`.',
			src: '/videos/humbled-ssh-e2e-usb-hid.mp4',
			outcome: 'success'
		},
		{
			id: 'e2e-terminal',
			label: '02 · E2E Terminal Login',
			badge: 'SSH Login E2E (72s)',
			title: 'Stock OpenSSH Login (`ssh humbled`) to Remote Host',
			description:
				'Split-pane terminal recording showing `humbled-agent` bridging stock OpenSSH over `/tmp/humbled-ssh-agent.sock` into an authenticated remote shell.',
			src: '/videos/humbled-ssh-e2e-terminal.mp4',
			outcome: 'success'
		},
		{
			id: 'e2e-failure-1',
			label: '03 · E2E Wrong Guess #1',
			badge: 'Fail-Closed (144s)',
			title: 'Wrong 1P* Guess — Fail-Closed & Round Escalation',
			description:
				'Intentional wrong direction in `1P*Auth.app` (16-hue grid, zero on-screen legend). Enclave rejects signing (`Permission denied (publickey)`) and escalates future rounds.',
			src: '/videos/humbled-ssh-e2e-failure-1.mp4',
			outcome: 'failure'
		},
		{
			id: 'e2e-failure-2',
			label: '04 · E2E Wrong Guess #2',
			badge: 'Fail-Closed (127s)',
			title: 'Second Failed 1P* Attempt — Exponential Escalation',
			description:
				'Subsequent failed SSH attempt demonstrating persistent escalation (`2^f - 1` extra rounds) and fail-closed OpenSSH rejection.',
			src: '/videos/humbled-ssh-e2e-failure-2.mp4',
			outcome: 'failure'
		},
		{
			id: 'e2e-timeout',
			label: '05 · E2E Timeout',
			badge: 'Timeout (190s)',
			title: 'Challenge Window Expiration (`163s`) — Fail-Closed',
			description:
				'Letting an active `1P*` challenge window expire cleanly denies signing (`Permission denied (publickey)`) and triggers timeout escalation.',
			src: '/videos/humbled-ssh-e2e-timeout.mp4',
			outcome: 'failure'
		},
		{
			id: 'onboarding-auth',
			label: '06 · Onboarding + Auth',
			badge: 'Onboarding (42s)',
			title: '1P* Onboarding, HB03 Sealing & Live SSH Auth',
			description:
				'Pick 4 colors, map your private U/D/L/R legend once, mint & seal your hardware Ed25519 key (HB03 KEK), and authorize `ssh humbled` without ever typing your passphrase again.',
			src: '/videos/humbled-onboarding-auth-demo.mp4',
			vtt: '/videos/humbled-onboarding-auth-demo.vtt',
			outcome: 'success'
		},
		{
			id: 'auth-1',
			label: '07 · 1P* Auth (Flavour 1)',
			badge: 'Auth UI (27s)',
			title: '1P* Visual Challenge — Multi-Hue Grid',
			description:
				'Zero on-screen legend, 16-hue uniform tile distribution, and monochrome U/D/L/R/S keypad. Each round rotates entropy from Baochip hardware TRNG.',
			src: '/videos/1p-star-auth-1.mp4',
			outcome: 'success'
		},
		{
			id: 'auth-2',
			label: '08 · 1P* Auth (Flavour 2)',
			badge: 'Auth UI (22s)',
			title: '1P* Visual Challenge — Alternate Layout',
			description:
				'Same zero-knowledge 1P* verification flow with an alternate visual layout — wrong guesses fail closed and escalate rounds exponentially.',
			src: '/videos/1p-star-auth-2.mp4',
			outcome: 'success'
		}
	];

	let activeIndex = $state(0);
	let terminalTab = $state<'success' | 'failure'>('success');

	const activeSlide = $derived(slides[activeIndex]);

	function selectSlide(idx: number) {
		activeIndex = idx;
		terminalTab = slides[idx].outcome;
	}

	function prevSlide() {
		selectSlide((activeIndex - 1 + slides.length) % slides.length);
	}

	function nextSlide() {
		selectSlide((activeIndex + 1) % slides.length);
	}

	function randomSlide() {
		if (slides.length <= 1) return;
		let next = activeIndex;
		while (next === activeIndex) {
			next = Math.floor(Math.random() * slides.length);
		}
		selectSlide(next);
	}
</script>

<section id="demo" class="w-full py-20 px-4 sm:px-6 lg:px-8 border-t border-outline-variant/40 bg-surface-container-lowest">
	<div class="max-w-6xl mx-auto space-y-10">
		<!-- Section Header -->
		<div class="flex flex-col md:flex-row md:items-end justify-between gap-4">
			<div class="space-y-2 max-w-2xl">
				<span class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-primary/10 border border-primary/30 text-primary font-mono text-xs font-semibold uppercase tracking-wider">
					Live E2E Recordings
				</span>
				<h2 class="text-3xl sm:text-4xl font-bold tracking-tight text-on-surface">
					See Real `1P*` Onboarding, SSH Auth &amp; Fail-Closed Rejections
				</h2>
				<p class="text-sm sm:text-base text-on-surface-variant">
					Unedited screen recordings of real Baochip silicon (`USB HID`), stock OpenSSH (`ssh humbled`), and `apps/web2` — including wrong guesses and timeouts.
				</p>
			</div>

			<!-- Carousel Controls -->
			<div class="flex items-center gap-2">
				<button
					type="button"
					onclick={randomSlide}
					aria-label="Play random demo video"
					class="px-3 py-2 rounded-lg border border-primary/40 bg-primary/10 hover:bg-primary/20 text-xs font-mono font-semibold text-primary cursor-pointer transition-colors"
				>
					Shuffle
				</button>
				<button
					type="button"
					onclick={prevSlide}
					aria-label="Previous demo video"
					class="px-3 py-2 rounded-lg border border-outline-variant/60 bg-surface-container hover:border-primary/50 text-xs font-mono text-on-surface cursor-pointer transition-colors"
				>
					← Prev
				</button>
				<span class="px-2.5 py-1.5 font-mono text-xs text-on-surface-variant tabular-nums">
					{activeIndex + 1} / {slides.length}
				</span>
				<button
					type="button"
					onclick={nextSlide}
					aria-label="Next demo video"
					class="px-3 py-2 rounded-lg border border-outline-variant/60 bg-surface-container hover:border-primary/50 text-xs font-mono text-on-surface cursor-pointer transition-colors"
				>
					Next →
				</button>
			</div>
		</div>

		<!-- Slide Selector Pills -->
		<div class="flex flex-wrap gap-2">
			{#each slides as slide, idx (slide.id)}
				<button
					type="button"
					onclick={() => selectSlide(idx)}
					class="px-3 py-1.5 rounded-xl border font-mono text-xs transition-all cursor-pointer {idx === activeIndex
						? 'border-primary bg-primary/15 text-primary font-semibold'
						: 'border-outline-variant/60 bg-surface-container text-on-surface-variant hover:border-primary/40 hover:text-on-surface'}"
				>
					{slide.label}
				</button>
			{/each}
		</div>

		<!-- Main Grid: Video Carousel + Authentic Terminal -->
		<div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
			<!-- Video Player (7 cols) -->
			<div class="lg:col-span-7 rounded-2xl border border-outline-variant/70 bg-surface-container overflow-hidden shadow-xl">
				<div class="flex items-center justify-between px-4 py-3 border-b border-outline-variant/50 bg-surface-container-low">
					<div class="flex items-center gap-2 min-w-0">
						<span class="h-2.5 w-2.5 rounded-full {activeSlide.outcome === 'failure' ? 'bg-red-500' : 'bg-primary'}"></span>
						<span class="font-mono text-xs font-semibold text-on-surface truncate">
							{activeSlide.title}
						</span>
					</div>
					<span class="px-2 py-0.5 rounded-full border font-mono text-[10px] font-semibold shrink-0 {activeSlide.outcome === 'failure'
						? 'bg-red-500/10 border-red-500/30 text-red-400'
						: 'bg-primary/15 border-primary/30 text-primary'}">
						{activeSlide.badge}
					</span>
				</div>

				{#key activeSlide.src}
					<video
						class="w-full aspect-[16/10] bg-black object-contain"
						controls
						playsinline
						preload="metadata"
					>
						<source src={activeSlide.src} type="video/mp4" />
						{#if activeSlide.vtt}
							<track kind="subtitles" src={activeSlide.vtt} srclang="en" label="English" default />
						{/if}
					</video>
				{/key}

				<div class="px-4 py-3 border-t border-outline-variant/50 bg-surface-container-low text-xs text-on-surface-variant leading-relaxed">
					{activeSlide.description}
				</div>
			</div>

			<!-- Sanitized Terminal Output (5 cols) -->
			<div class="lg:col-span-5 rounded-2xl border border-outline-variant/70 bg-[#0B0F17] text-slate-200 overflow-hidden shadow-xl">
				<div class="flex items-center justify-between px-4 py-3 border-b border-slate-800 bg-[#0F1521]">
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
							class="px-2 py-1 rounded-md font-mono text-[10px] cursor-pointer transition-colors {terminalTab === 'success'
								? 'bg-emerald-500/20 text-emerald-300 font-semibold'
								: 'text-slate-400 hover:text-slate-200'}"
						>
							Authorized
						</button>
						<button
							type="button"
							onclick={() => (terminalTab = 'failure')}
							class="px-2 py-1 rounded-md font-mono text-[10px] cursor-pointer transition-colors {terminalTab === 'failure'
								? 'bg-red-500/20 text-red-300 font-semibold'
								: 'text-slate-400 hover:text-slate-200'}"
						>
							Fail-Closed
						</button>
					</div>
				</div>

				<div class="p-4 font-mono text-xs leading-relaxed overflow-x-auto min-h-[260px]">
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
					Stock OpenSSH (`ssh`) talks to `humbled-agent` via `IdentityAgent`. Wrong `1P*` guesses or timeouts reject fail-closed with exit code `255`.
				</div>
			</div>
		</div>
	</div>
</section>
