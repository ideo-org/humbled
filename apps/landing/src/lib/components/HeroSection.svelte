<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import { APP_URL, GITHUB_REPO_URL, INSTALL_COMMANDS } from '#lib/data/landing.js';

	const INITIAL_TILES: Array<{ char: string; hue: number }> = [
		{ char: 'A', hue: 0 }, { char: '7', hue: 1 }, { char: 'K', hue: 2 }, { char: '3', hue: 3 },
		{ char: 'M', hue: 4 }, { char: '9', hue: 5 }, { char: 'R', hue: 6 }, { char: '2', hue: 7 },
		{ char: 'X', hue: 8 }, { char: '5', hue: 9 }, { char: 'P', hue: 10 }, { char: '8', hue: 11 },
		{ char: 'T', hue: 12 }, { char: '4', hue: 13 }, { char: 'W', hue: 14 }, { char: '6', hue: 15 },
		{ char: 'B', hue: 15 }, { char: '1', hue: 14 }, { char: 'N', hue: 13 }, { char: 'Q', hue: 12 },
		{ char: '0', hue: 11 }, { char: 'Z', hue: 10 }, { char: 'C', hue: 9 }, { char: 'E', hue: 8 },
		{ char: 'F', hue: 7 }, { char: 'G', hue: 6 }, { char: 'H', hue: 5 }, { char: 'J', hue: 4 },
		{ char: 'L', hue: 3 }, { char: 'S', hue: 2 }, { char: 'U', hue: 1 }, { char: 'V', hue: 0 },
		{ char: 'Y', hue: 4 }, { char: 'D', hue: 0 }, { char: '3', hue: 9 }, { char: '8', hue: 12 },
		{ char: 'A', hue: 2 }, { char: 'K', hue: 7 }, { char: '5', hue: 14 }, { char: 'M', hue: 11 },
		{ char: '9', hue: 6 }, { char: 'R', hue: 13 }, { char: '2', hue: 1 }, { char: 'X', hue: 10 },
		{ char: 'P', hue: 15 }, { char: 'T', hue: 3 }, { char: '4', hue: 8 }, { char: 'W', hue: 5 },
		{ char: '6', hue: 12 }, { char: 'B', hue: 5 }, { char: '1', hue: 15 }, { char: 'N', hue: 6 },
		{ char: 'Q', hue: 9 }, { char: '7', hue: 0 }, { char: 'Z', hue: 13 }, { char: 'C', hue: 4 },
		{ char: 'E', hue: 10 }, { char: 'F', hue: 14 }, { char: 'G', hue: 8 }, { char: 'H', hue: 2 },
		{ char: 'J', hue: 1 }, { char: 'L', hue: 11 }, { char: 'S', hue: 3 }, { char: 'U', hue: 7 }
	];

	let installOs = $state<'unix' | 'win' | 'agent'>('unix');
	let copiedCli = $state(false);
	let currentRound = $state(1);
	let lastDir = $state<string | null>(null);
	let signedSuccess = $state(false);
	let tiles = $state(INITIAL_TILES);

	let cliCommand = $derived(
		installOs === 'win'
			? INSTALL_COMMANDS.win
			: installOs === 'agent'
				? INSTALL_COMMANDS.agent
				: INSTALL_COMMANDS.unix
	);

	async function copyCliCommand() {
		try {
			await navigator.clipboard.writeText(cliCommand);
			copiedCli = true;
			setTimeout(() => {
				copiedCli = false;
			}, 1600);
		} catch {
			// Clipboard API unavailable
		}
	}

	function scrambleTiles(seed: number) {
		const next = [...tiles];
		let s = seed + 17;
		for (let i = next.length - 1; i > 0; i--) {
			s = (s * 1103515245 + 12345) & 0x7fffffff;
			const j = s % (i + 1);
			const tmp = next[i];
			next[i] = next[j];
			next[j] = tmp;
		}
		tiles = next;
	}

	function advance1PRound(dir: string) {
		lastDir = dir;
		if (signedSuccess) {
			signedSuccess = false;
			currentRound = 1;
		} else if (currentRound >= 3) {
			signedSuccess = true;
		} else {
			currentRound += 1;
		}
		scrambleTiles(currentRound * 31 + dir.charCodeAt(0));
	}
