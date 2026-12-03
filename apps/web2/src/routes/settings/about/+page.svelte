<script lang="ts">
	import HumbledMark from '#lib/components/HumbledMark.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import SettingsFrame from '#lib/components/SettingsFrame.svelte';
	import { desktopStore } from '#lib/stores/desktop.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';

	let activePaper = $state<'1p-star' | '1p'>('1p-star');

	const comparisonRows = [
		{
			prop: 'Default SSH Keyspace',
			base1p: '5¹ = 5 (single round)',
			star1p: '5³ = 125 min, escalating on fail'
		},
		{
			prop: 'Admin / Config Keyspace',
			base1p: '5¹ = 5 (shared with SSH)',
			star1p: '5⁶ = 15,625 min + admin token gate'
		},
		{
			prop: 'Legend Mapping',
			base1p: 'Static 1:1 (yellow=U, etc.)',
			star1p: 'TRNG-shuffled every round'
		},
		{
			prop: 'Keypad Color Leakage',
			base1p: 'Color-coded direction keys',
			star1p: 'Strictly color-neutral DirectionPad'
		},
		{
			prop: 'CCTV Intersection Attack',
			base1p: 'Recoverable in 2–3 sessions',
			star1p: 'Defeated via rotation + Skip decoys'
		},
		{
			prop: 'Throttle & Lockout',
			base1p: 'Flat 2s, unlimited retries',
			star1p: 'Exponential (2s..60s) + 15m/30m/1h lockout'
		},
		{
			prop: 'Password Support',
			base1p: 'Single char / fixed rounds',
			star1p: '1–64 UTF-8 chars, cyclic + Skip decoys'
		}
	];
</script>

<svelte:head>
	<title>Humbled — About Humbled, Motivation &amp; 1P* Whitepapers</title>
</svelte:head>

