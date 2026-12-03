<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import ChallengeGrid from '#lib/components/ChallengeGrid.svelte';
	import DirectionPad from '#lib/components/DirectionPad.svelte';
	import SessionCard from '#lib/components/SessionCard.svelte';
	import { ChallengeStore } from '#lib/stores/challenge.svelte.js';
	import {
		DEFAULT_ESP32_SIM_URL,
		buildPasteFallbackString,
		bytesToBase64,
		connectPhysicalBleBridge,
		connectVirtualBleSimulator,
		isWebBluetoothAvailable,
		parseSignFragment,
		type BleDeviceSession
	} from '../../lib/ble/transport';

	const challengeStore = new ChallengeStore();

	let reqId = $state('');
	let token = $state('');
	let localPort = $state('9999');
	let simUrl = $state(DEFAULT_ESP32_SIM_URL);
	let hasExplicitSim = $state(false);
	let currentOrigin = $state('https://app.humbled.ideomind.org');

	let skip1pProtocol = $state(true);
	let signerSessionId = $state('');
	let autoSignedOnce = $state(false);

	let mode = $state<'device' | 'simulator'>('simulator');
	let bleSession = $state<BleDeviceSession | null>(null);
	let keyFingerprint = $state('unknown');
	let payloadDigest = $state('');
	let dataToSignB64 = $state('');
	let remainingSecs = $state<number>(60);
	let challengeNote = $state('Approve SSH signing request on your Humbled device');
	let statusMessage = $state('Waiting for BLE device connection...');
	let errorMessage = $state('');
	let pasteString = $state('');
	let completed = $state(false);
	let cancelled = $state(false);
	let submitting = $state(false);
	let timer: ReturnType<typeof setInterval> | null = null;

	const localApiBase = $derived(`http://127.0.0.1:${localPort}`);
	const is1pAuthorized = $derived(skip1pProtocol || challengeStore.status === 'Authorized');
	const buildHash = 'v1.1.0-ble';

	async function applyFragmentFromLocation() {
		const rawHash = window.location.hash;
		const parsed = parseSignFragment(rawHash);
		if (parsed) {
			if (bleSession) {
				bleSession.disconnect();
				bleSession = null;
			}
			challengeStore.reset();
			skip1pProtocol = true;
			signerSessionId = '';
			autoSignedOnce = false;
			hasExplicitSim = /(?:^|[#&])sim=/.test(rawHash);
			completed = false;
			cancelled = false;
			submitting = false;
			errorMessage = '';
			pasteString = '';
			keyFingerprint = 'unknown';
			payloadDigest = '';
			dataToSignB64 = '';
			remainingSecs = 60;
			statusMessage = 'Waiting for BLE device connection...';

			reqId = parsed.reqId;
			token = parsed.token;
			localPort = parsed.localPort;
			simUrl = parsed.simUrl;
			// Scrub fragment from URL bar immediately so token is not left in history
			history.replaceState(null, '', window.location.pathname);
			await refreshPendingMetadata();
		} else if (!reqId) {
			statusMessage = 'No active #req=<id>&tok=<token> fragment found in URL.';
		}
	}

	function handleChallengeKeydown(e: KeyboardEvent) {
		if (skip1pProtocol || challengeStore.status !== 'Challenging') return;
		const key = e.key;
		if (key === 'ArrowUp' || key === 'w' || key === 'W') {
			e.preventDefault();
			challengeStore.selectDirection('U');
		} else if (key === 'ArrowDown' || key === 's' || key === 'S') {
			e.preventDefault();
			challengeStore.selectDirection('D');
		} else if (key === 'ArrowLeft' || key === 'a' || key === 'A') {
			e.preventDefault();
			challengeStore.selectDirection('L');
		} else if (key === 'ArrowRight' || key === 'd' || key === 'D') {
			e.preventDefault();
			challengeStore.selectDirection('R');
		} else if (key === 'x' || key === 'X') {
			e.preventDefault();
			challengeStore.selectDirection('S');
		} else if (key === 'Enter' || key === ' ') {
			e.preventDefault();
			if (challengeStore.canSubmit) {
				void challengeStore.submit();
			}
		} else if (key === 'Escape') {
			e.preventDefault();
			void handleCancel();
		}
	}

	$effect(() => {
		if (
			!skip1pProtocol &&
			challengeStore.status === 'Authorized' &&
			bleSession &&
			!autoSignedOnce &&
			!completed &&
			!cancelled &&
			!submitting
		) {
			autoSignedOnce = true;
			void handleApproveAndSign();
		}
	});

	onMount(() => {
		currentOrigin = window.location.origin;
		void applyFragmentFromLocation();

		const onHashChange = () => {
			void applyFragmentFromLocation();
		};
		window.addEventListener('hashchange', onHashChange);
		window.addEventListener('keydown', handleChallengeKeydown);

		timer = setInterval(() => {
			if (!completed && !cancelled && remainingSecs > 0) {
				remainingSecs -= 1;
				if (remainingSecs === 0) {
					errorMessage = 'Pending request expired.';
					clearSensitiveState();
				}
			}
		}, 1000);

		return () => {
			window.removeEventListener('hashchange', onHashChange);
			window.removeEventListener('keydown', handleChallengeKeydown);
		};
	});

	onDestroy(() => {
		if (timer) clearInterval(timer);
		challengeStore.destroy();
		bleSession?.disconnect();
		clearSensitiveState();
	});

	function clearSensitiveState() {
		token = '';
		dataToSignB64 = '';
	}

	async function refreshPendingMetadata() {
		if (!reqId) return;
		try {
			const res = await fetch(`${localApiBase}/api/v1.1/pending?req=${encodeURIComponent(reqId)}`);
			if (res.ok) {
				const json = await res.json();
				if (json.ok) {
					keyFingerprint = json.key_fingerprint || keyFingerprint;
					if (typeof json.remaining_secs === 'number') {
						remainingSecs = json.remaining_secs;
					}
					if (typeof json.payload_digest === 'string') {
						payloadDigest = json.payload_digest;
					}
					if (typeof json.data_to_sign_b64 === 'string') {
						dataToSignB64 = json.data_to_sign_b64;
					}
					if (typeof json.skip_1p_protocol === 'boolean') {
						skip1pProtocol = json.skip_1p_protocol;
					}
					if (typeof json.session_id === 'string' && json.session_id) {
						signerSessionId = json.session_id;
					}
					const hasSimHook =
						typeof (window as unknown as { __humbledSimSign?: unknown }).__humbledSimSign ===
						'function';
					if (!hasExplicitSim && !hasSimHook && isWebBluetoothAvailable() && !bleSession) {
						mode = 'device';
						statusMessage = skip1pProtocol
							? 'Ready to pair with physical ESP32 BLE Bridge.'
							: '1) Connect physical ESP32 BLE Bridge & 2) Solve 1P* visual challenge.';
					}
					if (!skip1pProtocol && signerSessionId && challengeStore.status === 'Idle') {
						challengeStore.apiBase = localApiBase;
						await challengeStore.loadSession(signerSessionId);
					}
				}
			}
		} catch {
			// Local server may be blocked; paste fallback still works
		}
	}

	function selectMode(next: 'device' | 'simulator') {
		if (bleSession) {
			bleSession.disconnect();
			bleSession = null;
		}
		mode = next;
		errorMessage = '';
		statusMessage =
			next === 'device'
				? 'Ready to pair with physical ESP32 (XX5R69 30-pin BLE Bridge).'
				: 'Ready to connect to ESP32 Virtual BLE Emulator.';
	}

	async function handleConnectDevice() {
		errorMessage = '';
		if (mode === 'device') {
			try {
				statusMessage = 'Opening browser Bluetooth chooser...';
				bleSession = await connectPhysicalBleBridge();
				statusMessage = bleSession.dabaoOnline
					? `Connected to ${bleSession.deviceName} (Dabao READY)`
					: `Connected to ${bleSession.deviceName} (${bleSession.statusText})`;
			} catch (err) {
				errorMessage = err instanceof Error ? err.message : String(err);
				statusMessage = 'BLE connection failed or cancelled.';
			}
			return;
		}

		bleSession = await connectVirtualBleSimulator(simUrl);
		statusMessage = `Connected to ${bleSession.deviceName} (${bleSession.statusText}).`;
	}

	async function submitSignatureBytes(sigBytes: Uint8Array) {
		submitting = true;
		errorMessage = '';
		pasteString = '';
		try {
			const sigB64 = bytesToBase64(sigBytes);
			const res = await fetch(`${localApiBase}/api/v1.1/sign-result`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					req_id: reqId,
					token,
					signature_b64: sigB64
				})
			});
			const data = await res.json().catch(() => ({}));
			if (!res.ok || !data.ok) {
				throw new Error(data.error || `Local server rejected result (${res.status})`);
			}
			completed = true;
			statusMessage = 'Authorized & delivered signature to local Humbled agent.';
			clearSensitiveState();
		} catch (err) {
			// Local server unreachable -> generate single-use paste fallback string
			pasteString = await buildPasteFallbackString(reqId, sigBytes);
			statusMessage =
				'Local agent server unreachable. Copy the paste fallback string below and run `humbled paste`.';
			errorMessage = err instanceof Error ? err.message : String(err);
			clearSensitiveState();
		} finally {
			submitting = false;
		}
	}

	async function handleApproveAndSign() {
		if (!reqId) return;
		if (!is1pAuthorized) {
			errorMessage = 'Complete the 1P* visual challenge before signing over BLE.';
			return;
		}
		if (!bleSession) {
			errorMessage = 'Connect a BLE bridge or emulator first.';
			return;
		}
		submitting = true;
		errorMessage = '';
		try {
			if (bleSession.mode === 'device' && !dataToSignB64) {
				await refreshPendingMetadata();
				if (!dataToSignB64) {
					throw new Error(
						`Pending SSH challenge not found on ${localApiBase}. Check agent port and expiry.`
					);
				}
			}
			if (bleSession.mode === 'device') {
				statusMessage = 'Signing SSH challenge on Baochip Dabao over BLE...';
			}
			const sigBytes = await bleSession.signPayload({
				reqId,
				keyFingerprint,
				payloadDigest,
				dataToSignB64
			});
			await submitSignatureBytes(sigBytes);
		} catch (err) {
			errorMessage = err instanceof Error ? err.message : String(err);
			if (bleSession.mode === 'device') {
				statusMessage = 'Hardware BLE signing failed.';
			}
			submitting = false;
		}
	}

	async function handleCancel() {
		cancelled = true;
		await challengeStore.cancel();
		bleSession?.disconnect();
		clearSensitiveState();
		statusMessage = 'Signing request cancelled. No secrets retained.';
	}