</script>

<section
	id="top"
	class="relative w-full overflow-hidden bg-obsidian-canvas py-space-xl lg:py-20 border-b border-hairline-border"
>
	<!-- Subtle Dual-Accent Atmospheric Glow -->
	<div
		aria-hidden="true"
		class="absolute -top-44 left-1/4 w-[680px] h-[380px] bg-silicon-teal/10 blur-[140px] rounded-full pointer-events-none"
	></div>
	<div
		aria-hidden="true"
		class="absolute -bottom-32 right-1/6 w-[520px] h-[300px] bg-signal-gold/6 blur-[140px] rounded-full pointer-events-none"
	></div>

	<div class="max-w-7xl mx-auto px-margin lg:px-8 relative z-10">
		<div class="grid grid-cols-1 lg:grid-cols-12 gap-space-lg lg:gap-10 items-center">
			<!-- Left Column: Product-First Hero & CLI Bar -->
			<div class="lg:col-span-6 flex flex-col items-start gap-5">
				<div
					role="status"
					class="inline-flex flex-wrap items-center gap-2 px-3 py-1.5 rounded-xs border border-silicon-teal-dim bg-silicon-teal-tint text-silicon-teal font-mono text-[11px] font-semibold uppercase tracking-wider"
				>
					<span class="w-2 h-2 rounded-full bg-silicon-teal animate-pulse" aria-hidden="true"></span>
					<span>LIVE ON BAOCHIP-1X SILICON · ZERO-WRAPPER OPENSSH</span>
				</div>

				<h1
					class="font-headline-xl text-[36px] leading-[42px] sm:text-[50px] sm:leading-[56px] text-light-ink tracking-tight font-bold"
				>
					Your Laptop Can Ask.<br />
					<span
						class="text-transparent bg-clip-text bg-gradient-to-r from-silicon-teal via-primary-fixed to-signal-gold"
					>
						The Chip Decides.
					</span>
				</h1>

				<p class="font-body-lg text-body-lg text-slate-body max-w-xl leading-relaxed">
					Humbled v2 moves Ed25519 SSH signing and the
					<strong class="text-signal-gold font-semibold">1P* zero-legend visual challenge engine</strong>
					into a standalone <strong class="text-light-ink font-semibold">Xous OS enclave</strong> on open
					Baochip-1x RISC-V silicon—over direct USB-C HID (<code class="font-mono text-silicon-teal text-body-sm">0x1D50:0x6197</code>)
					or an untethered <strong class="text-alert-orange font-semibold">Dual-SoC Bluetooth</strong> bridge.
				</p>

				<!-- Primary CTA Cluster -->
				<div class="flex flex-wrap items-center gap-3 w-full sm:w-auto">
					<a
						class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-5 py-3 rounded-sm bg-silicon-teal text-on-primary font-sans text-body-md font-semibold transition-opacity hover:opacity-90 shadow-[0_0_24px_rgba(45,212,191,0.22)] whitespace-nowrap"
						href={APP_URL}
						target="_blank"
						rel="noopener noreferrer"
					>
						<span>Try Live WASM Sandbox</span>
						<Icon name="arrow_forward" class="w-4 h-4" />
					</a>

					<a
						class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-4 py-3 rounded-sm border border-hairline-border bg-carbon-card hover:bg-carbon-elevated hover:border-silicon-teal/50 text-light-ink font-sans text-body-md font-semibold transition-colors whitespace-nowrap"
						href="#demo"
					>
						<Icon name="play_arrow" class="w-4 h-4 text-signal-gold" />
						<span>Watch 9-Min Silicon Demo</span>
					</a>

					<a
						class="w-full sm:w-auto inline-flex items-center justify-center gap-1.5 px-4 py-3 rounded-sm border border-signal-gold-dim bg-signal-gold-tint hover:bg-signal-gold/15 text-signal-gold font-sans text-body-md font-semibold transition-colors whitespace-nowrap"
						href="#request-access"
					>
						<Icon name="bolt" class="w-4 h-4" />
						<span>Early Access</span>
					</a>
				</div>

				<!-- Interactive One-Line CLI & Agent Installer -->
				<div class="w-full max-w-xl bg-carbon-card border border-hairline-border rounded-lg overflow-hidden">
					<div class="flex flex-wrap items-center justify-between gap-2 px-3 py-2 border-b border-hairline-border bg-carbon-elevated">
						<div class="flex items-center gap-1" role="tablist" aria-label="Install target">
							<button
								type="button"
								role="tab"
								aria-selected={installOs === 'unix'}
								onclick={() => (installOs = 'unix')}
								class="px-2.5 py-1 rounded-xs font-mono text-mono-sm cursor-pointer transition-colors {installOs === 'unix'
									? 'bg-silicon-teal-tint text-silicon-teal border border-silicon-teal-dim font-semibold'
									: 'text-slate-muted hover:text-light-ink border border-transparent'}"
							>
								macOS / Linux
							</button>
							<button
								type="button"
								role="tab"
								aria-selected={installOs === 'win'}
								onclick={() => (installOs = 'win')}
								class="px-2.5 py-1 rounded-xs font-mono text-mono-sm cursor-pointer transition-colors {installOs === 'win'
									? 'bg-silicon-teal-tint text-silicon-teal border border-silicon-teal-dim font-semibold'
									: 'text-slate-muted hover:text-light-ink border border-transparent'}"
							>
								Windows
							</button>
							<button
								type="button"
								role="tab"
								aria-selected={installOs === 'agent'}
								onclick={() => (installOs = 'agent')}
								class="px-2.5 py-1 rounded-xs font-mono text-mono-sm cursor-pointer transition-colors {installOs === 'agent'
									? 'bg-signal-gold-tint text-signal-gold border border-signal-gold-dim font-semibold'
									: 'text-slate-muted hover:text-light-ink border border-transparent'}"
							>
								For Agents
							</button>
						</div>
						<a
							href={installOs === 'agent' ? '/llms.txt' : GITHUB_REPO_URL}
							target="_blank"
							rel="noopener noreferrer"
							class="font-mono text-[11px] text-slate-muted hover:text-silicon-teal transition-colors"
						>
							{installOs === 'agent' ? '/llms.txt' : 'humbled-agent'}
						</a>
					</div>

					<div class="flex items-center justify-between gap-2 px-3 py-2.5 bg-obsidian-canvas/80">
						<code class="font-mono text-mono-sm text-light-ink overflow-x-auto whitespace-nowrap">
							{cliCommand}
						</code>
						<button
							type="button"
							onclick={copyCliCommand}
							aria-label="Copy install command"
							class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-xs bg-carbon-elevated border border-hairline-border font-mono text-[11px] text-slate-body hover:text-silicon-teal hover:border-silicon-teal/40 cursor-pointer shrink-0 transition-colors"
						>
							<Icon name={copiedCli ? 'check' : 'content_copy'} class="w-3.5 h-3.5 {copiedCli ? 'text-silicon-teal' : ''}" />
							<span>{copiedCli ? 'Copied' : 'Copy'}</span>
						</button>
					</div>
				</div>
			</div>

			<!-- Right Column: Overlapping Workstation Terminal + Interactive 16-Hue 1P* Challenge -->
			<div class="lg:col-span-6 w-full blueprint-dots p-3 sm:p-5 rounded-xl border border-hairline-border bg-carbon-card/65">
				<div class="relative flex flex-col">
					<!-- 1) Terminal Window (Untrusted Host) -->
					<div class="relative z-10 w-[94%] bg-obsidian-canvas border border-hairline-border rounded-lg p-3.5 sm:p-4 shadow-xl">
						<div class="flex items-center justify-between gap-2 pb-2.5 mb-2.5 border-b border-hairline-border">
							<div class="flex items-center gap-1.5 min-w-0">
								<span class="w-2.5 h-2.5 rounded-full bg-alert-orange shrink-0"></span>
								<span class="w-2.5 h-2.5 rounded-full bg-signal-gold shrink-0"></span>
								<span class="w-2.5 h-2.5 rounded-full bg-silicon-teal shrink-0"></span>
								<span class="font-mono text-[11px] text-slate-muted ml-1.5 truncate">
									zsh — laptop (untrusted host)
								</span>
							</div>
							<span class="font-mono text-[10px] text-silicon-teal bg-silicon-teal-tint border border-silicon-teal-dim px-2 py-0.5 rounded-xs shrink-0">
								0 keys on disk
							</span>
						</div>

						<div class="font-mono text-[12px] leading-relaxed space-y-1 pb-4">
							<p class="text-slate-body">
								<span class="text-silicon-teal">❯</span> <span class="text-light-ink">humbled start</span>
							</p>
							<p class="text-slate-muted text-[11px]">
								[agent] socket /tmp/humbled-ssh-agent.sock · Dabao HID 0x1D50:0x6197
							</p>
							<p class="text-slate-body">
								<span class="text-silicon-teal">❯</span> <span class="text-light-ink">ssh humbled</span>
							</p>
							{#if signedSuccess}
								<p class="text-silicon-teal font-semibold">
									✓ [enclave] 1P* collapsed · Ed25519 signature released · shell active
								</p>
							{:else}
								<p class="text-signal-gold">
									[enclave] 1P* challenge active · tap keypad below to test collapse...
								</p>
							{/if}
						</div>
					</div>

					<!-- 2) Live 1P* 16-Hue Challenge Card (Overlapping below-right) -->
					<div class="relative z-20 -mt-5 ml-auto w-[95%] bg-carbon-card border border-hairline-border rounded-lg p-3.5 sm:p-4 shadow-2xl flex flex-col gap-3">
						<div class="flex flex-wrap items-center justify-between gap-2">
							<span class="font-mono text-[11px] font-semibold {signedSuccess ? 'text-silicon-teal' : 'text-light-ink'}">
								{#if signedSuccess}
									✓ SIGNED SSH PAYLOAD · TAP ANY KEY TO REPLAY
								{:else}
									1P* VISUAL CHALLENGE · ROUND {currentRound} OF 3
								{/if}
							</span>
							<span class="inline-flex items-center bg-signal-gold-tint text-signal-gold border border-signal-gold-dim px-2 py-0.5 rounded-xs font-mono text-[10px] font-semibold">
								LEGEND: STRIPPED BY SILICON
							</span>
						</div>

						<!-- 8x8 Matrix (64 characters, 4 tiles per each of 16 distinct hues) -->
						<div class="grid grid-cols-8 gap-1.5" aria-label="1P* 8x8 Challenge Matrix across 16 uniform hues">
							{#each tiles as tile, idx (`${idx}-${tile.char}-${tile.hue}`)}
								<div
									class="h-{tile.hue} border rounded-xs h-7 sm:h-8 flex items-center justify-center font-mono text-[12px] font-bold select-none transition-transform duration-150"
								>
									{tile.char}
								</div>
							{/each}
						</div>

						<!-- Strictly Monochrome 5-Button Keypad (zero colored direction cues) -->
						<div class="space-y-1.5">
							<div class="grid grid-cols-5 gap-1.5">
								{#each [
									{ dir: 'U', label: '▲ U' },
									{ dir: 'D', label: '▼ D' },
									{ dir: 'L', label: '◀ L' },
									{ dir: 'R', label: '▶ R' },
									{ dir: 'SKIP', label: '✕ SKIP' }
								] as btn (btn.dir)}
									<button
										type="button"
										onclick={() => advance1PRound(btn.dir)}
										class="bg-carbon-elevated border border-hairline-border text-slate-body font-mono text-[11px] py-2 rounded-xs hover:text-light-ink hover:bg-obsidian-canvas hover:border-slate-muted/60 active:scale-[0.98] transition-all cursor-pointer"
									>
										{btn.label}
									</button>
								{/each}
							</div>
							<div class="flex items-center justify-between text-[10px] font-mono text-slate-muted">
								<span>Monochrome keypad leaks zero color mapping</span>
								<span class="text-silicon-teal">
									{lastDir ? `Input: ${lastDir} · scrambled` : '16 hues × 4 tiles'}
								</span>
							</div>
						</div>
					</div>
				</div>
			</div>
		</div>
	</div>
</section>