<SettingsFrame title="About.app" subtitle="Motivation & 1P* Whitepapers">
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
						href="/docs/1p-whitepaper.pdf"
						target="_blank"
						rel="noopener noreferrer"
						class="px-3.5 py-2 rounded-xl border border-outline-variant/70 bg-surface-container hover:border-primary/50 text-on-surface font-mono text-xs flex items-center gap-1.5 transition-colors whitespace-nowrap"
					>
						<span>1P Paper PDF</span>
						<Icon name="open_in_new" class="w-3.5 h-3.5 text-primary" />
					</a>
				</div>
			</div>

			<!-- System Spec Rows -->
			<div class="mt-6 grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3 font-mono text-xs">
				<div class="p-3 rounded-xl bg-surface-container-lowest/90 border border-outline-variant/50 space-y-1">
					<span class="text-[10px] uppercase text-on-surface-variant">Enclave Target</span>
					<div class="text-on-surface font-semibold">Baochip-1x Dabao</div>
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

		<!-- Why Humbled Exists (MOTIVATION.md) -->
		<section id="motivation" class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl space-y-5 scroll-mt-16">
			<div class="space-y-1 border-b border-outline-variant/40 pb-4">
				<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
					MOTIVATION.md · Why Humbled Exists
				</span>
				<h2 class="text-xl font-bold text-on-surface">
					The laptop is the weakest link in every large breach — and your SSH key lives on it.
				</h2>
			</div>

			<div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-xs leading-relaxed">
				<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-2">
					<div class="font-mono text-[11px] font-bold text-on-surface">CoinDCX · July 2025 (~$44M)</div>
					<p class="text-on-surface-variant">
						Public reporting indicates an engineer's work laptop was compromised after a fake part-time job approach — turning trusted workstation credentials into an entry point.
					</p>
				</div>
				<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-2">
					<div class="font-mono text-[11px] font-bold text-on-surface">Binance · Oct 2026 (~$6.3B)</div>
					<p class="text-on-surface-variant">
						Reported to involve a compromised DevOps engineer's laptop via a fake job interview and ad-hidden software (without claiming leaked wallet keys). Same pattern: a developer's machine.
					</p>
				</div>
			</div>

			<div class="grid grid-cols-1 lg:grid-cols-2 gap-5 text-xs leading-relaxed">
				<div class="space-y-2.5 text-on-surface-variant">
					<h3 class="text-sm font-bold text-on-surface">The Problem &amp; The AI Era</h3>
					<p>
						An SSH private key on disk is only as safe as everything running on that machine — cloned repos, poisoned <code class="font-mono text-on-surface">git pull</code> scripts, and npm/cargo hooks. In the AI era, attackers analyze codebases and move faster than humans can audit, blurring insider vs. external workstation compromise.
					</p>
					<h3 class="text-sm font-bold text-on-surface pt-1">Why Baochip-1x</h3>
					<p>
						Baochip-1x is a mostly-open chip with an MMU, secure storage, and I/O cores running Xous OS — so the security boundary can be inspected rather than taken on faith.
					</p>
				</div>

				<div class="p-4 rounded-xl bg-surface-container border border-outline-variant/60 space-y-2.5">
					<h3 class="text-sm font-bold text-on-surface">Core Boundaries</h3>
					<ul class="space-y-1.5 text-on-surface-variant list-disc pl-4">
						<li><strong class="text-on-surface">Private key stays in silicon:</strong> Signs inside Baochip Dabao, never exported to the host.</li>
						<li><strong class="text-on-surface">Native OpenSSH:</strong> Plugs in as a standard <code class="font-mono text-on-surface">IdentityAgent</code>.</li>
						<li><strong class="text-on-surface">Human-bound approval:</strong> Enforces OWC monotonic anti-rollback, tamper zeroization, and explicit 1P* approval.</li>
						<li><strong class="text-on-surface">Honest threat scope:</strong> A compromised laptop can still <em>ask</em> for a signature; Humbled stops silent background signing and treats the ESP32 BLE bridge as untrusted.</li>
					</ul>
				</div>
			</div>
		</section>

		<!-- 1P & 1P* Whitepapers -->
		<section id="whitepapers" class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 shadow-xl space-y-5 scroll-mt-16">
			<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-outline-variant/40 pb-4">
				<div class="space-y-1">
					<span class="text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
						Protocol Research &amp; Whitepapers
					</span>
					<h2 class="text-xl font-bold text-on-surface">
						From 1P (2025) to Hardened 1P*
					</h2>
				</div>

				<div class="inline-flex rounded-xl border border-outline-variant/70 bg-surface-container-lowest p-1 font-mono text-xs shrink-0" role="tablist" aria-label="Whitepaper selection">
					<button
						type="button"
						role="tab"
						aria-selected={activePaper === '1p-star'}
						onclick={() => (activePaper = '1p-star')}
						class="px-3 py-1.5 rounded-lg transition-colors cursor-pointer {activePaper === '1p-star'
							? 'bg-primary/15 text-primary font-semibold'
							: 'text-on-surface-variant hover:text-on-surface'}"
					>
						1P* Spec (v1.0)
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
						1P Whitepaper (2025)
					</button>
				</div>
			</div>

			{#if activePaper === '1p-star'}
				<div class="space-y-5">
					<p class="text-xs sm:text-sm text-on-surface-variant leading-relaxed">
						<strong class="text-on-surface">1P*</strong> supersedes the original 1P baseline after internal adversarial review (<span class="font-mono text-on-surface">HMB-AUDIT-001 / 002</span>), preserving the Solver-Verifier zero-knowledge invariant while defeating CCTV 1:1 legend intersection, single-round brute force, and password-length inference.
					</p>

					<div class="grid grid-cols-1 sm:grid-cols-3 gap-3 text-xs">
						<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1.5">
							<div class="font-mono text-[10px] uppercase text-primary">1. TRNG Legend Rotation</div>
							<p class="text-on-surface-variant leading-relaxed">
								Every round draws from <code class="font-mono text-on-surface">DabaoTrng</code> to permute Yellow/Green/Blue/Red → U/D/L/R, paired with a strictly color-neutral keypad.
							</p>
						</div>
						<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1.5">
							<div class="font-mono text-[10px] uppercase text-primary">2. Cyclic UTF-8 + Decoys</div>
							<p class="text-on-surface-variant leading-relaxed">
								Supports 1–64 UTF-8 codepoints indexed cyclically with randomly injected <code class="font-mono text-on-surface">Skip (S)</code> decoy rounds so length never leaks.
							</p>
						</div>
						<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/50 space-y-1.5">
							<div class="font-mono text-[10px] uppercase text-primary">3. Tiers &amp; Shadow Sessions</div>
							<p class="text-on-surface-variant leading-relaxed">
								Separates <code class="font-mono text-on-surface">SSH (3+ rounds)</code> from <code class="font-mono text-on-surface">Admin (6+ rounds)</code>, escalates exponentially on failure, and diverts invalid PINs into constant-shape shadow sessions.
							</p>
						</div>
					</div>

					<!-- 1P vs 1P* Comparison (Cards on mobile, Table on sm+) -->
					<div class="sm:hidden space-y-2.5">
						{#each comparisonRows as row (row.prop)}
							<div class="p-3.5 rounded-xl border border-outline-variant/60 bg-surface-container-lowest/70 space-y-1.5 text-xs">
								<div class="font-semibold text-on-surface">{row.prop}</div>
								<div class="font-mono text-[11px] text-on-surface-variant">
									<span class="opacity-70">Base 1P:</span> {row.base1p}
								</div>
								<div class="font-mono text-[11px] text-primary">
									<span class="opacity-80">1P*:</span> {row.star1p}
								</div>
							</div>
						{/each}
					</div>

					<div class="hidden sm:block overflow-x-auto rounded-xl border border-outline-variant/60">
						<table class="w-full text-left border-collapse text-xs">
							<thead>
								<tr class="bg-surface-container-lowest border-b border-outline-variant/60 font-mono text-[11px] text-on-surface-variant">
									<th class="py-2.5 px-3.5">Security Property</th>
									<th class="py-2.5 px-3.5">Base 1P (2025)</th>
									<th class="py-2.5 px-3.5 text-primary">1P* (Hardened)</th>
								</tr>
							</thead>
							<tbody class="divide-y divide-outline-variant/40 bg-surface-container-lowest/50">
								{#each comparisonRows as row (row.prop)}
									<tr>
										<td class="py-2.5 px-3.5 font-semibold text-on-surface">{row.prop}</td>
										<td class="py-2.5 px-3.5 font-mono text-on-surface-variant">{row.base1p}</td>
										<td class="py-2.5 px-3.5 font-mono text-primary">{row.star1p}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</div>
			{:else}
				<div class="space-y-4">
					<div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/60 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
						<div class="space-y-1">
							<div class="text-sm font-bold text-on-surface">
								The 1P Protocol: A Quantum-Resistant, Zero-Knowledge, Single-Letter Authentication System
							</div>
							<div class="text-xs font-mono text-on-surface-variant">
								Hiro • September 24, 2025 • 5 Pages (PDF)
							</div>
						</div>
						<a
							href="/docs/1p-whitepaper.pdf"
							target="_blank"
							rel="noopener noreferrer"
							class="px-4 py-2 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold flex items-center gap-1.5 shrink-0 transition-colors"
						>
							<span>Open Full PDF</span>
							<Icon name="open_in_new" class="w-3.5 h-3.5" />
						</a>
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
