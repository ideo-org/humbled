<script lang="ts">
	import Footer from '#lib/components/Footer.svelte';
	import Header from '#lib/components/Header.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import {
		GITHUB_REPO_URL,
		PAPER_ARCHIVE_URL,
		PAPER_DOI_URL,
		PAPER_PDF_PATH,
		SECURITY_EMAIL
	} from '#lib/data/landing.js';
</script>

<svelte:head>
	<title>Security &amp; Hardware Architecture — Humbled</title>
	<meta
		name="description"
		content="Security disclosure contact, Baochip-1x hardware boundary, and public audit registry for Humbled."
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
				SECURITY POLICY &amp; AUDIT DISCLOSURE
			</div>
			<h1 class="font-headline-lg text-headline-lg text-on-surface font-semibold">
				Security &amp; Validation Status
			</h1>
			<p class="font-body-sm text-body-sm text-outline mt-2">
				Target repository:
				<a
					class="text-primary hover:underline"
					href={GITHUB_REPO_URL}
					target="_blank"
					rel="noopener noreferrer"
				>
					ideo-org/humbled
				</a>
			</p>
		</header>

		<section class="space-y-space-sm">
			<h2 class="font-headline-sm text-headline-sm text-on-surface font-medium">
				Hardware &amp; Test Coverage Status (v2 Enclave)
			</h2>
			<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
				Humbled runs a standalone Xous OS silicon enclave (<code class="font-mono-sm text-primary">humbled-enclave</code>) on physical Baochip-1x / Dabao hardware over USB-C <code class="font-mono-sm text-primary">HMBL-HID</code> (<code class="font-mono-sm text-primary">0x1D50:0x6197</code>) and UART2 ESP32 BLE bridges, backed by hardware ring-oscillator TRNG, <code class="font-mono-sm text-primary">HB03</code> KEK RRAM auto-unseal, and 161 passing Rust workspace tests plus Playwright OpenSSH E2E suites.
			</p>
			<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
				Evaluation development chips intentionally retain a reprogrammable Boot Slot 3 (<code class="font-mono-sm text-primary">dev.key</code>) for open hacking; production deployments revoke Slot 3 via OTP fuses as documented in our security advisories (<code class="font-mono-sm text-primary">HMB-SA-2026-003</code>). Always review open items in our public audit registry and roadmap before regulated production deployment.
			</p>
		</section>

		<section class="space-y-space-sm">
			<h2 class="font-headline-sm text-headline-sm text-on-surface font-medium">
				Audits, Advisories &amp; Vulnerability Reporting
			</h2>
			<p class="font-body-md text-body-md text-on-surface-variant leading-relaxed">
				If you discover a vulnerability in the Humbled enclave firmware, <code class="font-mono-sm text-primary">humbled-agent</code>, wire framing, or web console, please report it privately before public disclosure:
			</p>
			<div
				class="p-space-md rounded-lg bg-surface-container-low border border-outline-variant/60 font-mono-sm text-mono-sm space-y-1.5"
			>
				<div>
					<span class="text-outline">Security Contact: </span>
					<a class="text-primary hover:underline" href="mailto:{SECURITY_EMAIL}">
						{SECURITY_EMAIL}
					</a>
				</div>
				<div>
					<span class="text-outline">Security Advisories: </span>
					<a
						class="text-secondary hover:text-primary hover:underline"
						href="{GITHUB_REPO_URL}/tree/main/docs/security"
						target="_blank"
						rel="noopener noreferrer"
					>
						docs/security/
					</a>
				</div>
				<div>
					<span class="text-outline">Audit Reports: </span>
					<a
						class="text-secondary hover:text-primary hover:underline"
						href="{GITHUB_REPO_URL}/tree/main/docs/audit"
						target="_blank"
						rel="noopener noreferrer"
					>
						docs/audit/
					</a>
				</div>
				<div>
					<span class="text-outline">Threat Model &amp; Roadmap: </span>
					<a
						class="text-secondary hover:text-primary hover:underline"
						href="{GITHUB_REPO_URL}/blob/main/docs/humbled/threat-model.md"
						target="_blank"
						rel="noopener noreferrer"
					>
						docs/humbled/threat-model.md
					</a>
				</div>
				<div>
					<span class="text-outline">1P* Research Paper (Zenodo): </span>
					<a
						class="text-secondary hover:text-primary hover:underline"
						href={PAPER_DOI_URL}
						target="_blank"
						rel="noopener noreferrer"
					>
						doi:10.5281/zenodo.25626200
					</a>
					<span class="text-outline"> · </span>
					<a
						class="text-primary hover:underline"
						href={PAPER_PDF_PATH}
						target="_blank"
						rel="noopener noreferrer"
					>
						PDF (46 pp.)
					</a>
					<span class="text-outline"> · </span>
					<a
						class="text-secondary hover:text-primary hover:underline"
						href={PAPER_ARCHIVE_URL}
						target="_blank"
						rel="noopener noreferrer"
					>
						LaTeX &amp; FSM/Math Proofs
					</a>
				</div>
			</div>
		</section>
	</div>
</main>

<Footer />