</script>

<svelte:head>
	<title>Humbled v1.1.0 — BLE Signing Approval</title>
	<meta
		http-equiv="content-security-policy"
		content="default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; connect-src 'self' http://127.0.0.1:* http://localhost:* ws://127.0.0.1:* ws://localhost:*; object-src 'none'; base-uri 'none'; form-action 'none';"
	/>
</svelte:head>

<main class="mx-auto max-w-2xl px-6 py-10 space-y-6">
	<header class="flex items-center justify-between border-b border-slate-200 pb-4">
		<div>
			<h1 class="text-2xl font-bold tracking-tight text-slate-900">Humbled BLE Signer</h1>
			<p class="text-xs text-slate-500">
				Untrusted browser relay — device authorizes, SSH server verifies.
			</p>
		</div>
		<span
			data-testid="mode-badge"
			class="rounded-full px-3 py-1 text-xs font-semibold uppercase tracking-wide {mode === 'device'
				? 'bg-emerald-100 text-emerald-800'
				: 'bg-amber-100 text-amber-800'}"
		>
			{mode === 'device' ? 'Device' : 'Simulator'}
		</span>
	</header>

	<section class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm space-y-3">
		<div class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 pb-3">
			<div class="inline-flex rounded-lg border border-slate-200 p-0.5 text-xs font-medium">
				<button
					type="button"
					data-testid="mode-simulator-btn"
					onclick={() => selectMode('simulator')}
					class="rounded-md px-3 py-1 transition-colors {mode === 'simulator'
						? 'bg-slate-900 text-white'
						: 'text-slate-600 hover:bg-slate-100'}"
				>
					ESP32 BLE Emulator
				</button>
				<button
					type="button"
					data-testid="mode-device-btn"
					onclick={() => selectMode('device')}
					disabled={!isWebBluetoothAvailable()}
					class="rounded-md px-3 py-1 transition-colors disabled:opacity-40 {mode === 'device'
						? 'bg-emerald-700 text-white'
						: 'text-slate-600 hover:bg-slate-100'}"
				>
					Physical BLE (XX5R69)
				</button>
			</div>
			<span class="text-[11px] font-mono text-slate-500">
				Pairing: Open (M0 Bring-Up)
			</span>
		</div>

		<div class="grid grid-cols-2 gap-3 text-sm">
			<div>
				<span class="text-slate-500">Request ID:</span>
				<code data-testid="req-id" class="ml-1 font-mono font-semibold break-all">{reqId || 'none'}</code>
			</div>
			<div>
				<span class="text-slate-500">Expires in:</span>
				<span data-testid="expiry-secs" class="ml-1 font-mono font-semibold">{remainingSecs}s</span>
			</div>
			<div class="col-span-2">
				<span class="text-slate-500">Key Fingerprint:</span>
				<code class="ml-1 font-mono text-xs">{keyFingerprint}</code>
			</div>
			{#if payloadDigest}
				<div class="col-span-2">
					<span class="text-slate-500">Payload SHA-256:</span>
					<code data-testid="payload-digest" class="ml-1 font-mono text-xs break-all">{payloadDigest}</code>
				</div>
			{/if}
			<div class="col-span-2 text-slate-700">{challengeNote}</div>
		</div>

		<div class="flex flex-wrap gap-3 pt-2">
			<button
				type="button"
				data-testid="connect-device-btn"
				onclick={handleConnectDevice}
				disabled={completed || cancelled}
				class="rounded-lg bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-50"
			>
				Connect device
			</button>

			{#if bleSession && !completed && !cancelled}
				<button
					type="button"
					data-testid="approve-ble-btn"
					onclick={handleApproveAndSign}
					disabled={submitting || !is1pAuthorized}
					class="rounded-lg bg-emerald-600 px-4 py-2 text-sm font-medium text-white hover:bg-emerald-500 disabled:opacity-50"
				>
					{is1pAuthorized ? 'Approve & Sign over BLE' : 'Complete 1P* Challenge First'}
				</button>
			{/if}

			<button
				type="button"
				data-testid="cancel-btn"
				onclick={handleCancel}
				disabled={completed || cancelled}
				class="rounded-lg border border-slate-300 px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 disabled:opacity-50"
			>
				Cancel
			</button>
		</div>
	</section>

	{#if !skip1pProtocol && !completed && !cancelled}
		<section
			data-testid="v11-1p-challenge-section"
			class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 text-on-surface space-y-5 shadow-lg"
		>
			<div class="flex flex-wrap items-center justify-between gap-2 border-b border-outline-variant/40 pb-3">
				<div class="flex items-center gap-2">
					<span class="inline-flex h-2 w-2 rounded-full {is1pAuthorized ? 'bg-emerald-400' : 'bg-primary animate-pulse'}"></span>
					<span class="text-xs font-mono font-semibold uppercase tracking-wider text-primary">
						1P* Visual Challenge Protocol
					</span>
				</div>
				<span class="text-[11px] font-mono text-on-surface-variant">
					{challengeStore.status === 'Challenging'
						? `Round ${challengeStore.round} of ${challengeStore.totalRounds}`
						: `Status: ${challengeStore.status}`}
				</span>
			</div>

			{#if challengeStore.status === 'Loading'}
				<div class="py-8 text-center text-xs font-mono text-on-surface-variant">
					Loading 1P* visual challenge from Humbled enclave...
				</div>
			{:else if challengeStore.status === 'Challenging'}
				<SessionCard
					sessionId={challengeStore.sessionId || signerSessionId}
					fingerprint={challengeStore.fingerprint || keyFingerprint}
					digest={challengeStore.digest || payloadDigest}
					remainingSeconds={challengeStore.remainingSeconds}
					urgency={challengeStore.timerUrgency}
					round={challengeStore.round}
					totalRounds={challengeStore.totalRounds}
					status={challengeStore.status}
					deviceCode={challengeStore.deviceCode}
				/>

				<ChallengeGrid buckets={challengeStore.buckets} legend={challengeStore.legend} />

				{#if challengeStore.errorMessage}
					<div class="rounded-lg border border-amber-500/40 bg-amber-500/10 px-4 py-2.5 text-xs font-mono text-amber-300">
						{challengeStore.errorMessage}
					</div>
				{/if}

				<DirectionPad
					selectedDirection={challengeStore.selectedDirection}
					canSubmit={challengeStore.canSubmit}
					isSubmitting={challengeStore.isSubmitting}
					onSelect={(dir) => challengeStore.selectDirection(dir)}
					onSubmit={() => challengeStore.submit()}
					onCancel={() => handleCancel()}
				/>
			{:else if challengeStore.status === 'Authorized'}
				<div class="rounded-lg border border-emerald-500/40 bg-emerald-500/10 px-4 py-3 text-xs font-mono text-emerald-300">
					1P* visual challenge authorized! {bleSession
						? 'Signing SSH payload via BLE...'
						: 'Click "Connect device" above to sign via Humbled-ESP32-BLE.'}
				</div>
			{:else if challengeStore.errorMessage || challengeStore.status === 'Failed' || challengeStore.status === 'Expired' || challengeStore.status === 'Error'}
				<div class="rounded-lg border border-rose-500/40 bg-rose-500/10 px-4 py-3 text-xs font-mono text-rose-300">
					1P* challenge {challengeStore.status.toLowerCase()}: {challengeStore.errorMessage || 'Authorization denied. Re-run ssh humbled to start a new session.'}
				</div>
			{/if}
		</section>
	{/if}

	<section class="rounded-lg bg-slate-50 p-4 text-sm space-y-2 border border-slate-200">
		<div data-testid="status-msg" class="font-medium text-slate-800">{statusMessage}</div>
		{#if errorMessage}
			<div data-testid="error-msg" class="text-xs text-rose-700">{errorMessage}</div>
		{/if}
	</section>

	{#if pasteString}
		<section
			data-testid="paste-fallback-box"
			class="rounded-xl border border-amber-300 bg-amber-50 p-5 space-y-3"
		>
			<h2 class="text-sm font-semibold text-amber-900">Paste Fallback Required</h2>
			<p class="text-xs text-amber-800">
				Run this command in your terminal to complete SSH login:
			</p>
			<pre
				data-testid="paste-string"
				class="overflow-x-auto rounded bg-white p-3 font-mono text-xs text-slate-900 border border-amber-200 select-all"
			>{pasteString}</pre>
			<code class="block text-xs text-amber-900">humbled paste "{pasteString}"</code>
		</section>
	{/if}

	<footer class="pt-4 text-xs text-slate-400 flex justify-between">
		<span>Build: {buildHash}</span>
		<span>Origin: {currentOrigin}</span>
	</footer>
</main>
