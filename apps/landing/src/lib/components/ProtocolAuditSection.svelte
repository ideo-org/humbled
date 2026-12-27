<script lang="ts">
	import Icon from '#lib/components/Icon.svelte';
	import {
		AUDIT_ODDS_ROWS,
		ENGINEERING_FIXES,
		PAPER_ARCHIVE_URL,
		PAPER_DOI_URL,
		PAPER_PDF_PATH
	} from '#lib/data/landing.js';
</script>

<!-- 1P* PROTOCOL & PERMANENT ANTI-BRUTEFORCE DEFENSE -->
<section id="protocol" class="w-full bg-carbon-card/25 py-space-xl lg:py-20 border-b border-hairline-border">
	<div class="max-w-7xl mx-auto px-margin lg:px-8 flex flex-col gap-8">
		<div class="flex flex-col gap-2 max-w-3xl">
			<span class="font-mono text-mono-sm text-silicon-teal font-semibold uppercase tracking-wider">
				04 · HUMAN-BOUND CRYPTOGRAPHY (1P*)
			</span>
			<h2 class="font-headline-lg text-[28px] leading-[34px] lg:text-headline-lg text-light-ink font-bold tracking-tight">
				Never Re-Type Your Secret. Permanently Punish Guessing.
			</h2>
			<p class="font-body-md text-body-md text-slate-body">
				Passwords are stolen by keyloggers. Blind push-buttons are triggered by malware. 1P* binds every SSH payload digest to a fresh, TRNG-scrambled visual challenge with zero secret cues on screen.
			</p>
		</div>

		<!-- Top 4-Card 1P* Feature Row -->
		<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
			<div class="bg-carbon-card border border-hairline-border rounded-lg p-5 space-y-1.5">
				<span class="font-mono text-[10px] text-silicon-teal uppercase font-semibold">ANTI-SURVEILLANCE</span>
				<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">Zero Legend on Screen</h3>
				<p class="font-body-sm text-body-sm text-slate-body">
					Silicon calls <code class="font-mono text-signal-gold">legend.clear()</code> before any frame leaves the chip. Mapping lives only in your head.
				</p>
			</div>
			<div class="bg-carbon-card border border-hairline-border rounded-lg p-5 space-y-1.5">
				<span class="font-mono text-[10px] text-silicon-teal uppercase font-semibold">UNIFORM BUCKETS</span>
				<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">16 Hues + CVD-Safe</h3>
				<p class="font-body-sm text-body-sm text-slate-body">
					64 characters distributed 4 per hue across 16 uniform colors, paired with a strictly monochrome keypad.
				</p>
			</div>
			<div class="bg-carbon-card border border-hairline-border rounded-lg p-5 space-y-1.5">
				<span class="font-mono text-[10px] text-signal-gold uppercase font-semibold">CONSTANT-TIME</span>
				<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">Round Superposition</h3>
				<p class="font-body-sm text-body-sm text-slate-body">
					Intermediate rounds never reveal right or wrong until the final round collapses—defeating per-round cracking.
				</p>
			</div>
			<div class="bg-carbon-card border border-hairline-border rounded-lg p-5 space-y-1.5">
				<span class="font-mono text-[10px] text-alert-orange uppercase font-semibold">DECOY DEFENSE</span>
				<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">Skip Decoys &amp; Shadow PINs</h3>
				<p class="font-body-sm text-body-sm text-slate-body">
					Hidden Skip rounds mask secret length while invalid 6-digit device PINs divert into constant-shape Shadow Sessions.
				</p>
			</div>
		</div>

		<!-- Hero Anti-Bruteforce Math Banner -->
		<div class="bg-carbon-card border border-signal-gold-dim rounded-lg p-5 lg:p-8 flex flex-col gap-6">
			<div class="flex flex-col md:flex-row md:items-baseline justify-between gap-2 border-b border-hairline-border pb-4">
				<div class="font-mono text-[26px] lg:text-[36px] leading-tight font-bold text-signal-gold tabular-nums">
					5³⁰ ≈ 9.31 × 10²⁰
				</div>
				<span class="font-mono text-mono-md text-slate-body tabular-nums">
					~3.54 × 10¹⁵ years expected crack time at hardware rate limits
				</span>
			</div>

			<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
				<div class="bg-alert-orange-tint border border-alert-orange rounded-lg p-5 flex flex-col gap-2">
					<span class="font-mono text-[11px] text-alert-orange font-bold uppercase tracking-wider">
						WRONG GUESSES · EXPONENTIAL ESCALATION
					</span>
					<p class="font-mono text-[18px] text-light-ink font-bold tabular-nums">
						2 → 3 → 5 → 9 → 17 → 30 rounds
					</p>
					<p class="font-body-sm text-body-sm text-slate-body">
						5 wrong attempts saturate at the permanent 30-round ceiling. Zero 24-hour wall-clock reset; state persists in RRAM.
					</p>
				</div>
				<div class="bg-silicon-teal-tint border border-silicon-teal rounded-lg p-5 flex flex-col gap-2">
					<span class="font-mono text-[11px] text-silicon-teal font-bold uppercase tracking-wider">
						VALID OWNER LOGIN · REVERSE STEP-DOWN DECAY
					</span>
					<p class="font-mono text-[18px] text-light-ink font-bold tabular-nums">
						30 → 10 → 5 → 3 → 2 rounds
					</p>
					<p class="font-body-sm text-body-sm text-slate-body">
						Only a verified cryptographic collapse by the genuine owner steps round difficulty back down.
					</p>
				</div>
			</div>
		</div>

		<!-- Bottom 4-Column Guardrail Strip -->
		<div class="grid grid-cols-2 lg:grid-cols-4 gap-3">
			<div class="bg-carbon-card border border-hairline-border rounded-sm px-4 py-3 font-mono text-[12px] text-slate-body flex items-center gap-2">
				<span class="w-1.5 h-1.5 rounded-full bg-silicon-teal shrink-0"></span>
				<span>1 Active Session Lock</span>
			</div>
			<div class="bg-carbon-card border border-hairline-border rounded-sm px-4 py-3 font-mono text-[12px] text-slate-body flex items-center gap-2">
				<span class="w-1.5 h-1.5 rounded-full bg-signal-gold shrink-0"></span>
				<span>Max 6 SSH Req / 60s</span>
			</div>
			<div class="bg-carbon-card border border-hairline-border rounded-sm px-4 py-3 font-mono text-[12px] text-slate-body flex items-center gap-2">
				<span class="w-1.5 h-1.5 rounded-full bg-alert-orange shrink-0"></span>
				<span>2s → 60s Exp Backoff</span>
			</div>
			<div class="bg-carbon-card border border-hairline-border rounded-sm px-4 py-3 font-mono text-[12px] text-slate-body flex items-center gap-2">
				<span class="w-1.5 h-1.5 rounded-full bg-alert-orange shrink-0"></span>
				<span>15m / 1h Tamper Lockouts</span>
			</div>
		</div>

		<!-- Published Zenodo 1P* Preprint & Reproducible Proofs -->
		<div class="bg-carbon-card border border-silicon-teal-dim rounded-lg p-5 lg:p-6 flex flex-col lg:flex-row lg:items-center justify-between gap-5">
			<div class="space-y-1.5 max-w-3xl">
				<div class="flex flex-wrap items-center gap-2">
					<a
						href={PAPER_DOI_URL}
						target="_blank"
						rel="noopener noreferrer"
						class="inline-flex items-center overflow-hidden rounded-xs border border-silicon-teal-dim hover:border-silicon-teal font-mono text-[10px] leading-none transition-colors"
						title="Open 1P* preprint record on Zenodo"
					>
						<span class="px-2 py-1 bg-carbon-elevated text-slate-body font-semibold uppercase tracking-wider border-r border-silicon-teal-dim">
							DOI
						</span>
						<span class="px-2 py-1 bg-silicon-teal-tint text-silicon-teal font-semibold tabular-nums">
							10.5281/zenodo.25626200
						</span>
					</a>
					<span class="font-mono text-[11px] text-slate-muted">46 Pages · CC BY 4.0 · Dec 2026</span>
				</div>
				<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">
					1P*: Visual Challenge-Response Leakage Analysis, Retry-Escalating Protocol Specification, and a Hardware Feasibility Study
				</h3>
				<p class="font-body-sm text-body-sm text-slate-body">
					Formalizes single-channel independence, exact dual-channel prefix mutual information, <code class="font-mono text-silicon-teal">Path B</code> anti-rollback profiles, and Baochip-1x feasibility alongside <code class="font-mono text-signal-gold">verify_1p_star_fsm.py</code> &amp; <code class="font-mono text-signal-gold">reproduce_1p_star_math.py</code>.
				</p>
			</div>
			<div class="flex flex-wrap items-center gap-2.5 shrink-0 font-mono text-[12px]">
				<a
					href={PAPER_PDF_PATH}
					target="_blank"
					rel="noopener noreferrer"
					class="inline-flex items-center gap-1.5 px-4 py-2 rounded-sm bg-silicon-teal text-obsidian-canvas font-semibold hover:opacity-90 transition-opacity"
				>
					<span>Read 46-Page PDF</span>
					<Icon name="open_in_new" class="w-3.5 h-3.5" />
				</a>
				<a
					href={PAPER_DOI_URL}
					target="_blank"
					rel="noopener noreferrer"
					class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-sm bg-carbon-elevated border border-hairline-border text-light-ink hover:border-silicon-teal/60 hover:text-silicon-teal transition-colors"
				>
					<span>Zenodo DOI</span>
					<Icon name="open_in_new" class="w-3.5 h-3.5" />
				</a>
				<a
					href={PAPER_ARCHIVE_URL}
					target="_blank"
					rel="noopener noreferrer"
					class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-sm bg-carbon-elevated border border-hairline-border text-slate-body hover:border-signal-gold/60 hover:text-signal-gold transition-colors"
				>
					<span>FSM &amp; Math Proofs</span>
					<Icon name="open_in_new" class="w-3.5 h-3.5" />
				</a>
			</div>
		</div>
	</div>
