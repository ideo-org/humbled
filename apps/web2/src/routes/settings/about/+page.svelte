<script lang="ts">
	import MotivationDoc from '$root/MOTIVATION.md';
	import OnePStarSpecDoc from '$root/docs/protocols/1p-star-protocol.md';
	import HumbledMark from '#lib/components/HumbledMark.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import SettingsFrame from '#lib/components/SettingsFrame.svelte';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';

	let activePaper = $state<'1p-star-paper' | '1p-star' | '1p'>('1p-star-paper');

	const ZENODO_DOI_URL = 'https://doi.org/10.5281/zenodo.25626200';
	const ONEP_ZENODO_DOI_URL = 'https://doi.org/10.5281/zenodo.25687619';
	const GITHUB_ARCHIVE_URL = 'https://github.com/ideo-org/humbled/tree/main/docs/protocols/1p-star-paper';

	/**
	 * Version hierarchy in About.app:
	 *
	 * 1. "Console App" — Web frontend version (Vite build-time git-describe)
	 * 2. "Signer Backend" — Signer service version:
	 *    - USB-C: Host-side signer (git-describe via SIGNER_VERSION)
	 *    - BLE: ESP32 bridge firmware (git-describe via PlatformIO)
	 *    - Simulator: Host-side signer (git-describe)
	 * 3. "Enclave Target" — Hardware target identifier (WASM Sim / Baochip-1x)
	 *
	 * Note: The Xous firmware version on Baochip is NOT reported (requires xous-core changes
	 * to add `signer_version=` to HUMBLED_INFO: response). The host signer version is shown
	 * instead since that's the service handling requests.
	 */
	const APP_VERSION = __APP_VERSION__;
</script>

<svelte:head>
	<title>Humbled — About Humbled, Motivation &amp; 1P* Research Paper</title>
</svelte:head>

