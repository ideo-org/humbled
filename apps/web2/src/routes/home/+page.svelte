<script lang="ts">
	import AppIcon from '#lib/components/AppIcon.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import WindowFrame from '#lib/components/WindowFrame.svelte';

	const TARGET_URL = 'https://humbled.ideomind.org';
	let reloadKey = $state(0);
	let showLiveFrame = $state(false);
	let loaded = $state(false);
</script>

<svelte:head>
	<title>Humbled — Home.app (humbled.ideomind.org)</title>
</svelte:head>

<WindowFrame title="Home.app" subtitle="humbled.ideomind.org" badge="BROWSER">
	<div class="space-y-4">
		<!-- macOS Safari-style URL Bar -->
		<div class="flex flex-wrap items-center gap-2 rounded-xl border border-outline-variant/60 bg-surface-container-lowest px-3 py-2">
			<div class="flex items-center gap-2 shrink-0">
				<AppIcon kind="home" size="sm" active={true} />
				{#if showLiveFrame}
					<button
						type="button"
						onclick={() => {
							loaded = false;
							reloadKey += 1;
						}}
						title="Reload humbled.ideomind.org"
						aria-label="Reload page"
						class="p-1.5 rounded-lg border border-outline-variant/60 bg-surface-container hover:border-primary/50 text-on-surface-variant hover:text-primary cursor-pointer transition-colors"
					>
						<Icon name="refresh" class="w-3.5 h-3.5" />
					</button>
				{/if}
			</div>

			<div class="flex-1 min-w-[200px] flex items-center gap-2 px-3 py-1.5 rounded-lg bg-surface-container border border-outline-variant/50 font-mono text-xs text-on-surface">
				<Icon name="lock" class="w-3.5 h-3.5 text-primary shrink-0" />
				<input
					type="text"
					readonly
					value={TARGET_URL}
					aria-label="Browser URL"
					class="w-full bg-transparent text-xs font-mono text-on-surface focus:outline-none select-all"
				/>
			</div>

			<button
				type="button"
				onclick={() => {
					loaded = false;
					showLiveFrame = !showLiveFrame;
				}}
				class="px-3 py-1.5 rounded-lg border border-outline-variant/70 bg-surface-container hover:border-primary/50 font-mono text-xs text-on-surface-variant hover:text-on-surface cursor-pointer transition-colors whitespace-nowrap"
			>
				{showLiveFrame ? 'Show Summary Card' : 'Attempt Live Iframe'}
			</button>

			<a
				href={TARGET_URL}
				target="_blank"
				rel="noopener noreferrer"
				class="px-3.5 py-1.5 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold inline-flex items-center gap-1.5 transition-colors whitespace-nowrap shrink-0"
			>
				<span>Open in New Tab ↗</span>
			</a>
		</div>

		{#if showLiveFrame}
			<div class="space-y-2">
				<div class="rounded-lg border border-[color:var(--color-wasm-border)] bg-[var(--color-wasm-bg)] px-3.5 py-2 text-[11px] font-mono text-[var(--color-wasm)] flex flex-wrap items-center justify-between gap-2">
					<span>
						{loaded ? 'Live iframe mounted.' : `Attempting to embed ${TARGET_URL}…`} If the frame appears blank due to <code class="font-bold">X-Frame-Options</code> / network rules, use <strong>Open in New Tab ↗</strong>.
					</span>
					<a href={TARGET_URL} target="_blank" rel="noopener noreferrer" class="underline font-semibold">
						Open directly ↗
					</a>
				</div>
				{#key reloadKey}
					<iframe
						src={TARGET_URL}
						title="Humbled Landing Page (humbled.ideomind.org)"
						onload={() => (loaded = true)}
						sandbox="allow-scripts allow-same-origin allow-forms allow-popups"
						class="w-full h-[60vh] min-h-[420px] rounded-xl border border-outline-variant/60 bg-[#0d0f0e]"
					></iframe>
				{/key}
			</div>
		{:else}
			<!-- Built-in Humbled Landing Overview (never blank if iframe blocked) -->
			<section class="rounded-2xl border border-outline-variant/60 bg-surface-container-lowest p-5 sm:p-7 space-y-6 die-pattern">
				<div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-outline-variant/40 pb-5">
					<div class="space-y-1.5 max-w-2xl">
						<div class="inline-flex items-center gap-2 px-2.5 py-0.5 rounded-full border border-primary/40 bg-primary/10 text-primary text-[10px] font-mono uppercase tracking-widest">
							<span>humbled.ideomind.org</span>
						</div>
						<h2 class="text-xl sm:text-2xl font-bold tracking-tight text-on-surface">
							Hardware-Enforced 1P* SSH Authentication in Open Silicon.
						</h2>
						<p class="text-xs sm:text-sm text-on-surface-variant leading-relaxed">
							Move Ed25519 SSH signing keys off compromised developer workstations into Baochip-1x Dabao hardware — verified wirelessly over BLE or USB-C with anti-CCTV 1P* challenges.
						</p>
					</div>

					<a
						href={TARGET_URL}
						target="_blank"
						rel="noopener noreferrer"
						class="px-4 py-2.5 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold whitespace-nowrap self-start sm:self-auto shrink-0"
					>
						Visit humbled.ideomind.org ↗
					</a>
				</div>

				<div class="grid grid-cols-1 md:grid-cols-3 gap-4">
					<div class="rounded-xl border border-outline-variant/50 bg-surface-container p-4 space-y-1.5">
						<div class="text-[11px] font-mono uppercase tracking-wider text-primary">01 • 1P* Anti-CCTV</div>
						<h3 class="text-sm font-bold text-on-surface">Zero-Knowledge Pin Entry</h3>
						<p class="text-xs text-on-surface-variant leading-relaxed">
							Per-round TRNG color rotation + Skip decoys defeat shoulder-surfing and camera capture.
						</p>
					</div>

					<div class="rounded-xl border border-outline-variant/50 bg-surface-container p-4 space-y-1.5">
						<div class="text-[11px] font-mono uppercase tracking-wider text-primary">02 • Wireless BLE &amp; USB</div>
						<h3 class="text-sm font-bold text-on-surface">Browser + Native Agent</h3>
						<p class="text-xs text-on-surface-variant leading-relaxed">
							Works directly from Web Bluetooth GATT via ESP32 bridge or native OpenSSH <code class="font-mono">IdentityAgent</code> over USB-C.
						</p>
					</div>

					<div class="rounded-xl border border-outline-variant/50 bg-surface-container p-4 space-y-1.5">
						<div class="text-[11px] font-mono uppercase tracking-wider text-[var(--color-wasm)]">03 • Live WASM Enclave</div>
						<h3 class="text-sm font-bold text-on-surface">Try Without Hardware</h3>
						<p class="text-xs text-on-surface-variant leading-relaxed">
							Run the real Rust <code class="font-mono">humbled-signer</code> enclave compiled to WebAssembly inside <a href="/sandbox" class="text-primary underline">Sandbox.app</a>.
						</p>
					</div>
				</div>
			</section>
		{/if}
	</div>
</WindowFrame>