</section>

<!-- PUBLIC AUDITS, HONEST MATH & v1 -> v2 SILICON FIXES -->
<section id="audits" class="w-full bg-obsidian-canvas py-space-xl lg:py-20 border-b border-hairline-border">
	<div class="max-w-7xl mx-auto px-margin lg:px-8 flex flex-col gap-10">
		<!-- v1 -> v2 Engineering Fixes Strip -->
		<div class="space-y-4">
			<div class="flex flex-col md:flex-row md:items-end justify-between gap-2">
				<div>
					<span class="font-mono text-mono-sm text-signal-gold font-semibold uppercase tracking-wider">
						05 · V1 → V2 SILICON ENGINEERING FIXES
					</span>
					<h2 class="font-headline-lg text-[28px] leading-[34px] lg:text-headline-lg text-light-ink font-bold tracking-tight mt-1">
						Four hard silicon fixes from emulator to Baochip-1x.
					</h2>
				</div>
				<span class="font-mono text-[11px] text-slate-muted">DOCUMENTED IN V2_MIGRATION.MD</span>
			</div>

			<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
				{#each ENGINEERING_FIXES as fix (fix.step)}
					<article class="bg-carbon-card border border-hairline-border rounded-lg p-5 flex flex-col justify-between gap-3">
						<div class="space-y-2">
							<div class="flex items-center justify-between gap-2">
								<span class="font-mono text-[11px] text-silicon-teal font-bold">{fix.step}</span>
								<span class="font-mono text-[10px] px-2 py-0.5 rounded-xs bg-silicon-teal-tint text-silicon-teal border border-silicon-teal-dim">
									{fix.metric}
								</span>
							</div>
							<h3 class="font-headline-sm text-body-md text-light-ink font-semibold">{fix.title}</h3>
							<p class="font-body-sm text-body-sm text-slate-muted">{fix.problem}</p>
						</div>
						<p class="font-body-sm text-body-sm text-slate-body border-t border-hairline-border pt-2.5">
							{fix.resolution}
						</p>
					</article>
				{/each}
			</div>
		</div>

		<!-- Audit v2-003 Odds Table + Tracked Boundaries -->
		<div class="space-y-4">
			<div class="space-y-1">
				<span class="font-mono text-mono-sm text-silicon-teal font-semibold uppercase tracking-wider">
					VERIFIABLE SECURITY · PUBLIC AUDIT REGISTRY
				</span>
				<h3 class="font-headline-md text-headline-md text-light-ink font-bold">
					Audited in Public. Honest About Every Boundary.
				</h3>
			</div>

			<div class="grid grid-cols-1 lg:grid-cols-12 gap-5 items-start">
				<!-- Left: Exact Blind-Guess Odds Table (7 Cols) -->
				<div class="lg:col-span-7 bg-carbon-card border border-hairline-border rounded-lg overflow-hidden">
					<div class="px-4 py-3 border-b border-hairline-border bg-carbon-elevated flex items-center justify-between gap-2">
						<span class="font-mono text-mono-sm text-light-ink font-semibold">
							Exact Blind-Guess Odds — Audit v2-003 (HMB-AUD-v2-003)
						</span>
						<span class="font-mono text-[11px] text-signal-gold font-bold">VERIFIED</span>
					</div>
					<div class="overflow-x-auto">
						<table class="w-full text-left border-collapse">
							<thead>
								<tr class="border-b border-hairline-border bg-obsidian-canvas font-mono text-[11px] text-slate-muted uppercase">
									<th scope="col" class="px-4 py-3">Secret Profile</th>
									<th scope="col" class="px-4 py-3">Base Odds</th>
									<th scope="col" class="px-4 py-3">First-5 Tries Odds</th>
									<th scope="col" class="px-4 py-3">Post-30 Ceiling</th>
								</tr>
							</thead>
							<tbody class="divide-y divide-hairline-border font-mono text-[12px] tabular-nums">
								{#each AUDIT_ODDS_ROWS as row (row.profile)}
									<tr class={row.recommended ? 'bg-silicon-teal-tint/80' : ''}>
										<td class="px-4 py-3 font-semibold {row.recommended ? 'text-silicon-teal' : 'text-light-ink'}">
											{row.profile}
										</td>
										<td class="px-4 py-3 text-slate-body">{row.baseOdds}</td>
										<td class="px-4 py-3 {row.recommended ? 'text-silicon-teal font-bold' : 'text-slate-body'}">
											{row.effectiveOdds}
										</td>
										<td class="px-4 py-3 text-signal-gold">{row.bruteForceTime}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				</div>

				<!-- Right: Two Stacked Verification & Boundary Cards (5 Cols) -->
				<div class="lg:col-span-5 flex flex-col gap-4">
					<article class="bg-silicon-teal-tint border border-silicon-teal-dim rounded-lg p-5 flex flex-col gap-2.5">
						<div class="flex items-center gap-2">
							<Icon name="verified" class="w-4 h-4 text-silicon-teal" />
							<h4 class="font-headline-sm text-body-md text-silicon-teal font-semibold">
								Verified on Silicon &amp; CI
							</h4>
						</div>
						<ul class="font-body-sm text-body-sm text-slate-body space-y-1.5">
							<li>• 161 Rust workspace tests + Playwright OpenSSH E2E</li>
							<li>• HB03 Slot 199 RRAM auto-unseal across hard power cycles</li>
							<li>• 5 ms USB HID pacing fix &amp; 6 req/60s burst admission</li>
							<li>• Private key export strictly forbidden (SignerError::NotPermitted)</li>
						</ul>
					</article>

					<article class="bg-signal-gold-tint border border-signal-gold-dim rounded-lg p-5 flex flex-col gap-2.5">
						<div class="flex items-center gap-2">
							<Icon name="shield" class="w-4 h-4 text-signal-gold" />
							<h4 class="font-headline-sm text-body-md text-signal-gold font-semibold">
								Tracked Open Boundaries (ROADMAP.md)
							</h4>
						</div>
						<ul class="font-body-sm text-body-sm text-slate-body space-y-1.5">
							<li>• Dev-chip Slot 3 stays unrevoked by design (prod units fuse OTP)</li>
							<li>• Moving remaining host throttle checks fully on-chip</li>
							<li>• Untrusted host display boundary closed next by Ostros E-Ink glass</li>
						</ul>
					</article>
				</div>
			</div>
		</div>
	</div>
</section>
