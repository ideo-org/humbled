<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import {
		BLE_SERVICE_UUID,
		DEFAULT_ESP32_SIM_URL,
		buildPasteFallbackString,
		bytesToBase64,
		connectPhysicalBleBridge,
		connectVirtualBleSimulator,
		isWebBluetoothAvailable,
		parseSignFragment,
		type BleDeviceSession
	} from '../../lib/ble/transport';

	let reqId = $state('');
	let token = $state('');
	let localPort = $state('9999');
	let simUrl = $state(DEFAULT_ESP32_SIM_URL);
	let currentOrigin = $state('https://humble.ideomind.org');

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
	const buildHash = 'v1.1.0-ble';

	async function applyFragmentFromLocation() {
		const parsed = parseSignFragment(window.location.hash);
		if (parsed) {
			if (bleSession) {
				bleSession.disconnect();
				bleSession = null;
			}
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

	onMount(() => {
		currentOrigin = window.location.origin;
		void applyFragmentFromLocation();

		const onHashChange = () => {
			void applyFragmentFromLocation();
		};
		window.addEventListener('hashchange', onHashChange);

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
		};
	});

	onDestroy(() => {
		if (timer) clearInterval(timer);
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
				bleSession = await connectPhysicalBleBridge();
				statusMessage = `Connected to ${bleSession.deviceName} (${BLE_SERVICE_UUID})`;
			} catch (err) {
				errorMessage = err instanceof Error ? err.message : String(err);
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
		if (!bleSession) {
			errorMessage = 'Connect a BLE bridge or emulator first.';
			return;
		}
		submitting = true;
		errorMessage = '';
		try {
			const sigBytes = await bleSession.signPayload({
				reqId,
				keyFingerprint,
				payloadDigest,
				dataToSignB64
			});
			await submitSignatureBytes(sigBytes);
		} catch (err) {
			errorMessage = err instanceof Error ? err.message : String(err);
			submitting = false;
		}
	}

	function handleCancel() {
		cancelled = true;
		bleSession?.disconnect();
		clearSensitiveState();
		statusMessage = 'Signing request cancelled. No secrets retained.';
	}
</script>

<svelte:head>
	<title>Humbled v1.1.0 — BLE Signing Approval</title>
	<meta
		http-equiv="content-security-policy"
		content="default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; connect-src 'self' http://127.0.0.1:*; object-src 'none'; base-uri 'none'; form-action 'none';"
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
					disabled={submitting}
					class="rounded-lg bg-emerald-600 px-4 py-2 text-sm font-medium text-white hover:bg-emerald-500 disabled:opacity-50"
				>
					Approve &amp; Sign over BLE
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
