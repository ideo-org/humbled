<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import {
		BLE_SERVICE_UUID,
		buildPasteFallbackString,
		connectPhysicalBleBridge,
		isWebBluetoothAvailable,
		parseSignFragment,
		type BleDeviceSession
	} from '../../lib/ble/transport';

	let reqId = $state('');
	let token = $state('');
	let localPort = $state('9999');

	let mode = $state<'device' | 'simulator'>('simulator');
	let bleSession = $state<BleDeviceSession | null>(null);
	let keyFingerprint = $state('unknown');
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

	onMount(async () => {
		const parsed = parseSignFragment(window.location.hash);
		if (parsed) {
			reqId = parsed.reqId;
			token = parsed.token;
			localPort = parsed.localPort;
			// Scrub fragment from URL bar immediately so token is not left in history
			history.replaceState(null, '', window.location.pathname);
			await refreshPendingMetadata();
		} else {
			statusMessage = 'No active #req=<id>&tok=<token> fragment found in URL.';
		}

		timer = setInterval(() => {
			if (!completed && !cancelled && remainingSecs > 0) {
				remainingSecs -= 1;
				if (remainingSecs === 0) {
					errorMessage = 'Pending request expired.';
					clearSensitiveState();
				}
			}
		}, 1000);
	});

	onDestroy(() => {
		if (timer) clearInterval(timer);
		bleSession?.disconnect();
		clearSensitiveState();
	});

	function clearSensitiveState() {
		token = '';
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
				}
			}
		} catch {
			// Local server may be blocked; paste fallback still works
		}
	}

	async function handleConnectDevice() {
		errorMessage = '';
		if (isWebBluetoothAvailable() && mode === 'device') {
			try {
				bleSession = await connectPhysicalBleBridge();
				statusMessage = `Connected to ${bleSession.deviceName} (${BLE_SERVICE_UUID})`;
				return;
			} catch (err) {
				errorMessage = err instanceof Error ? err.message : String(err);
				return;
			}
		}
		mode = 'simulator';
		bleSession = {
			mode: 'simulator',
			deviceName: 'Simulated ESP32 BLE Bridge (Baochip-1x)',
			disconnect: () => {}
		};
		statusMessage = 'Connected to Simulated ESP32 BLE Bridge.';
	}

	async function submitSignatureBytes(sigBytes: Uint8Array) {
		submitting = true;
		errorMessage = '';
		pasteString = '';
		try {
			const sigB64 = btoa(String.fromCharCode(...sigBytes));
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

	async function handleSimulatorApprove() {
		if (!reqId) return;
		errorMessage = '';
		// In simulator mode, request signature from local simulator signer or test driver hook
		const testSigHook = (window as unknown as { __humbledSimSign?: () => Promise<string> })
			.__humbledSimSign;
		if (typeof testSigHook === 'function') {
			const b64 = await testSigHook();
			const bin = atob(b64);
			const bytes = new Uint8Array(bin.length);
			for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
			await submitSignatureBytes(bytes);
			return;
		}
		statusMessage = 'Simulator BLE bridge ready — use physical/simulated signer session or E2E driver.';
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
		content="default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; connect-src 'self' http://127.0.0.1:*; object-src 'none'; base-uri 'none';"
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
		<div class="grid grid-cols-2 gap-3 text-sm">
			<div>
				<span class="text-slate-500">Request ID:</span>
				<code data-testid="req-id" class="ml-1 font-mono font-semibold">{reqId || 'none'}</code>
			</div>
			<div>
				<span class="text-slate-500">Expires in:</span>
				<span data-testid="expiry-secs" class="ml-1 font-mono font-semibold">{remainingSecs}s</span>
			</div>
			<div class="col-span-2">
				<span class="text-slate-500">Key Fingerprint:</span>
				<code class="ml-1 font-mono text-xs">{keyFingerprint}</code>
			</div>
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
					onclick={handleSimulatorApprove}
					disabled={submitting}
					class="rounded-lg bg-emerald-600 px-4 py-2 text-sm font-medium text-white hover:bg-emerald-500 disabled:opacity-50"
				>
					Approve & Sign over BLE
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
		<span>Origin: humble.ideomind.org</span>
	</footer>
</main>
