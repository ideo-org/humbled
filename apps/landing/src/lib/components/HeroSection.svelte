<script lang="ts">
	import { glow } from '#lib/actions/glow.js';
	import Icon from '#lib/components/Icon.svelte';
	import { GITHUB_REPO_URL } from '#lib/data/landing.js';
	import SiliconShader from './SiliconShader.svelte';

	let approved = $state(false);
	let replayCounter = $derived(approved ? '00184292' : '00184291');
</script>

<section
	id="top"
	class="relative w-full overflow-hidden bg-surface-container-lowest py-space-xl lg:py-28 border-b border-outline-variant/30"
>
	<SiliconShader />

	<!-- Ambient Micro-Die Glow -->
	<div
		class="absolute -top-40 left-1/2 -translate-x-1/2 w-[850px] h-[450px] bg-primary/10 blur-[150px] rounded-full pointer-events-none z-0"
	></div>

	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop relative z-10">
		<div class="grid grid-cols-1 lg:grid-cols-12 gap-space-lg lg:gap-gutter-desktop items-center">
			<!-- Left Column: Silicon Statement -->
			<div class="lg:col-span-6 flex flex-col items-start">
				<div
					class="inline-flex items-center gap-2 px-3 py-1 rounded-full border border-primary/30 bg-surface-container-low/90 backdrop-blur text-primary text-label-caps font-label-caps uppercase tracking-wider mb-space-md shadow-[0_0_12px_rgba(34,229,139,0.15)]"
				>
					<span class="w-1.5 h-1.5 rounded-full bg-primary-container animate-ping"></span>
					<span>SIMULATOR-TESTED v0.7</span>
					<span class="text-outline-variant">•</span>
					<span>BAOCHIP-1X HW IN PROGRESS</span>
				</div>

				<h1
					class="font-headline-xl text-[34px] leading-[42px] sm:text-headline-xl text-on-surface tracking-tight mb-space-md font-semibold"
				>
					Your SSH keys <br />
					<span
						class="text-transparent bg-clip-text bg-gradient-to-r from-primary via-primary-container to-emerald-300"
					>
						never leave the enclave.
					</span>
				</h1>

				<p class="font-body-lg text-body-lg text-on-surface-variant max-w-xl mb-space-lg leading-relaxed">
					Humbled is an open-source SSH signer built for stock OpenSSH and targeting bunnie’s
					<strong class="text-on-surface font-medium">Baochip-1x RV32EC</strong> and
					<strong class="text-on-surface font-medium">Xous OS</strong>. Today it is
					simulator-tested with <strong class="text-primary font-mono-sm">Visual + TOTP</strong>
					authorization while physical-hardware validation is in progress.
				</p>

				<!-- CTA Cluster -->
				<div
					class="flex flex-wrap sm:flex-nowrap items-center gap-space-sm w-full sm:w-auto mb-space-lg"
				>
					<a
						class="w-full sm:w-auto inline-flex items-center justify-center gap-space-xs px-5 py-2.5 rounded bg-primary-container text-on-primary-container font-headline-sm text-body-md font-semibold transition-all hover:bg-primary shadow-[0_0_24px_rgba(34,229,139,0.35)] active:scale-[0.99] whitespace-nowrap"
						href="#request-access"
					>
						<span>Request early access</span>
						<Icon name="bolt" class="w-[18px] h-[18px]" />
					</a>

					<a
						class="w-full sm:w-auto inline-flex items-center justify-center gap-space-xs px-4 py-2.5 rounded border border-outline-variant/60 bg-surface-container/70 hover:bg-surface-container-high hover:border-primary/40 text-on-surface font-headline-sm text-body-md font-medium transition-all whitespace-nowrap"
						href={GITHUB_REPO_URL}
						rel="noopener noreferrer"
						target="_blank"
					>
						<Icon name="code" class="w-[18px] h-[18px] text-primary" />
						<span>Inspect Source on GitHub</span>
						<span
							class="font-mono-sm text-mono-sm text-on-surface-variant ml-1 px-1.5 py-0.5 rounded bg-surface-container-lowest border border-outline-variant/40"
						>
							v0.7
						</span>
					</a>
				</div>

				<!-- Silicon Verifiability Specs -->
				<div
					class="grid grid-cols-3 gap-2 w-full max-w-lg text-on-surface-variant font-mono-sm text-mono-sm border-t border-outline-variant/40 pt-4"
				>
					<div>
						<div class="text-primary font-semibold">OpenSSH IPC</div>
						<div class="text-[11px] text-outline">Native Socket &amp; Pipe</div>
					</div>
					<div>
						<div class="text-primary font-semibold">BIO + Vex Sim</div>
						<div class="text-[11px] text-outline">Verified Trace Suite</div>
					</div>
					<div>
						<div class="text-primary font-semibold">Xous Target</div>
						<div class="text-[11px] text-outline">HW Bring-Up In Progress</div>
					</div>
				</div>
			</div>

			<!-- Right Column: Interactive Challenge Preview Card -->
			<div class="lg:col-span-6 w-full">
				<div
					use:glow
					class="glow-card rounded-xl bg-surface-container-low border border-outline-variant/60 shadow-2xl overflow-hidden p-space-md relative"
				>
					<!-- Enclave Status Pill Bar -->
					<div
						class="flex flex-wrap items-center justify-between gap-2 pb-space-sm mb-space-sm border-b border-outline-variant/40 font-mono-sm text-mono-sm"
					>
						<div class="flex items-center gap-2 text-on-surface">
							<span class="inline-block w-2.5 h-2.5 rounded-full bg-primary animate-pulse"></span>
							<span class="font-semibold text-primary">ENCLAVE SIGNER SIM</span>
							<span class="text-outline">127.0.0.1:44555</span>
						</div>
						<div class="flex items-center gap-1.5 text-secondary">
							<Icon name="lock" class="w-3.5 h-3.5" />
							<span class="text-[11px] tracking-wider uppercase font-bold">HMBL v1 FRAMING</span>
						</div>
					</div>

					<!-- Visual Challenge & Hardware Display Preview -->
					<div
						class="rounded-lg p-space-sm bg-surface-container-lowest border border-outline-variant/70 mb-space-md"
					>
						<div class="flex items-center justify-between text-[11px] font-mono-sm text-outline mb-2 px-1">
							<span>INTERACTIVE CHALLENGE PREVIEW // OLED TARGET</span>
							<span class="text-primary">DIGEST BOUND</span>
						</div>

						<div
							class="oled-glass p-space-md rounded border border-primary/20 font-mono-sm text-mono-sm text-primary tracking-wide relative overflow-hidden"
						>
							<div class="flex items-center justify-between border-b border-primary/30 pb-1 mb-2">
								<span class="font-bold flex items-center gap-1 text-[11px]">
									<span class="w-1.5 h-1.5 bg-primary rounded-full"></span>
									SSH-SIGN-CHALLENGE
								</span>
								<span class="text-[10px] text-secondary">SSH-ED25519 // SLOT #01</span>
							</div>

							<div class="space-y-1">
								<div class="text-[11px] text-on-surface-variant flex justify-between gap-2">
									<span>TARGET HOST:</span>
									<span class="text-on-surface font-semibold truncate">bastion.prod.ideo.org:22</span>
								</div>
								<div class="text-[11px] text-on-surface-variant flex justify-between gap-2">
									<span>CHALLENGE HASH:</span>
									<span class="text-primary font-mono-sm">SHA256:7492-AX99-B81E</span>
								</div>
								<div class="text-[11px] text-on-surface-variant flex justify-between gap-2">
									<span>REPLAY COUNTER:</span>
									<span class="text-secondary font-mono-sm">#{replayCounter} (OWC)</span>
								</div>
							</div>

							<!-- Interactive Approval Simulation -->
							<div
								class="mt-3 p-2 rounded border flex items-center justify-between gap-2 transition-colors {approved
									? 'bg-primary/10 border-primary'
									: 'bg-surface-container border-primary/40'}"
							>
								<div class="flex items-center gap-2 min-w-0">
									<span
										class="w-2 h-2 rounded-full bg-primary shrink-0 {approved ? '' : 'animate-ping'}"
									></span>
									<span
										class="text-[11px] font-medium truncate {approved
											? 'text-primary'
											: 'text-on-surface'}"
									>
										{approved ? 'Challenge + TOTP verified [AUTHORIZED]' : 'Approve visual challenge to sign'}
									</span>
								</div>
								<button
									type="button"
									onclick={() => (approved = !approved)}
									class="px-2.5 py-1 rounded text-[10px] font-bold uppercase transition-all shrink-0 cursor-pointer {approved
										? 'bg-surface-container-high text-primary border border-primary/40'
										: 'bg-primary-container text-on-primary-container hover:bg-primary shadow-[0_0_10px_rgba(34,229,139,0.3)]'}"
								>
									{approved ? '[Authorized ✓]' : '[Approve Sign]'}
								</button>
							</div>
						</div>
					</div>

					<!-- Micro Terminal Output Stream -->
					<div
						class="bg-surface-container-lowest rounded p-space-sm border border-outline-variant/40 font-mono-sm text-[12px] space-y-1 text-on-surface-variant"
					>
						<div class="flex items-center justify-between text-outline text-[10px]">
							<span>HOST TERMINAL STREAM</span>
							<span class="text-primary">NATIVE IDENTITYAGENT</span>
						</div>
						<div class="text-on-surface truncate">
							<span class="text-primary">workstation:~$</span> ssh humbled-target whoami
						</div>
						<div class="text-secondary text-[11px] truncate">
							[humbled-agent] Intercepted OpenSSH request via /tmp/humbled-ssh-agent.sock
						</div>
						<div class="text-primary text-[11px] font-medium">
							{#if approved}
								[✓ Single-use ssh-ed25519 signature released: SHA256:4f8a...9c2e]
							{:else}
								[✓ Enclave Signer Ready: awaiting explicit Visual + TOTP consent]
							{/if}
						</div>
					</div>
				</div>
			</div>
		</div>
	</div>
</section>
