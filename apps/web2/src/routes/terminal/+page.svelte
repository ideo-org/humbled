<script lang="ts">
	import { onDestroy, onMount, tick } from 'svelte';
	import { fade, fly } from 'svelte/transition';
	import ChallengeGrid from '#lib/components/ChallengeGrid.svelte';
	import DirectionPad from '#lib/components/DirectionPad.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import WindowFrame from '#lib/components/WindowFrame.svelte';
	import { bytesToBase64 } from '#lib/ble/transport.js';
	import { startAdminSession } from '#lib/stores/api.js';
	import { ChallengeStore } from '#lib/stores/challenge.svelte.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import { relayStore } from '#lib/stores/relay.svelte.js';
	import { WASM_OP, wasmEnclave } from '#lib/stores/wasm.svelte.js';

	type LineKind = 'cmd' | 'debug' | 'auth' | 'success' | 'error' | 'info' | 'url';

	interface TermLine {
		id: number;
		kind: LineKind;
		text: string;
	}

	const store = new ChallengeStore();

	let lines = $state<TermLine[]>([]);
	let nextLineId = 1;
	let cmdInput = $state('');
	let running = $state(false);
	let bleSigning = $state(false);
	let authActive = $state(false);
	let activeReqId = $state('');
	let activeDigest = $state('');
	let activePayloadB64 = $state('');
	let activeTargetHost = $state('humbled');
	let lastSignatureHex = $state<string | null>(null);
	let handledStatus = $state<string>('Idle');
	let terminalBodyEl: HTMLDivElement | undefined = $state();
	let inputEl: HTMLInputElement | undefined = $state();

	// Optional drag state for the maximized 1P* authorization overlay
	let dragOffset = $state({ x: 0, y: 0 });
	let dragging = $state(false);
	let dragStart = { x: 0, y: 0 };

	function startDrag(e: PointerEvent) {
		if ((e.target as HTMLElement).closest('button')) return;
		dragging = true;
		dragStart = { x: e.clientX - dragOffset.x, y: e.clientY - dragOffset.y };
		(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
	}

	function onDragMove(e: PointerEvent) {
		if (!dragging) return;
		dragOffset = { x: e.clientX - dragStart.x, y: e.clientY - dragStart.y };
	}

	function stopDrag() {
		dragging = false;
	}

	function closeAuthOverlay() {
		if (store.status === 'Challenging') {
			void store.cancel();
		}
		authActive = false;
		dragOffset = { x: 0, y: 0 };
	}

	const transportLabel = $derived.by(() => {
		switch (deviceStore.mode) {
			case 'ble':
				return `Web Bluetooth (${deviceStore.bleSession?.deviceName ?? 'ESP32 Bridge'})`;
			case 'local':
				return 'Baochip USB-C Hardware';
			case 'simulator':
				return 'Baochip Simulator';
			case 'wasm':
				return 'In-Browser WASM Enclave';
			default:
				return 'Disconnected (auto-WASM)';
		}
	});

	const keyFingerprint = $derived(
		deviceStore.fingerprint || 'SHA256:HumbledEd25519DemoKey000000000000000000'
	);

	function pushLine(kind: LineKind, text: string) {
		lines = [...lines, { id: nextLineId++, kind, text }];
		void tick().then(() => {
			if (terminalBodyEl) {
				terminalBodyEl.scrollTop = terminalBodyEl.scrollHeight;
			}
		});
	}

	function randomHex(bytes: number): string {
		const arr = new Uint8Array(bytes);
		crypto.getRandomValues(arr);
		return Array.from(arr, (b) => b.toString(16).padStart(2, '0')).join('');
	}

	async function buildMockSshPayload(host: string): Promise<{ digest: string; b64: string; reqId: string }> {
		const nonce = randomHex(16);
		const msg = `SSH_AGENTC_SIGN_REQUEST|host=${host}|user=hiro|nonce=${nonce}|ts=${Date.now()}`;
		const bytes = new TextEncoder().encode(msg);
		const hashBuf = await crypto.subtle.digest('SHA-256', bytes);
		const digest = Array.from(new Uint8Array(hashBuf), (b) => b.toString(16).padStart(2, '0')).join('');
		return {
			digest,
			b64: bytesToBase64(bytes),
			reqId: `req-${randomHex(16)}`
		};
	}

	function delay(ms: number): Promise<void> {
		return new Promise((resolve) => setTimeout(resolve, ms));
	}

	async function runSshFlow(host = 'humbled') {
		if (running || bleSigning) return;
		running = true;
		authActive = false;
		dragOffset = { x: 0, y: 0 };
		lastSignatureHex = null;
		handledStatus = 'Idle';
		activeTargetHost = host;
		store.clearTimers();

		const { digest, b64, reqId } = await buildMockSshPayload(host);
		activeReqId = reqId;
		activeDigest = digest;
		activePayloadB64 = b64;

		pushLine('cmd', `hiro@macbook ~ % ssh -vv ${host}`);
		await delay(80);
		pushLine('debug', 'OpenSSH_9.8p1, LibreSSL 3.3.6');
		pushLine('debug', `debug1: Connecting to ${host} [198.51.100.42] port 22.`);
		pushLine('debug', 'debug1: Connection established.');
		await delay(90);
		pushLine('debug', `debug1: identity file ~/.ssh/id_ed25519_humbled type 3`);
		pushLine('debug', `debug1: Offering public key: ${keyFingerprint} ED25519 agent`);
		pushLine('debug', 'debug1: Server accepts key: ssh-ed25519 (agent)');
		await delay(90);
		pushLine('debug', `debug2: sign_and_send_pubkey: requesting signature via ${transportLabel}`);
		pushLine('auth', '');
		pushLine('auth', '================================================================================');
		pushLine('auth', '[HUMBLED AUTH] Visual Challenge Authorization Required for SSH Signing!');
		pushLine('auth', `[HUMBLED AUTH] Correlation ID:   ${reqId}`);
		pushLine('auth', `[HUMBLED AUTH] Key Fingerprint:  ${keyFingerprint}`);
		pushLine('auth', `[HUMBLED AUTH] Payload Digest:   ${digest}`);

		try {
			if (deviceStore.mode === 'local' || deviceStore.mode === 'simulator') {
				const res = await startAdminSession(60, relayStore.apiBase);
				if (!res.ok || !res.data?.session_id) {
					pushLine('error', `[HUMBLED AUTH] Relay error: ${res.error ?? 'Failed to start hardware session'}`);
					running = false;
					return;
				}
				if (res.data.device_code) {
					pushLine('auth', `[HUMBLED AUTH] One-Time Device Code: ${res.data.device_code} (expires in 60s)`);
				}
				pushLine('url', `  ==> ${window.location.origin}/oauth/device?session=${res.data.session_id}`);
				store.apiBase = relayStore.apiBase;
				await store.loadSession(res.data.session_id);
				authActive = true;
			} else {
				// BLE or WASM or Disconnected (auto-connect WASM for 1P* challenge)
				if (deviceStore.mode === 'disconnected') {
					pushLine('info', '[HUMBLED AUTH] No hardware attached — initializing in-browser WASM enclave...');
					const ok = await deviceStore.connectWasm();
					if (!ok) {
						pushLine('error', `[HUMBLED AUTH] WASM init failed: ${deviceStore.error ?? 'Unknown error'}`);
						running = false;
						return;
					}
				}
				if (deviceStore.mode === 'ble') {
					if (!deviceStore.bleSession?.callHmbl) {
						pushLine('error', '[HUMBLED AUTH] Connected BLE session does not support on-chip 1P* HMBL control.');
						running = false;
						return;
					}
					pushLine('url', `  ==> https://app.humbled.ideomind.org/sign#req=${reqId}`);
					pushLine('info', '[HUMBLED AUTH] Web Bluetooth bridge active — starting on-chip 1P* session on Baochip.');
					const beginRes = await deviceStore.bleSession.callHmbl(WASM_OP.BEGIN_SIGNING_REQUEST, {
						payload_digest: digest,
						payload_len: b64.length,
						key_type: 'ssh-ed25519',
						timeout_secs: 60,
						key_fingerprint: keyFingerprint || undefined,
						correlation_id: reqId
					});
					const sessionId =
						beginRes.ok && typeof beginRes.json?.session_id === 'string'
							? beginRes.json.session_id
							: '';
					if (!sessionId) {
						const errMsg =
							(typeof beginRes.json?.error === 'string' && beginRes.json.error) ||
							beginRes.bodyText ||
							'Baochip did not return a valid 1P* session_id.';
						pushLine('error', `[HUMBLED AUTH] ${errMsg}`);
						running = false;
						return;
					}
					store.apiBase = undefined;
					await store.loadSession(sessionId);
					authActive = true;
				} else {
					pushLine('url', `  ==> ${window.location.origin}/sandbox#req=${reqId}`);
					const res = await wasmEnclave.issueDemoSession<{ session_id: string; device_code?: string }>(
						digest,
						60
					);
					if (!res.ok || !res.data?.session_id) {
						pushLine('error', `[HUMBLED AUTH] Enclave error: ${res.error ?? 'Could not issue 1P* session'}`);
						running = false;
						return;
					}
					store.apiBase = undefined;
					await store.loadSession(res.data.session_id);
					authActive = true;
				}
			}
		} catch (err) {
			pushLine('error', `[HUMBLED AUTH] Error: ${err instanceof Error ? err.message : String(err)}`);
		} finally {
			running = false;
		}
	}

	async function completeBleSign() {
		if (deviceStore.mode !== 'ble' || !deviceStore.bleSession) return;
		bleSigning = true;
		pushLine('auth', '[HUMBLED AUTH] 1P* authorized! Requesting Ed25519 signature over Web Bluetooth...');
		try {
			const sigBytes = await deviceStore.bleSession.signPayload({
				reqId: activeReqId,
				keyFingerprint,
				payloadDigest: activeDigest,
				dataToSignB64: activePayloadB64
			});
			const sigHex = Array.from(sigBytes.slice(0, 16), (b) => b.toString(16).padStart(2, '0')).join('');
			lastSignatureHex = `${sigHex}… (${sigBytes.length} bytes)`;
			pushLine('success', `[HUMBLED AUTH] Hardware BLE signature received (${sigBytes.length} bytes): ${sigHex}...`);
			pushLine('debug', `debug1: Authentication succeeded (publickey).`);
			pushLine('success', `Authenticated to ${activeTargetHost} ([198.51.100.42]:22) using "publickey".`);
			pushLine('info', `Welcome to ${activeTargetHost}-enclave (Baochip Dabao Ed25519 verified).`);
		} catch (err) {
			pushLine('error', `[HUMBLED AUTH] BLE signing failed: ${err instanceof Error ? err.message : String(err)}`);
			pushLine('error', 'Permission denied (publickey).');
		} finally {
			bleSigning = false;
		}
	}

	$effect(() => {
		const status = store.status;
		if (!authActive || status === handledStatus) return;
		if (status === 'Authorized') {
			handledStatus = status;
			if (deviceStore.mode === 'ble' && deviceStore.bleSession) {
				void completeBleSign();
			} else {
				pushLine('success', '[HUMBLED AUTH] 1P* visual challenge verified! Signature returned to OpenSSH.');
				pushLine('debug', 'debug1: Authentication succeeded (publickey).');
				pushLine('success', `Authenticated to ${activeTargetHost} ([198.51.100.42]:22) using "publickey".`);
				pushLine('info', `Welcome to ${activeTargetHost}-enclave (${transportLabel}).`);
			}
		} else if (status === 'Failed') {
			handledStatus = status;
			pushLine('error', '[HUMBLED AUTH] Visual challenge failed: authorization denied.');
			pushLine('error', 'Permission denied (publickey).');
		} else if (status === 'Expired') {
			handledStatus = status;
			pushLine('error', '[HUMBLED AUTH] Visual challenge session expired (60s limit).');
			pushLine('error', 'Permission denied (publickey).');
		} else if (status === 'Cancelled') {
			handledStatus = status;
			pushLine('error', '[HUMBLED AUTH] Visual challenge cancelled by user.');
			pushLine('error', 'Permission denied (publickey).');
		}
	});

	async function handleCommandSubmit(e: SubmitEvent) {
		e.preventDefault();
		const raw = cmdInput.trim();
		if (!raw) return;
		cmdInput = '';

		if (raw === 'clear') {
			lines = [];
			authActive = false;
			store.clearTimers();
			return;
		}
		if (raw === 'help') {
			pushLine('cmd', `hiro@macbook ~ % ${raw}`);
			pushLine('info', 'Available commands:');
			pushLine('info', '  ssh -vv humbled     Run simulated OpenSSH handshake + live 1P* auth');
			pushLine('info', '  ssh-add -l          List active Humbled Ed25519 identity');
			pushLine('info', '  clear               Clear terminal output');
			return;
		}
		if (raw === 'ssh-add -l') {
			pushLine('cmd', `hiro@macbook ~ % ${raw}`);
			pushLine('success', `256 ${keyFingerprint} humbled-ed25519 (${transportLabel})`);
			return;
		}
		if (raw.startsWith('ssh')) {
			const parts = raw.split(/\s+/).filter((p) => !p.startsWith('-'));
			const target = parts[1] || 'humbled';
			await runSshFlow(target);
			return;
		}

		pushLine('cmd', `hiro@macbook ~ % ${raw}`);
		pushLine('error', `zsh: command not found: ${raw.split(/\s+/)[0]} (try: ssh -vv humbled, ssh-add -l, help, clear)`);
	}

	onMount(() => {
		pushLine('info', 'Last login: ' + new Date().toUTCString() + ' on ttys001');
		pushLine('info', `Transport: ${transportLabel} — type "help" or run "ssh -vv humbled"`);
		void runSshFlow('humbled');
		inputEl?.focus();
	});

	onDestroy(() => {
		store.clearTimers();
	});
</script>

<svelte:head>
	<title>Terminal.app — Humbled OS</title>
</svelte:head>

<div class="flex-1 min-h-0 flex flex-col gap-4">
	<WindowFrame title="Terminal.app" subtitle="hiro@macbook — -zsh — ssh -vv humbled" badge={transportLabel}>
		{#snippet headerRight()}
			<div class="flex flex-wrap items-center gap-2">
				<button
					type="button"
					onclick={() => void runSshFlow('humbled')}
					disabled={running || bleSigning}
					class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-mono font-semibold bg-primary text-on-primary hover:brightness-110 transition disabled:opacity-50 cursor-pointer"
				>
					<Icon name="terminal" class="w-3.5 h-3.5" />
					<span>Run ssh -vv humbled</span>
				</button>
				<button
					type="button"
					onclick={() => {
						pushLine('cmd', 'hiro@macbook ~ % ssh-add -l');
						pushLine('success', `256 ${keyFingerprint} humbled-ed25519 (${transportLabel})`);
					}}
					class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-mono border border-outline-variant text-on-surface-variant hover:text-on-surface hover:border-outline transition cursor-pointer"
				>
					ssh-add -l
				</button>
				<button
					type="button"
					onclick={() => {
						lines = [];
						authActive = false;
						store.clearTimers();
					}}
					class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-mono border border-outline-variant text-on-surface-variant hover:text-on-surface hover:border-outline transition cursor-pointer"
				>
					Clear
				</button>
			</div>
		{/snippet}

		<div class="w-full">
			<!-- Full-Width macOS Terminal Pane -->
			<div class="w-full rounded-2xl border border-slate-700/80 bg-[#0a0e14] text-slate-200 shadow-2xl overflow-hidden flex flex-col">
				<div class="flex items-center justify-between px-4 py-2.5 bg-[#121821] border-b border-slate-800/90">
					<div class="flex items-center gap-2">
						<span class="w-3 h-3 rounded-full bg-[#ff5f56]"></span>
						<span class="w-3 h-3 rounded-full bg-[#ffbd2e]"></span>
						<span class="w-3 h-3 rounded-full bg-[#27c93f]"></span>
						<span class="ml-2 text-[11px] font-mono text-slate-400">
							hiro@macbook — ssh -vv {activeTargetHost}
						</span>
					</div>
					<span class="text-[10px] font-mono px-2 py-0.5 rounded bg-slate-800 text-emerald-400 border border-slate-700">
						{transportLabel}
					</span>
				</div>

				<div
					bind:this={terminalBodyEl}
					onclick={() => inputEl?.focus()}
					role="presentation"
					class="p-3 sm:p-4 font-mono text-xs leading-relaxed h-[320px] sm:h-[400px] overflow-y-auto overflow-x-hidden space-y-1 cursor-text"
				>
					{#each lines as line (line.id)}
						<div
							class="whitespace-pre-wrap break-all {line.kind === 'cmd'
								? 'text-white font-semibold pt-1'
								: line.kind === 'debug'
									? 'text-slate-400'
									: line.kind === 'auth'
										? 'text-amber-300'
										: line.kind === 'url'
											? 'text-sky-400 underline'
											: line.kind === 'success'
												? 'text-emerald-400 font-semibold'
												: line.kind === 'error'
													? 'text-rose-400 font-semibold'
													: 'text-slate-300'}"
						>
							{line.text || '\u00a0'}
						</div>
					{/each}

					{#if lastSignatureHex}
						<div class="mt-2 px-3 py-2 rounded-lg bg-emerald-950/50 border border-emerald-700/50 text-emerald-300 text-[11px]">
							Ed25519 Signature: {lastSignatureHex}
						</div>
					{/if}
				</div>

				<form
					onsubmit={handleCommandSubmit}
					class="flex items-center gap-2 px-4 py-2.5 bg-[#0e141d] border-t border-slate-800/90 font-mono text-xs"
				>
					<span class="text-emerald-400 shrink-0">hiro@macbook ~ %</span>
					<input
						bind:this={inputEl}
						bind:value={cmdInput}
						type="text"
						placeholder="ssh -vv humbled"
						aria-label="Terminal command input"
						class="flex-1 bg-transparent text-white placeholder:text-slate-600 focus:outline-none"
					/>
				</form>
			</div>
		</div>
	</WindowFrame>
</div>

<!-- Maximized, Center-of-Attention 1P* Authorization Overlay (draggable by titlebar) -->
{#if authActive}
	<div
		transition:fade={{ duration: 150 }}
		class="fixed inset-0 z-50 flex items-center justify-center p-3 sm:p-6 bg-black/65 backdrop-blur-sm"
		role="dialog"
		aria-modal="true"
		aria-label="1P* Authorization Window"
	>
		<div
			in:fly={{ y: 16, duration: 180 }}
			style="transform: translate({dragOffset.x}px, {dragOffset.y}px);"
			class="w-full max-w-4xl max-h-[calc(100dvh-6rem)] overflow-y-auto overflow-x-hidden rounded-2xl border border-outline-variant bg-surface-container-low shadow-2xl flex flex-col"
		>
			<!-- Draggable macOS Window Titlebar -->
			<div
				onpointerdown={startDrag}
				onpointermove={onDragMove}
				onpointerup={stopDrag}
				onpointercancel={stopDrag}
				role="presentation"
				class="flex items-center justify-between gap-3 px-4 py-3 bg-surface-container border-b border-outline-variant/70 cursor-grab active:cursor-grabbing select-none"
			>
				<div class="flex items-center gap-2.5 min-w-0">
					<div class="flex items-center gap-1.5 shrink-0">
						<button
							type="button"
							onclick={closeAuthOverlay}
							aria-label="Close authorization window"
							class="w-3.5 h-3.5 rounded-full bg-[#ff5f56] hover:brightness-110 transition cursor-pointer"
						></button>
						<span class="w-3.5 h-3.5 rounded-full bg-[#ffbd2e]/70"></span>
						<span class="w-3.5 h-3.5 rounded-full bg-[#27c93f]/70"></span>
					</div>
					<div class="min-w-0">
						<p class="text-xs font-mono uppercase tracking-wider text-primary font-semibold truncate">
							1P* Authorization Window — ssh -vv {activeTargetHost}
						</p>
						<p class="text-[11px] font-mono text-on-surface-variant truncate">
							Round {store.round}/{store.totalRounds} · {store.remainingSeconds}s left
						</p>
					</div>
				</div>

				<div class="flex items-center gap-2">
					<span
						class="text-[11px] font-mono px-2.5 py-0.5 rounded-full border {store.status === 'Authorized'
							? 'bg-emerald-500/15 text-emerald-400 border-emerald-500/40'
							: store.status === 'Failed' || store.status === 'Expired'
								? 'bg-error/15 text-error border-error/40'
								: 'bg-primary/15 text-primary border-primary/40'}"
					>
						{bleSigning ? 'BLE Signing…' : store.status}
					</span>
					<button
						type="button"
						onclick={closeAuthOverlay}
						class="px-2.5 py-1 rounded-lg text-xs font-mono border border-outline-variant text-on-surface-variant hover:text-on-surface hover:border-outline transition cursor-pointer"
					>
						{store.status === 'Challenging' ? 'Cancel' : 'Back to Terminal'}
					</button>
				</div>
			</div>

			<div class="p-4 sm:p-6 space-y-5">
				{#if store.status === 'Challenging'}
					<ChallengeGrid
						buckets={store.buckets}
						colorBuckets={store.colorBuckets}
						grid={store.grid}
						colors={store.colors}
					/>

					<DirectionPad
						selectedDirection={store.selectedDirection}
						canSubmit={store.canSubmit}
						isSubmitting={store.isSubmitting}
						onSelect={(d) => store.selectDirection(d)}
						onSubmit={() => void store.submit()}
						onCancel={closeAuthOverlay}
					/>

					{#if store.errorMessage}
						<p class="text-xs font-mono text-error">{store.errorMessage}</p>
					{/if}
				{:else if store.status === 'Authorized'}
					<div class="rounded-xl border border-emerald-500/50 bg-emerald-500/20 p-6 text-center space-y-3">
						<p class="text-base font-semibold text-emerald-400">
							{bleSigning ? 'Signing over Web Bluetooth…' : 'SSH Session Authorized'}
						</p>
						<p class="text-xs font-mono text-on-surface-variant">
							{deviceStore.mode === 'wasm'
								? 'Default WASM demo passphrase is "ha" unless sealed in Onboarding.app.'
								: 'Hardware Ed25519 signature verified.'}
						</p>
						<div class="flex flex-wrap items-center justify-center gap-2 pt-1">
							<button
								type="button"
								onclick={closeAuthOverlay}
								class="px-4 py-2 rounded-lg text-xs font-mono border border-outline-variant text-on-surface hover:border-outline transition cursor-pointer"
							>
								View Terminal Output
							</button>
							<button
								type="button"
								onclick={() => void runSshFlow(activeTargetHost)}
								class="px-4 py-2 rounded-lg text-xs font-mono bg-primary text-on-primary font-semibold cursor-pointer"
							>
								Run Another SSH Attempt
							</button>
						</div>
					</div>
				{:else}
					<div class="rounded-xl border border-error/50 bg-error/20 p-6 text-center space-y-3">
						<p class="text-base font-semibold text-error">Challenge {store.status}</p>
						<div class="flex flex-wrap items-center justify-center gap-2 pt-1">
							<button
								type="button"
								onclick={closeAuthOverlay}
								class="px-4 py-2 rounded-lg text-xs font-mono border border-outline-variant text-on-surface hover:border-outline transition cursor-pointer"
							>
								Back to Terminal
							</button>
							<button
								type="button"
								onclick={() => void runSshFlow(activeTargetHost)}
								class="px-4 py-2 rounded-lg text-xs font-mono bg-primary text-on-primary font-semibold cursor-pointer"
							>
								Retry ssh -vv {activeTargetHost}
							</button>
						</div>
					</div>
				{/if}
			</div>
		</div>
	</div>
{/if}
