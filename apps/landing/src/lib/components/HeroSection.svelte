<script lang="ts">
	import { fade, fly } from 'svelte/transition';
	import { glow } from '#lib/actions/glow.js';
	import Icon from '#lib/components/Icon.svelte';
	import { APP_URL, GITHUB_REPO_URL } from '#lib/data/landing.js';
	import SiliconShader from './SiliconShader.svelte';

	let transportPreview = $state<'ble' | 'usb'>('ble');
	let approved = $state(false);
	let replayCounter = $derived(approved ? '00184292' : '00184291');
</script>

<section
	id="top"
	class="relative w-full overflow-hidden bg-surface-container-lowest py-space-xl lg:py-24 border-b border-outline-variant/30"
>
	<SiliconShader />

	<!-- Ambient Micro-Die Glow -->
	<div
		class="absolute -top-40 left-1/2 -translate-x-1/2 w-[850px] h-[450px] bg-primary/10 blur-[150px] rounded-full pointer-events-none z-0"
	></div>

	<div class="max-w-7xl mx-auto px-margin lg:px-margin-desktop relative z-10">
		<div class="grid grid-cols-1 lg:grid-cols-12 gap-space-lg lg:gap-gutter-desktop items-center">
			<!-- Left Column: Silicon Statement -->
			<div in:fly={{ y: 14, duration: 420 }} class="lg:col-span-6 flex flex-col items-start">
				<div
					class="inline-flex flex-wrap items-center gap-2 px-3 py-1 rounded-full border border-primary/35 bg-surface-container-low/90 backdrop-blur text-primary text-label-caps font-label-caps uppercase tracking-wider mb-space-md shadow-[0_0_16px_rgba(34,229,139,0.18)]"
				>
					<span class="w-1.5 h-1.5 rounded-full bg-primary-container animate-ping"></span>
					<span>v1.1 WIRELESS BLE + USB-C</span>
					<span class="text-outline-variant">•</span>
					<span>BAOCHIP-1X DABAO</span>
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
					Humbled is an open-source SSH signer for stock OpenSSH targeting
					<strong class="text-on-surface font-medium">Baochip-1x RV32EC</strong> and
					<strong class="text-on-surface font-medium">Xous OS</strong>. Approve logins wirelessly over
					<strong class="text-primary font-mono-sm">Web Bluetooth</strong> at
					<a
						href={APP_URL}
						target="_blank"
						rel="noopener noreferrer"
						class="text-primary underline decoration-primary/40 hover:decoration-primary font-mono-sm"
					>
						app.humbled.ideomind.org
					</a>
					or directly over USB-C with <strong class="text-on-surface font-medium">1P* + TOTP</strong>.
				</p>

				<!-- CTA Cluster -->
				<div class="flex flex-wrap items-center gap-3 w-full sm:w-auto mb-space-lg">
					<a
						class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-5 py-2.5 rounded-lg bg-primary-container text-on-primary-container font-headline-sm text-body-md font-semibold transition-all hover:bg-primary shadow-[0_0_24px_rgba(34,229,139,0.35)] hover:shadow-[0_0_32px_rgba(34,229,139,0.5)] active:scale-[0.99] whitespace-nowrap"
						href={APP_URL}
						target="_blank"
						rel="noopener noreferrer"
					>
						<span>Open Web App</span>
						<Icon name="open_in_new" class="w-4 h-4" />
					</a>

					<a
						class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg border border-primary/40 bg-primary/10 hover:bg-primary/20 text-primary font-headline-sm text-body-md font-semibold transition-all whitespace-nowrap"
						href="#request-access"
					>
						<Icon name="bolt" class="w-4 h-4" />
						<span>Request Pilot / Enterprise</span>
					</a>

					<a
						class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg border border-outline-variant/60 bg-surface-container/70 hover:bg-surface-container-high hover:border-primary/40 text-on-surface font-headline-sm text-body-md font-medium transition-all whitespace-nowrap"
						href={GITHUB_REPO_URL}
						rel="noopener noreferrer"
						target="_blank"
					>
						<Icon name="code" class="w-[18px] h-[18px] text-primary" />
						<span>GitHub</span>
						<span
							class="font-mono-sm text-mono-sm text-primary ml-0.5 px-1.5 py-0.5 rounded bg-surface-container-lowest border border-primary/25"
						>
							GPLv3
						</span>
					</a>
				</div>

				<!-- Silicon Verifiability Specs -->
				<div
					class="grid grid-cols-3 gap-3 w-full max-w-lg text-on-surface-variant font-mono-sm text-mono-sm border-t border-outline-variant/40 pt-4"
				>
					<div>
						<div class="text-primary font-semibold">Wireless BLE</div>
						<div class="text-[11px] text-outline">Chrome + ESP32 GATT</div>
					</div>
					<div>
						<div class="text-primary font-semibold">OpenSSH IPC</div>
						<div class="text-[11px] text-outline">Native Socket &amp; Pipe</div>
					</div>
					<div>
						<div class="text-primary font-semibold">WASM Sandbox</div>
						<div class="text-[11px] text-outline">Live in Browser App</div>
					</div>
				</div>
			</div>

			<!-- Right Column: Interactive Challenge & Transport Preview Card -->
			<div in:fly={{ y: 18, duration: 500, delay: 80 }} class="lg:col-span-6 w-full">
				<div
					use:glow
					class="glow-card rounded-2xl bg-surface-container-low border border-outline-variant/60 shadow-2xl overflow-hidden p-space-md relative"
				>
					<!-- Enclave Status & Transport Switch Bar -->
					<div
						class="flex flex-wrap items-center justify-between gap-2 pb-space-sm mb-space-sm border-b border-outline-variant/40 font-mono-sm text-mono-sm"
					>
						<div class="inline-flex items-center rounded-lg border border-outline-variant/60 bg-surface-container-lowest p-0.5 text-[11px]">
							<button
								type="button"
								onclick={() => (transportPreview = 'ble')}
								class="px-2.5 py-1 rounded-md transition-all cursor-pointer {transportPreview === 'ble'
									? 'bg-primary-container text-on-primary-container font-bold'
									: 'text-on-surface-variant hover:text-on-surface'}"
							>
								Wireless BLE
							</button>
							<button
								type="button"
								onclick={() => (transportPreview = 'usb')}
								class="px-2.5 py-1 rounded-md transition-all cursor-pointer {transportPreview === 'usb'
									? 'bg-primary-container text-on-primary-container font-bold'
									: 'text-on-surface-variant hover:text-on-surface'}"
							>
								USB-C Direct
							</button>
						</div>

						<a
							href={APP_URL}
							target="_blank"
							rel="noopener noreferrer"
							class="inline-flex items-center gap-1.5 text-[11px] text-primary hover:underline"
						>
							<span class="w-2 h-2 rounded-full bg-primary animate-pulse"></span>
							<span>app.humbled.ideomind.org ↗</span>
						</a>
					</div>

					<!-- Visual Challenge & Hardware Display Preview -->
					<div
						class="rounded-xl p-space-sm bg-surface-container-lowest border border-outline-variant/70 mb-space-md"
					>
						<div class="flex items-center justify-between text-[11px] font-mono-sm text-outline mb-2 px-1">
							<span>
								{transportPreview === 'ble'
									? 'WEB BLUETOOTH -> ESP32 -> DABAO UART2'
									: 'HOST USB CDC-ACM -> DABAO XOUS'}
							</span>
							<span class="text-primary">1P* DIGEST BOUND</span>
						</div>

						<div
							class="oled-glass p-space-md rounded-lg border border-primary/25 font-mono-sm text-mono-sm text-primary tracking-wide relative overflow-hidden"
						>
							<div class="flex items-center justify-between border-b border-primary/30 pb-1.5 mb-2.5">
								<span class="font-bold flex items-center gap-1.5 text-[11px]">
									<span class="w-1.5 h-1.5 bg-primary rounded-full animate-pulse"></span>
									{transportPreview === 'ble' ? 'BLE-GATT // Humbled-ESP32-BLE' : 'USB-C // BAOCHIP-DABAO'}
								</span>
								<span class="text-[10px] text-secondary">SSH-ED25519</span>
							</div>

							<div class="space-y-1.5">
								<div class="text-[11px] text-on-surface-variant flex justify-between gap-2">
									<span>TARGET HOST:</span>
									<span class="text-on-surface font-semibold truncate">bastion.prod.ideo.org:22</span>
								</div>
								<div class="text-[11px] text-on-surface-variant flex justify-between gap-2">
									<span>CHALLENGE HASH:</span>
									<span class="text-primary font-mono-sm">SHA256:7492-AX99-B81E</span>
								</div>
								<div class="text-[11px] text-on-surface-variant flex justify-between gap-2">
									<span>MONOTONIC OWC:</span>
									<span class="text-secondary font-mono-sm">#{replayCounter}</span>
								</div>
							</div>

							<!-- Interactive Approval Simulation -->
							<div
								class="mt-3 p-2.5 rounded-lg border flex items-center justify-between gap-2 transition-all {approved
									? 'bg-primary/15 border-primary'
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
										{approved ? '1P* + Dabao Silicon Signed [AUTHORIZED]' : 'Approve 1P* challenge to sign'}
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
					{#key transportPreview}
						<div
							in:fade={{ duration: 180 }}
							class="bg-surface-container-lowest rounded-lg p-space-sm border border-outline-variant/40 font-mono-sm text-[12px] space-y-1 text-on-surface-variant"
						>
							<div class="flex items-center justify-between text-outline text-[10px]">
								<span>HOST TERMINAL STREAM</span>
								<span class="text-primary">NATIVE IDENTITYAGENT</span>
							</div>
							<div class="text-on-surface truncate">
								<span class="text-primary">workstation:~$</span> ssh humbled-target whoami
							</div>
							<div class="text-secondary text-[11px] truncate">
								{transportPreview === 'ble'
									? '[humbled-agent] Opening https://app.humbled.ideomind.org/sign#req=...'
									: '[humbled-agent] Relaying HMBL frame to Baochip Dabao over USB CDC-ACM'}
							</div>
							<div class="text-primary text-[11px] font-medium">
								{#if approved}
									[✓ Single-use ssh-ed25519 signature verified: SHA256:4f8a...9c2e]
								{:else}
									[✓ Enclave Ready: awaiting explicit 1P* human consent]
								{/if}
							</div>
						</div>
					{/key}
				</div>
			</div>
		</div>
	</div>
</section>
