<script lang="ts">
	import AppIcon from '#lib/components/AppIcon.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import WindowFrame from '#lib/components/WindowFrame.svelte';

	const REPO_URL = 'https://github.com/ideo-org/humbled';
	let tryIframe = $state(false);
</script>

<svelte:head>
	<title>Humbled — GitHub.app (ideo-org/humbled)</title>
</svelte:head>

<WindowFrame title="GitHub.app" subtitle="github.com/ideo-org/humbled" badge="OPEN SOURCE">
	<div class="space-y-4">
		<!-- macOS Browser Address Bar -->
		<div class="flex flex-wrap items-center gap-2 rounded-xl border border-outline-variant/60 bg-surface-container-lowest px-3 py-2">
			<div class="flex items-center gap-2 shrink-0">
				<AppIcon kind="github" size="sm" active={true} />
			</div>

			<div class="flex-1 min-w-[200px] flex items-center gap-2 px-3 py-1.5 rounded-lg bg-surface-container border border-outline-variant/50 font-mono text-xs text-on-surface">
				<Icon name="lock" class="w-3.5 h-3.5 text-primary shrink-0" />
				<input
					type="text"
					readonly
					value={REPO_URL}
					aria-label="GitHub repository URL"
					class="w-full bg-transparent text-xs font-mono text-on-surface focus:outline-none select-all"
				/>
			</div>

			<button
				type="button"
				onclick={() => (tryIframe = !tryIframe)}
				class="px-3 py-1.5 rounded-lg border border-outline-variant/70 bg-surface-container hover:border-primary/50 font-mono text-xs text-on-surface-variant hover:text-on-surface cursor-pointer transition-colors whitespace-nowrap"
			>
				{tryIframe ? 'Show Repo Summary' : 'Attempt Iframe'}
			</button>

			<a
				href={REPO_URL}
				target="_blank"
				rel="noopener noreferrer"
				class="px-3.5 py-1.5 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold inline-flex items-center gap-1.5 transition-colors whitespace-nowrap shrink-0"
			>
				<span>Open on GitHub ↗</span>
			</a>
		</div>

		{#if tryIframe}
			<div class="space-y-2">
				<div class="rounded-lg border border-[color:var(--color-wasm-border)] bg-[var(--color-wasm-bg)] px-3.5 py-2 text-[11px] font-mono text-[var(--color-wasm)] flex flex-wrap items-center justify-between gap-2">
					<span>Note: github.com sends <code class="font-bold">X-Frame-Options: DENY</code>, so browsers block iframe rendering. Use <strong>Open on GitHub ↗</strong> to browse live.</span>
					<a href={REPO_URL} target="_blank" rel="noopener noreferrer" class="underline font-semibold">
						Open in New Tab ↗
					</a>
				</div>
				<iframe
					src={REPO_URL}
					title="GitHub Repository (ideo-org/humbled)"
					sandbox="allow-scripts allow-same-origin allow-popups"
					class="w-full h-[58vh] min-h-[420px] rounded-xl border border-outline-variant/60 bg-[#0d1117]"
				></iframe>
			</div>
		{:else}
			<section class="rounded-2xl border border-outline-variant/60 bg-surface-container-lowest p-5 sm:p-6 space-y-5">
				<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-outline-variant/40 pb-4">
					<div class="space-y-1">
						<div class="flex items-center gap-2 font-mono text-xs text-primary">
							<span>ideo-org / humbled</span>
							<span class="px-2 py-0.5 rounded-full border border-outline-variant/60 bg-surface-container text-[10px] text-on-surface-variant">
								GPL-3.0 • Rust + SvelteKit + Xous
							</span>
						</div>
						<h3 class="text-lg sm:text-xl font-bold text-on-surface">
							Hardware-Enforced 1P* SSH Signer for Baochip-1x Dabao
						</h3>
						<p class="text-xs text-on-surface-variant">
							GitHub restricts third-party iframe embedding (<code class="font-mono">X-Frame-Options: DENY</code>). Browse the workspace structure below or open the live repository in a new tab.
						</p>
					</div>

					<a
						href={REPO_URL}
						target="_blank"
						rel="noopener noreferrer"
						class="px-4 py-2.5 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold whitespace-nowrap self-start sm:self-auto"
					>
						Open github.com/ideo-org/humbled ↗
					</a>
				</div>

				<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3 font-mono text-xs">
					<a
						href={`${REPO_URL}/tree/main/crates/wasm-enclave`}
						target="_blank"
						rel="noopener noreferrer"
						class="p-4 rounded-xl border border-outline-variant/50 bg-surface-container hover:border-primary/50 transition-colors space-y-1 block"
					>
						<div class="text-primary font-semibold">crates/wasm-enclave ↗</div>
						<p class="font-sans text-[11px] text-on-surface-variant">In-browser Rust WASM enclave powering Sandbox.app.</p>
					</a>
					<a
						href={`${REPO_URL}/tree/main/services/signer`}
						target="_blank"
						rel="noopener noreferrer"
						class="p-4 rounded-xl border border-outline-variant/50 bg-surface-container hover:border-primary/50 transition-colors space-y-1 block"
					>
						<div class="text-primary font-semibold">services/signer ↗</div>
						<p class="font-sans text-[11px] text-on-surface-variant">1P* challenge engine, Ed25519 enclave &amp; OWC state.</p>
					</a>
					<a
						href={`${REPO_URL}/tree/main/apps/agent`}
						target="_blank"
						rel="noopener noreferrer"
						class="p-4 rounded-xl border border-outline-variant/50 bg-surface-container hover:border-primary/50 transition-colors space-y-1 block"
					>
						<div class="text-primary font-semibold">apps/agent ↗</div>
						<p class="font-sans text-[11px] text-on-surface-variant">Native OpenSSH IdentityAgent + CLI + BLE/USB bridge.</p>
					</a>
					<a
						href={`${REPO_URL}/tree/main/apps/web2`}
						target="_blank"
						rel="noopener noreferrer"
						class="p-4 rounded-xl border border-outline-variant/50 bg-surface-container hover:border-primary/50 transition-colors space-y-1 block"
					>
						<div class="text-primary font-semibold">apps/web2 ↗</div>
						<p class="font-sans text-[11px] text-on-surface-variant">Humbled OS macOS console, Web Bluetooth &amp; Sandbox apps.</p>
					</a>
					<a
						href={`${REPO_URL}/tree/main/integration/xous`}
						target="_blank"
						rel="noopener noreferrer"
						class="p-4 rounded-xl border border-outline-variant/50 bg-surface-container hover:border-primary/50 transition-colors space-y-1 block"
					>
						<div class="text-primary font-semibold">integration/xous ↗</div>
						<p class="font-sans text-[11px] text-on-surface-variant">Baochip-1x Dabao Xous microkernel &amp; UART2 bridge.</p>
					</a>
					<a
						href={`${REPO_URL}/blob/main/MOTIVATION.md`}
						target="_blank"
						rel="noopener noreferrer"
						class="p-4 rounded-xl border border-outline-variant/50 bg-surface-container hover:border-primary/50 transition-colors space-y-1 block"
					>
						<div class="text-primary font-semibold">MOTIVATION.md ↗</div>
						<p class="font-sans text-[11px] text-on-surface-variant">Origin story, threat model &amp; 1P* architecture notes.</p>
					</a>
				</div>
			</section>
		{/if}
	</div>
</WindowFrame>