<SettingsFrame title="About.app" subtitle="Motivation & 1P* Research Paper">
	<div class="space-y-6">
		<!-- About This Enclave (macOS "About This Mac" Card) -->
		<section class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl die-pattern">
			<div class="flex flex-col md:flex-row md:items-center justify-between gap-6">
				<div class="flex items-start gap-4">
					<div class="h-14 w-14 rounded-2xl bg-primary/12 border border-primary/45 text-primary p-3 flex items-center justify-center shrink-0 shadow-[0_0_24px_rgba(34,229,139,0.16)]">
						<HumbledMark variant="mark" class="h-full w-full" />
					</div>
					<div class="space-y-1.5">
						<div class="flex flex-wrap items-center gap-2.5 text-on-surface">
							<HumbledMark variant="wordmark" class="h-5 w-auto" />
							<span class="px-2 py-0.5 rounded-full text-[10px] font-mono border border-primary/40 bg-primary/10 text-primary whitespace-nowrap shrink-0">
								1P* Protocol
							</span>
						</div>
						<p class="text-xs sm:text-sm text-on-surface-variant">
							Hardware-Enforced SSH Authentication &amp; Zero-Knowledge Visual Authorization.
						</p>
						<p class="text-[11px] font-mono text-primary">
							Make stealing a key from a developer's laptop stop being enough.
						</p>
					</div>
				</div>

				<div class="flex flex-wrap items-center gap-2 shrink-0">
					<button
						type="button"
						onclick={() => desktopStore.openStory()}
						class="px-3.5 py-2 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold cursor-pointer transition-colors whitespace-nowrap"
					>
						Replay Story Intro →
					</button>
					<a
						href="/docs/1p-star-protocol.pdf"
						target="_blank"
						rel="noopener noreferrer"
						class="px-3.5 py-2 rounded-xl border border-primary/50 bg-primary/10 hover:bg-primary/20 text-primary font-mono text-xs font-semibold flex items-center gap-1.5 transition-colors whitespace-nowrap"
					>
						<span>1P* Paper PDF</span>
						<Icon name="open_in_new" class="w-3.5 h-3.5" />
					</a>
					<a
						href={ZENODO_DOI_URL}
						target="_blank"
						rel="noopener noreferrer"
						class="px-3.5 py-2 rounded-xl border border-outline-variant/70 bg-surface-container hover:border-primary/50 text-on-surface font-mono text-xs flex items-center gap-1.5 transition-colors whitespace-nowrap"
					>
						<span>Zenodo DOI</span>
						<Icon name="open_in_new" class="w-3.5 h-3.5 text-primary" />
					</a>
				</div>
			</div>

			<!-- System Spec Rows -->
			<div class="mt-6 grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-6 gap-3 font-mono text-xs">
				<div class="p-3 rounded-xl bg-surface-container-lowest/90 border border-outline-variant/50 space-y-1">
					<span class="text-[10px] uppercase text-on-surface-variant">Console App</span>
					<div class="text-on-surface font-semibold">{APP_VERSION}</div>
				</div>
				<div class="p-3 rounded-xl bg-surface-container-lowest/90 border border-outline-variant/50 space-y-1">
					<span class="text-[10px] uppercase text-on-surface-variant">Signer Backend</span>
					<div class="text-on-surface font-semibold truncate" title={deviceStore.firmwareVersion || 'Offline'}>
						{deviceStore.firmwareVersion || 'Offline'}
					</div>
				</div>
				<div class="p-3 rounded-xl bg-surface-container-lowest/90 border border-outline-variant/50 space-y-1">
					<span class="text-[10px] uppercase text-on-surface-variant">Enclave Target</span>
					<div class="text-on-surface font-semibold">{deviceStore.isSimulated ? 'WASM Sim' : 'Baochip-1x'}</div>
				</div>
				<div class="p-3 rounded-xl bg-surface-container-lowest/90 border border-outline-variant/50 space-y-1">
					<span class="text-[10px] uppercase text-on-surface-variant">Active Transport</span>
					<div class="text-primary font-semibold break-words">
						{deviceStore.isConnected ? (deviceStore.deviceName || deviceStore.transportBadge) : 'No Chip Paired'}
					</div>
				</div>
				<div class="p-3 rounded-xl bg-surface-container-lowest/90 border border-outline-variant/50 space-y-1">
					<span class="text-[10px] uppercase text-on-surface-variant">SSH Identity</span>
					<div class="text-on-surface truncate">
						{deviceStore.shortFingerprint || 'ssh-ed25519'}
					</div>
				</div>
				<div class="p-3 rounded-xl bg-surface-container-lowest/90 border border-outline-variant/50 space-y-1">
					<span class="text-[10px] uppercase text-on-surface-variant">License &amp; Audit</span>
					<div class="text-on-surface">Open Source · Open HW</div>
				</div>
			</div>
		</section>

		<!-- Why Humbled Exists (MOTIVATION.md via $root + mdsvex) -->
		<section id="motivation" class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl space-y-4 scroll-mt-16">
			<div class="flex items-center justify-between gap-2 border-b border-outline-variant/40 pb-3">
				<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
					$root/MOTIVATION.md · Rendered via MDsveX
				</span>
			</div>
			<article class="prose prose-sm max-w-none text-on-surface-variant prose-headings:text-on-surface prose-strong:text-on-surface prose-code:text-primary prose-a:text-primary prose-blockquote:border-primary/50 prose-blockquote:text-on-surface">
				<MotivationDoc />
			</article>
		</section>

		<!-- 1P* Research Paper & History -->
		<section id="whitepapers" class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl space-y-5 scroll-mt-16">
			<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-outline-variant/40 pb-4">
				<div class="space-y-1">
					<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
						Protocol Research &amp; Proofs
					</span>
					<h2 class="text-xl font-bold text-on-surface">
						1P* Research Paper &amp; Specification
					</h2>
				</div>

				<div class="inline-flex flex-wrap rounded-xl border border-outline-variant/70 bg-surface-container-lowest p-1 font-mono text-xs shrink-0" role="tablist" aria-label="Whitepaper selection">
					<button
						type="button"
						role="tab"
						aria-selected={activePaper === '1p-star-paper'}
						onclick={() => (activePaper = '1p-star-paper')}
						class="px-3 py-1.5 rounded-lg transition-colors cursor-pointer {activePaper === '1p-star-paper'
							? 'bg-primary/15 text-primary font-semibold'
							: 'text-on-surface-variant hover:text-on-surface'}"
					>
						1P* Paper (Zenodo)
					</button>
					<button
						type="button"
						role="tab"
						aria-selected={activePaper === '1p-star'}
						onclick={() => (activePaper = '1p-star')}
						class="px-3 py-1.5 rounded-lg transition-colors cursor-pointer {activePaper === '1p-star'
							? 'bg-primary/15 text-primary font-semibold'
							: 'text-on-surface-variant hover:text-on-surface'}"
					>
						1P* Spec
					</button>
					<button
						type="button"
						role="tab"
						aria-selected={activePaper === '1p'}
						onclick={() => (activePaper = '1p')}
						class="px-3 py-1.5 rounded-lg transition-colors cursor-pointer {activePaper === '1p'
							? 'bg-primary/15 text-primary font-semibold'
							: 'text-on-surface-variant hover:text-on-surface'}"
					>
						1P Origin (2025)
					</button>
				</div>
			</div>

			{#if activePaper === '1p-star-paper'}
				<div class="space-y-4">
					<div class="p-4 rounded-xl bg-surface-container-lowest border border-primary/40 flex flex-col lg:flex-row lg:items-center justify-between gap-4">
						<div class="space-y-1">
							<div class="flex flex-wrap items-center gap-2">
								<span class="px-2 py-0.5 rounded-full text-[10px] font-mono bg-primary/15 text-primary border border-primary/40 font-semibold">
									DOI 10.5281/zenodo.25626200
								</span>
								<span class="text-[11px] font-mono text-on-surface-variant">CC BY 4.0 · v1.0</span>
							</div>
							<div class="text-sm sm:text-base font-bold text-on-surface">
								1P*: Visual Challenge-Response Leakage Analysis, Retry-Escalating Protocol Specification, and a Hardware Feasibility Study
							</div>
							<div class="text-xs font-mono text-on-surface-variant">
								Hiro A.H (ORCID 0009-0005-7786-9542) · December 25, 2026 · 46 Pages (PDF)
							</div>
						</div>
						<div class="flex flex-wrap items-center gap-2 shrink-0">
							<a
								href="/docs/1p-star-protocol.pdf"
								target="_blank"
								rel="noopener noreferrer"
								class="px-4 py-2 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold flex items-center gap-1.5 transition-colors"
							>
								<span>Open 46-Page PDF</span>
								<Icon name="open_in_new" class="w-3.5 h-3.5" />
							</a>
							<a
								href={ZENODO_DOI_URL}
								target="_blank"
								rel="noopener noreferrer"
								class="px-3.5 py-2 rounded-xl border border-outline-variant/70 bg-surface-container hover:border-primary/50 text-on-surface font-mono text-xs flex items-center gap-1.5 transition-colors"
							>
								<span>Zenodo Record</span>
								<Icon name="open_in_new" class="w-3.5 h-3.5 text-primary" />
							</a>
							<a
								href={GITHUB_ARCHIVE_URL}
								target="_blank"
								rel="noopener noreferrer"
								class="px-3.5 py-2 rounded-xl border border-outline-variant/70 bg-surface-container hover:border-primary/50 text-on-surface font-mono text-xs flex items-center gap-1.5 transition-colors"
							>
								<span>LaTeX &amp; Proofs</span>
								<Icon name="open_in_new" class="w-3.5 h-3.5 text-primary" />
							</a>
						</div>
					</div>

					<div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-xs leading-relaxed text-on-surface-variant">
						<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-2">
							<div class="font-mono text-[11px] font-bold text-on-surface">Leakage &amp; Baochip-1x Feasibility Analysis</div>
							<p>
								Proves single-channel independence under independent challenge boards, derives exact dual-channel prefix mutual information for a hidden legend, specifies retry escalation with <code class="font-mono text-primary">Path B</code> anti-rollback profiles, and maps the design onto Baochip-1x primitives.
							</p>
						</div>
						<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-2">
							<div class="font-mono text-[11px] font-bold text-on-surface">Reproducible FSM &amp; Math Proofs</div>
							<p>
								Accompanied by standalone Python 3 verification scripts (<code class="font-mono text-primary">verify_1p_star_fsm.py</code> bounded BFS model checker Suites A–F and <code class="font-mono text-primary">reproduce_1p_star_math.py</code>) plus SHA-256 checksums.
							</p>
						</div>
					</div>
				</div>
			{:else if activePaper === '1p-star'}
				<article class="prose prose-sm max-w-none text-on-surface-variant prose-headings:text-on-surface prose-strong:text-on-surface prose-code:text-primary prose-a:text-primary prose-th:text-on-surface prose-td:text-on-surface-variant">
					<OnePStarSpecDoc />
				</article>
			{:else}
				<div class="space-y-4">
					<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/60 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
						<div class="space-y-1">
							<div class="flex flex-wrap items-center gap-2">
								<span class="px-2 py-0.5 rounded-full text-[10px] font-mono bg-surface-container text-on-surface-variant border border-outline-variant/60 font-semibold">
									DOI 10.5281/zenodo.25687619
								</span>
								<span class="text-[11px] font-mono text-on-surface-variant">Superseded by 1P*</span>
							</div>
							<div class="text-sm font-bold text-on-surface">
								The 1P Protocol: A Quantum-Resistant, Zero-Knowledge, Single-Letter Authentication System
							</div>
							<div class="text-xs font-mono text-on-surface-variant">
								Hiro · September 24, 2025 · 5 Pages (PDF)
							</div>
						</div>
						<div class="flex flex-wrap items-center gap-2 shrink-0">
							<a
								href="/docs/1p-whitepaper.pdf"
								target="_blank"
								rel="noopener noreferrer"
								class="px-4 py-2 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold flex items-center gap-1.5 transition-colors"
							>
								<span>Open Full PDF</span>
								<Icon name="open_in_new" class="w-3.5 h-3.5" />
							</a>
							<a
								href={ONEP_ZENODO_DOI_URL}
								target="_blank"
								rel="noopener noreferrer"
								class="px-3.5 py-2 rounded-xl border border-outline-variant/70 bg-surface-container hover:border-primary/50 text-on-surface font-mono text-xs flex items-center gap-1.5 transition-colors"
							>
								<span>Zenodo Record</span>
								<Icon name="open_in_new" class="w-3.5 h-3.5 text-primary" />
							</a>
						</div>
					</div>

					<div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-xs leading-relaxed text-on-surface-variant">
						<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-2">
							<div class="font-mono text-[11px] font-bold text-on-surface">Inspiration: Rosario-Wang Proof (RWP)</div>
							<p>
								Inspired by RWP's holographic morphism and private language concepts (2023), 1P shifts from a Prover-Verifier model (where secrets are processed client-side) to a <strong class="text-on-surface">Solver-Verifier</strong> model where the secret stays strictly inside the Verifier.
							</p>
						</div>
						<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-2">
							<div class="font-mono text-[11px] font-bold text-on-surface">Zero-Knowledge &amp; Quantum Posture</div>
							<p>
								Unlike PAKE (where both sides share secret knowledge) or device-bound passkeys, 1P uses ephemeral directional proofs (<code class="font-mono text-on-surface">U / D / L / R / S</code>) with zero persistent secret traces on the Solver, mitigating harvest-now-decrypt-later threats.
							</p>
						</div>
					</div>
				</div>
			{/if}
		</section>
	</div>
</SettingsFrame>
