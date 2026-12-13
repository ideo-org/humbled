<script lang="ts">
	import { onMount } from 'svelte';
	import { fade, fly, slide } from 'svelte/transition';
	import { cubicOut } from 'svelte/easing';
	import ChallengeGrid from '#lib/components/ChallengeGrid.svelte';
	import DirectionPad from '#lib/components/DirectionPad.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import PassphraseRoundHint from '#lib/components/PassphraseRoundHint.svelte';
	import WindowFrame from '#lib/components/WindowFrame.svelte';
	import {
		base64ToBytes,
		buildPasteFallbackString,
		bytesToBase64,
		connectVirtualBleSimulator,
		DEFAULT_ESP32_SIM_URL,
		HMBL_OP_BEGIN_SIGNING_REQUEST,
		HMBL_OP_GET_CHALLENGE,
		HMBL_OP_SUBMIT_RESPONSE,
		isWebBluetoothAvailable,
		parseSignFragment,
		type BleDeviceSession,
		type FragmentParams
	} from '#lib/ble/transport.js';
	import { fetchChallenge, submitDirectionResponse } from '#lib/stores/api.js';
	import { deviceStore } from '#lib/stores/device.svelte.js';
	import type { ChallengeData, Direction } from '#lib/types/protocol.js';

	let params = $state<FragmentParams | null>(null);
	let mode = $state<'device' | 'simulator'>('device');
	let session = $state<BleDeviceSession | null>(null);

	let statusMessage = $state<string>('Awaiting Humbled hardware connection');
	let errorMessage = $state<string | null>(null);
	let isBusy = $state<boolean>(false);

	let payloadDigest = $state<string>('');
	let keyFingerprint = $state<string>('');
	let expirySecs = $state<number>(60);
	let dataToSignB64 = $state<string>('');
	let agentReachable = $state<boolean>(false);

	let v11Challenge = $state<ChallengeData | null>(null);
	let selectedDirection = $state<Direction | null>(null);
	let challengeAuthorized = $state<boolean>(false);
	let challengeSubmitting = $state<boolean>(false);
	let challengeError = $state<string | null>(null);
	let challengeSuccess = $state<boolean>(false);
	let has1pChallenge = $state<boolean>(false);
	let bleChallengeActive = $state<boolean>(false);

	let pasteFallback = $state<string | null>(null);
	let deliveredViaHttp = $state<boolean>(false);
	let copied = $state<boolean>(false);
	let webBtSupported = $state<boolean>(false);
	let simulatorAvailable = $state<boolean>(false);
	let explicitSimParam = $state<boolean>(false);

	const agentOrigin = $derived(params ? `http://127.0.0.1:${params.localPort}` : '');

	const effectiveSession = $derived<BleDeviceSession | null>(
		session ?? (mode === 'device' && deviceStore.mode === 'ble' ? deviceStore.bleSession : null)
	);

	const canSignNow = $derived<boolean>(
		Boolean(params) &&
			Boolean(effectiveSession) &&
			!isBusy &&
			(!has1pChallenge || challengeAuthorized)
	);

	async function loadChallengeForSession(sessionId: string, base: string) {
		try {
			const res = await fetchChallenge(sessionId, base);
			if (res.ok && res.data) {
				v11Challenge = res.data;
				challengeAuthorized = false;
				selectedDirection = null;
				challengeError = null;
			}
		} catch {
			// Local challenge endpoint may not be active if already authorized
		}
	}

	async function requestChallengeViaBle(p: FragmentParams) {
		const base = `http://127.0.0.1:${p.localPort}`;
		try {
			const res = await fetch(`${base}/api/v1.1/challenge`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					req_id: p.reqId,
					token: p.token
				})
			});
			const data = await res.json();
			if (data.ok) {
				if (data.status === 'already_authorized') {
					challengeAuthorized = true;
					challengeSuccess = true;
				} else if (data.challenge) {
					v11Challenge = data.challenge;
					challengeAuthorized = false;
				} else if (data.session_id) {
					await loadChallengeForSession(data.session_id, base);
				}
			}
		} catch {
			// Agent 1P* challenge optional
		}
	}

	async function applyHash(rawHash: string) {
		if (!rawHash) return;
		const cleanedHash = rawHash.startsWith('#') ? rawHash.slice(1) : rawHash;
		const rawHashParams = new URLSearchParams(cleanedHash);
		const hasExplicitSim = rawHashParams.has('sim');
		const hasE2eHook = Boolean((window as unknown as { __humbledSimSign?: unknown }).__humbledSimSign);

		const parsed = parseSignFragment(rawHash);
		// Wipe sensitive capability fragment immediately so #tok= never remains in browser history
		window.history.replaceState(null, '', window.location.pathname + window.location.search);

		params = parsed;
		explicitSimParam = hasExplicitSim;
		session = null;
		errorMessage = null;
		pasteFallback = null;
		deliveredViaHttp = false;
		payloadDigest = '';
		keyFingerprint = '';
		expirySecs = 60;
		dataToSignB64 = '';
		agentReachable = false;
		has1pChallenge = false;
		bleChallengeActive = false;
		v11Challenge = null;
		challengeAuthorized = false;
		challengeSuccess = false;
		challengeError = null;

		if (hasExplicitSim || hasE2eHook) {
			mode = 'simulator';
			simulatorAvailable = true;
		} else {
			mode = 'device';
		}

		if (!parsed) {
			statusMessage = 'No active signing request in URL';
			return;
		}

		if (mode === 'device' && deviceStore.mode === 'ble' && deviceStore.bleSession) {
			session = deviceStore.bleSession;
			statusMessage = `Connected to ${deviceStore.bleSession.deviceName} via Web Bluetooth`;
		}

		const base = `http://127.0.0.1:${parsed.localPort}`;
		try {
			const res = await fetch(
				`${base}/api/v1.1/pending?req=${encodeURIComponent(parsed.reqId)}`,
				{ headers: { Accept: 'application/json' }, signal: AbortSignal.timeout(1500) }
			);
			if (res.ok) {
				const meta = await res.json();
				if (meta.ok) {
					agentReachable = true;
					payloadDigest = meta.payload_digest || '';
					keyFingerprint = meta.key_fingerprint || '';
					expirySecs = meta.remaining_secs ?? meta.expiry_secs ?? 60;
					dataToSignB64 = meta.data_to_sign_b64 || '';
					const signerSid = meta.session_id ?? meta.challenge_session_id;
					has1pChallenge = meta.skip_1p_protocol === false || Boolean(meta.requires_1p_challenge || signerSid != null);
					if (!meta.skip_1p_protocol && signerSid != null) {
						await loadChallengeForSession(signerSid, base);
					} else if (!meta.skip_1p_protocol && meta.requires_1p_challenge) {
						await requestChallengeViaBle(parsed);
					}
				}
			}
		} catch {
			agentReachable = false;
			if (!effectiveSession && !isBusy) {
				statusMessage =
					deviceStore.mode === 'ble' && deviceStore.bleSession
						? `BLE bridge connected (${deviceStore.bleSession.deviceName}). Local agent not reachable — HMBL1: copy-paste delivery ready.`
						: 'Local agent offline — pair via BLE to generate a single-use HMBL1: paste token';
			}
		}

		if (agentReachable && !effectiveSession && !isBusy) {
			statusMessage = 'Ready to connect Humbled BLE bridge';
		}
	}

	onMount(async () => {
		webBtSupported = isWebBluetoothAvailable();
		if (window.location.hash) {
			await applyHash(window.location.hash);
		} else {
			statusMessage = 'No active signing request in URL';
		}
	});

	function handleHashChange() {
		if (window.location.hash) {
			void applyHash(window.location.hash);
		}
	}

	async function connectBleDevice() {
		errorMessage = null;
		isBusy = true;
		try {
			if (explicitSimParam && mode === 'simulator') {
				const simUrl = params?.simUrl || DEFAULT_ESP32_SIM_URL;
				const simSession = await connectVirtualBleSimulator(simUrl);
				session = simSession;
				simulatorAvailable = true;
				statusMessage = `Connected to ${simSession.deviceName} (${simSession.statusText})`;
				return;
			}

			const winHook = (window as unknown as {
				__humbledSimSign?: (input: unknown) => Promise<Uint8Array | string>;
			}).__humbledSimSign;

			if (winHook) {
				mode = 'simulator';
				simulatorAvailable = true;
				session = {
					mode: 'simulator',
					deviceName: 'Browser E2E BLE Hook',
					statusText: 'READY',
					signPayload: async (input) => {
						const out = await winHook(input);
						if (typeof out === 'string') return base64ToBytes(out);
						return out;
					},
					disconnect: () => {}
				};
				statusMessage = 'Connected via Browser E2E BLE Hook';
				return;
			}

			if (mode === 'device') {
				const ok = await deviceStore.connectBle();
				if (!ok || !deviceStore.bleSession) {
					throw new Error(deviceStore.error || 'Could not pair with ESP32 BLE bridge');
				}
				session = deviceStore.bleSession;
				statusMessage = `Connected to ${session.deviceName} (${session.statusText})`;
				return;
			}

			const simUrl = params?.simUrl || DEFAULT_ESP32_SIM_URL;
			const simSession = await connectVirtualBleSimulator(simUrl);
			session = simSession;
			simulatorAvailable = true;
			statusMessage = `Connected to ${simSession.deviceName} (${simSession.statusText})`;
		} catch (err) {
			errorMessage = err instanceof Error ? err.message : 'Failed to connect BLE bridge';
		} finally {
			isBusy = false;
		}
	}

	function handleSelectDirection(dir: Direction) {
		selectedDirection = dir;
		challengeError = null;
	}

	async function startOnChipBle1pChallenge(activeSession: BleDeviceSession) {
		if (!activeSession.callHmbl || !params) {
			throw new Error('Connected BLE session does not support on-chip 1P* HMBL opcodes');
		}
		const rawBytes = dataToSignB64
			? base64ToBytes(dataToSignB64)
			: new TextEncoder().encode(payloadDigest || params.reqId);
		const hashBuf = await crypto.subtle.digest('SHA-256', new Uint8Array(rawBytes));
		const shaHex = Array.from(new Uint8Array(hashBuf))
			.map((b) => b.toString(16).padStart(2, '0'))
			.join('');

		const beginRes = await activeSession.callHmbl(HMBL_OP_BEGIN_SIGNING_REQUEST, {
			payload_digest: shaHex,
			payload_len: rawBytes.byteLength,
			key_type: 'ssh-ed25519',
			timeout_secs: expirySecs || 60,
			key_fingerprint:
				keyFingerprint && keyFingerprint !== 'unknown' ? keyFingerprint : undefined
		});
		if (!beginRes.ok || !beginRes.json?.session_id) {
			throw new Error(
				(beginRes.json?.error as string) || beginRes.bodyText || 'Baochip rejected 1P* session begin'
			);
		}
		const sid = String(beginRes.json.session_id);
		const chalRes = await activeSession.callHmbl(HMBL_OP_GET_CHALLENGE, { session_id: sid });
		if (!chalRes.ok || !chalRes.json) {
			throw new Error(
				(chalRes.json?.error as string) || chalRes.bodyText || 'Failed to fetch on-chip 1P* challenge'
			);
		}
		v11Challenge = chalRes.json as unknown as ChallengeData;
		has1pChallenge = true;
		bleChallengeActive = true;
		challengeAuthorized = false;
		challengeSuccess = false;
		selectedDirection = null;
		challengeError = null;
		statusMessage = 'Complete the on-chip 1P* challenge on Baochip before signing.';
	}

	async function handleSubmit1pChallenge() {
		if (!v11Challenge || !selectedDirection || challengeSubmitting) return;
		challengeSubmitting = true;
		challengeError = null;
		try {
			if (bleChallengeActive && effectiveSession?.callHmbl) {
				const subRes = await effectiveSession.callHmbl(HMBL_OP_SUBMIT_RESPONSE, {
					session_id: v11Challenge.session_id,
					round: v11Challenge.round,
					response: selectedDirection
				});
				if (!subRes.ok || !subRes.json) {
					challengeError =
						(subRes.json?.error as string) || subRes.bodyText || 'On-chip 1P* submission failed';
					return;
				}
				const st = String(subRes.json.status || '').toLowerCase();
				if (st.includes('authoriz') || st.includes('complete')) {
					challengeAuthorized = true;
					challengeSuccess = true;
					bleChallengeActive = false;
					v11Challenge = null;
					statusMessage = 'On-chip 1P* challenge authorized. Completing BLE signature...';
					await approveAndSign();
				} else if (st.includes('challeng')) {
					const nextChal = await effectiveSession.callHmbl(HMBL_OP_GET_CHALLENGE, {
						session_id: v11Challenge.session_id
					});
					if (nextChal.ok && nextChal.json) {
						v11Challenge = nextChal.json as unknown as ChallengeData;
						selectedDirection = null;
					} else {
						challengeError = 'Failed to fetch next on-chip 1P* round';
					}
				} else {
					bleChallengeActive = false;
					has1pChallenge = false;
					v11Challenge = null;
					challengeError =
						'Authentication failed after full round collapse. Check your memorized passphrase and 4-color legend.';
				}
				return;
			}
			const res = await submitDirectionResponse(
				v11Challenge.session_id,
				v11Challenge.round,
				selectedDirection,
				agentOrigin
			);
			if (res.ok && res.data) {
				const st = (res.data.status || '').toLowerCase();
				if (st.includes('authoriz') || st.includes('complete')) {
					challengeAuthorized = true;
					challengeSuccess = true;
					v11Challenge = null;
					statusMessage = '1P* Challenge verified. Ready to approve BLE signature.';
				} else if (st.includes('challeng')) {
					await loadChallengeForSession(v11Challenge.session_id, agentOrigin);
				} else if (st.includes('fail') || st.includes('refus') || st.includes('reject')) {
					challengeError = 'Authentication failed. Check your memorized passphrase and 4-color legend.';
				} else if (st.includes('expir')) {
					challengeError = '1P* challenge expired. Start a new terminal SSH request.';
				} else if (st.includes('cancel')) {
					challengeError = '1P* challenge cancelled.';
				} else {
					challengeError = 'Unexpected direction response state';
				}
			} else {
				challengeError =
					res.error || 'Unable to reach local agent. Check that humbled-agent is running.';
			}
		} catch (err) {
			challengeError = err instanceof Error ? err.message : 'Challenge submission error';
		} finally {
			challengeSubmitting = false;
		}
	}

	function handleCancel1pChallenge() {
		v11Challenge = null;
		selectedDirection = null;
		challengeError = '1P* challenge cancelled.';
	}

	async function approveAndSign() {
		if (!params) return;
		const activeSession = effectiveSession;
		if (!activeSession) {
			errorMessage = 'Connect your Humbled BLE hardware bridge first.';
			return;
		}
		if (has1pChallenge && !challengeAuthorized) {
			challengeError = 'Complete the 1P* direction challenge above before BLE signing.';
			return;
		}

		errorMessage = null;
		pasteFallback = null;
		deliveredViaHttp = false;
		isBusy = true;
		statusMessage = 'Awaiting Baochip Dabao signature confirmation...';

		try {
			const sigBytes = await activeSession.signPayload({
				reqId: params.reqId,
				keyFingerprint:
					keyFingerprint ||
					(mode === 'device' ? activeSession.publicKeyInfo?.fingerprint : undefined) ||
					'unknown',
				payloadDigest: payloadDigest || params.reqId,
				dataToSignB64
			});
			const sigB64 = bytesToBase64(sigBytes);

			try {
				const postRes = await fetch(`${agentOrigin}/api/v1.1/sign-result`, {
					method: 'POST',
					headers: { 'Content-Type': 'application/json' },
					signal: AbortSignal.timeout(1200),
					body: JSON.stringify({
						req_id: params.reqId,
						token: params.token,
						signature_b64: sigB64,
						mode
					})
				});
				if (postRes.ok) {
					const body = await postRes.json();
					if (body.ok) {
						deliveredViaHttp = true;
						statusMessage = 'Authorized & delivered to local agent. You may return to your terminal.';
						return;
					}
				}
			} catch {
				// Fallback seamlessly to copyable HMBL1: envelope
			}

			pasteFallback = await buildPasteFallbackString(params.reqId, sigBytes);
			statusMessage = 'Signed by hardware! Copy the single-use HMBL1: token into your terminal.';
		} catch (err) {
			const msg = err instanceof Error ? err.message : 'BLE signing failed';
			if (msg.toLowerCase().includes('authorization required') && activeSession.callHmbl) {
				try {
					await startOnChipBle1pChallenge(activeSession);
					return;
				} catch (chalErr) {
					errorMessage =
						chalErr instanceof Error ? chalErr.message : 'Failed to start on-chip 1P* challenge';
					statusMessage = 'Failed to initiate on-chip 1P* challenge';
					return;
				}
			}
			errorMessage = msg;
			statusMessage = 'Signing failed or was rejected by chip';
		} finally {
			isBusy = false;
		}
	}

	async function cancelRequest() {
		errorMessage = null;
		if (params && agentReachable) {
			try {
				await fetch(`${agentOrigin}/api/v1.1/sign-result`, {
					method: 'POST',
					headers: { 'Content-Type': 'application/json' },
					body: JSON.stringify({
						req_id: params.reqId,
						token: params.token,
						cancelled: true
					})
				});
			} catch {
				// Best-effort cancellation notify
			}
		}
		statusMessage = 'Signing request cancelled by user';
	}

	async function copyPasteString() {
		if (!pasteFallback) return;
		try {
			await navigator.clipboard.writeText(pasteFallback);
			copied = true;
			setTimeout(() => {
				copied = false;
			}, 2000);
		} catch {
			// Manual copy fallback still available inside selectable box
		}
	}

	function handleSwitchMode(target: 'device' | 'simulator') {
		errorMessage = null;
		if (mode === target) return;
		mode = target;
		if (target === 'simulator') {
			simulatorAvailable = true;
			session = null;
			statusMessage = 'Developer loopback simulator mode selected (requires sim/esp32/runner.py)';
		} else {
			session = deviceStore.mode === 'ble' ? deviceStore.bleSession : null;
			statusMessage = session
				? `Connected to ${session.deviceName} via Web Bluetooth`
				: 'Physical ESP32 BLE bridge mode selected';
		}
	}
</script>

<svelte:window onhashchange={handleHashChange} />

<svelte:head>
	<title>Humbled · Wireless BLE Hardware Signing</title>
	<meta
		http-equiv="content-security-policy"
		content="default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; connect-src 'self' http://127.0.0.1:*; object-src 'none'; base-uri 'none'; form-action 'none';"
	/>
</svelte:head>

{#if challengeError}
	<div
		role="alert"
		transition:fly={{ x: 320, duration: 240, easing: cubicOut }}
		class="fixed top-4 right-4 z-50 max-w-sm rounded-xl border border-error/40 bg-surface-container-high/95 backdrop-blur-md px-4 py-3 shadow-lg flex items-start gap-3"
	>
		<Icon name="warning" class="w-4 h-4 text-error shrink-0 mt-0.5" />
		<p class="font-mono text-xs text-error flex-1 leading-relaxed">{challengeError}</p>
		<button
			type="button"
			onclick={() => (challengeError = null)}
			aria-label="Dismiss error"
			class="text-on-surface-variant hover:text-on-surface transition-colors shrink-0"
		>
			<Icon name="close" class="w-4 h-4" />
		</button>
	</div>
{/if}

<WindowFrame
	title="BleSign.app"
	subtitle="Hardware SSH Sign"
	focused
	badge={mode === 'device' ? 'BLE GATT' : 'SIMULATOR'}
>
<div class="max-w-3xl mx-auto py-1 sm:py-2 space-y-5" in:fade={{ duration: 200 }}>
	<!-- Compact Focused Header -->
	<div class="flex items-center justify-between gap-3">
		<div class="space-y-0.5">
			<div class="inline-flex items-center gap-1.5 text-[11px] font-mono uppercase tracking-[0.18em] text-primary">
				<Icon name="bluetooth" class="w-3.5 h-3.5" />
				<span>Hardware SSH Signing</span>
			</div>
			<h2 class="text-xl sm:text-2xl font-bold tracking-tight text-on-surface">
				{pasteFallback
					? 'Copy Signature to Terminal'
					: deliveredViaHttp
						? 'SSH Request Authorized'
						: 'Approve Request on Device'}
			</h2>
		</div>

		<span
			data-testid="mode-badge"
			class="inline-flex items-center gap-2 rounded-full border px-2.5 py-1 font-mono text-[10px] uppercase tracking-wider shrink-0
			{mode === 'device'
				? 'border-primary/40 bg-primary/20 text-primary'
				: 'border-[var(--color-wasm-border)] bg-[var(--color-wasm-bg)] text-[var(--color-wasm)]'}"
		>
			<span class="h-1.5 w-1.5 rounded-full {mode === 'device' ? 'bg-primary animate-pulse' : 'bg-[var(--color-wasm)]'}"></span>
			<span>{mode === 'device' ? 'physical' : 'simulator'}</span>
		</span>
	</div>

	{#if !params}
		<div
			class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-6 sm:p-8 space-y-5 shadow-xl"
			in:fly={{ y: 8, duration: 220, easing: cubicOut }}
		>
			<div class="flex items-start gap-4">
				<div class="flex h-12 w-12 shrink-0 items-center justify-center rounded-xl border border-primary/30 bg-primary/20 text-primary">
					<Icon name="bluetooth" class="w-6 h-6" />
				</div>
				<div class="space-y-2">
					<h3 class="text-lg font-semibold text-on-surface">Waiting for CLI Signing Link</h3>
					<p class="text-sm text-on-surface-variant leading-relaxed">
						Run <code class="font-mono text-primary">humbled-agent ble-sign</code> or launch an SSH login via <code class="font-mono text-on-surface">humbled ssh</code>. Your terminal opens this page with an ephemeral <code class="font-mono">#req=...&amp;tok=...</code> fragment that never leaves your browser.
					</p>
				</div>
			</div>

			<div class="rounded-xl border border-outline-variant/40 bg-surface-container-lowest p-4 flex flex-wrap items-center justify-between gap-3">
				<div class="space-y-0.5 text-xs">
					<p class="font-mono font-semibold text-on-surface">
						{deviceStore.mode === 'ble'
							? `Paired wirelessly with ${deviceStore.deviceName}`
							: 'Want to pre-pair your ESP32 BLE bridge?'}
					</p>
					<p class="text-on-surface-variant">
						{deviceStore.mode === 'ble'
							? `Fingerprint: ${deviceStore.shortFingerprint || 'Ready'}`
							: 'Pair once using the global Connect Device wallet button and every signing prompt reuses it.'}
					</p>
				</div>
				<button
					type="button"
					onclick={() => deviceStore.openConnectModal()}
					class="px-3.5 py-2 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold transition-colors cursor-pointer"
				>
					{deviceStore.mode === 'ble' ? 'Manage Connection' : 'Connect Device'}
				</button>
			</div>
		</div>
	{:else}
		<div
			class="rounded-2xl border border-outline-variant/60 bg-surface-container-low p-5 sm:p-6 shadow-2xl space-y-6"
			in:fly={{ y: 10, duration: 240, easing: cubicOut }}
		>
			<!-- Apple-style Proximity Confirmation Banner -->
			<div class="rounded-xl border border-primary/35 bg-primary/8 px-3.5 py-2.5 text-xs text-on-surface-variant flex items-start gap-2.5">
				<Icon name="verified" class="w-4 h-4 text-primary shrink-0 mt-0.5" />
				<span>
					<strong class="text-on-surface">Terminal Proximity Check:</strong> Confirm your Humbled hardware is within close USB/BLE range and that Request ID <code class="font-mono text-primary font-semibold">{params.reqId}</code> matches your SSH terminal before approving.
				</span>
			</div>

			<!-- Request Summary -->
			<div class="grid grid-cols-1 sm:grid-cols-3 gap-3 text-xs">
				<div class="rounded-xl border border-outline-variant/50 bg-surface-container-lowest p-3.5 space-y-1">
					<span class="font-mono text-[10px] uppercase tracking-wider text-on-surface-variant">Request ID</span>
					<div data-testid="req-id" class="font-mono font-semibold text-on-surface break-all">
						{params.reqId}
					</div>
				</div>
				<div class="rounded-xl border border-outline-variant/50 bg-surface-container-lowest p-3.5 space-y-1">
					<span class="font-mono text-[10px] uppercase tracking-wider text-on-surface-variant">Loopback Agent</span>
					<div class="font-mono text-on-surface">
						127.0.0.1:{params.localPort}
						<span class="ml-1 text-[10px] whitespace-nowrap {agentReachable ? 'text-primary' : 'text-[var(--color-wasm)]'}">
							({agentReachable ? 'Online' : 'Paste Mode'})
						</span>
					</div>
				</div>
				<div class="rounded-xl border border-outline-variant/50 bg-surface-container-lowest p-3.5 space-y-1">
					<span class="font-mono text-[10px] uppercase tracking-wider text-on-surface-variant">TTL Window</span>
					<div data-testid="expiry-secs" class="font-mono font-semibold text-on-surface">
						{expirySecs}s
					</div>
				</div>
			</div>

			{#if payloadDigest || keyFingerprint}
				<div class="grid grid-cols-1 md:grid-cols-2 gap-3 text-xs">
					{#if keyFingerprint}
						<div class="rounded-xl border border-outline-variant/40 bg-surface-container-lowest p-3.5 space-y-1">
							<span class="font-mono text-[10px] uppercase tracking-wider text-on-surface-variant">Target SSH Key</span>
							<div class="font-mono text-[11px] text-primary break-all">{keyFingerprint}</div>
						</div>
					{/if}
					{#if payloadDigest}
						<div class="rounded-xl border border-outline-variant/40 bg-surface-container-lowest p-3.5 space-y-1">
							<span class="font-mono text-[10px] uppercase tracking-wider text-on-surface-variant">SSH Payload Digest</span>
							<div data-testid="payload-digest" class="font-mono text-[11px] text-on-surface break-all">
								{payloadDigest}
							</div>
						</div>
					{/if}
				</div>
			{/if}

			<!-- 1P* Verification Gate -->
			{#if has1pChallenge && v11Challenge}
				<div
					data-testid="v11-1p-challenge-section"
					class="rounded-xl border border-primary/40 bg-primary/5 p-4 sm:p-5 space-y-4"
					transition:slide={{ duration: 200 }}
				>
					<div class="flex flex-wrap items-center justify-between gap-2">
						<div class="flex items-center gap-2">
							<span class="h-2 w-2 rounded-full bg-primary animate-pulse"></span>
							<h3 class="font-mono text-xs font-semibold uppercase tracking-wider text-primary">
								1P* Human Verification Required
							</h3>
						</div>
						<span class="font-mono text-[11px] text-on-surface-variant">
							Round {v11Challenge.round} / {v11Challenge.total_rounds || 1}
						</span>
					</div>

					<p class="text-xs text-on-surface-variant">
						Find your current passphrase character on the 12-hue grid and submit its direction from your memorized legend before authorizing the chip signature.
					</p>

					<ChallengeGrid
						buckets={v11Challenge.buckets || v11Challenge.color_groups || { red: [], green: [], blue: [], yellow: [] }}
						colorBuckets={v11Challenge.color_buckets || null}
						grid={v11Challenge.grid || null}
						colors={v11Challenge.colors || null}
					/>

					<DirectionPad
						selectedDirection={selectedDirection}
						canSubmit={selectedDirection !== null && !challengeSubmitting}
						isSubmitting={challengeSubmitting}
						onSelect={handleSelectDirection}
						onSubmit={handleSubmit1pChallenge}
						onCancel={handleCancel1pChallenge}
					/>

					<PassphraseRoundHint round={v11Challenge.round} totalRounds={v11Challenge.total_rounds || 1} />
				</div>
			{:else if has1pChallenge && challengeSuccess}
				<div class="rounded-xl border border-primary/40 bg-primary/10 px-4 py-3 text-xs font-mono text-primary flex items-center gap-2">
					<Icon name="verified" class="w-4 h-4 shrink-0" />
					<span>1P* directional secret verified. Proceed with hardware BLE signature.</span>
				</div>
			{/if}

			<!-- Action Controls -->
			<div class="space-y-4 pt-2 border-t border-outline-variant/40">
				{#if mode === 'simulator' && simulatorAvailable}
					<div class="rounded-lg border border-[var(--color-wasm-border)] bg-[var(--color-wasm-bg)] px-3.5 py-2.5 text-[11px] font-mono text-on-surface-variant flex items-center justify-between gap-2">
						<span>
							<strong class="text-[var(--color-wasm)]">SIMULATED / SANDBOX ONLY:</strong> Loopback Virtual GATT Simulator ({params.simUrl}).
						</span>
					</div>
				{/if}

				<div class="flex flex-wrap sm:flex-nowrap items-center gap-2.5">
					{#if effectiveSession}
						<div class="px-3.5 py-2.5 rounded-xl border border-primary/30 bg-primary/10 text-on-surface font-mono text-xs font-semibold inline-flex items-center gap-2 whitespace-nowrap">
							<Icon name="bluetooth" class="w-4 h-4 text-primary shrink-0" />
							<span>{effectiveSession.deviceName}</span>
						</div>

						<button
							type="button"
							data-testid="approve-ble-btn"
							onclick={approveAndSign}
							disabled={!canSignNow}
							class="flex-1 sm:flex-none px-4 py-2.5 rounded-xl font-mono text-xs font-semibold inline-flex items-center justify-center gap-2 transition-all cursor-pointer disabled:cursor-not-allowed whitespace-nowrap
							{canSignNow
								? 'bg-primary-container hover:bg-primary text-on-primary-container shadow-[0_0_24px_rgba(34,229,139,0.28)]'
								: 'bg-surface-container-high border border-outline-variant/70 text-on-surface-variant opacity-80'}"
						>
							<Icon name="verified" class="w-4 h-4 shrink-0" />
							<span>{isBusy ? 'Signing...' : 'Approve & Sign SSH'}</span>
						</button>
					{:else}
						<button
							type="button"
							data-testid="connect-device-btn"
							onclick={connectBleDevice}
							disabled={isBusy}
							class="px-3.5 py-2.5 rounded-xl border border-outline-variant/70 bg-surface-container hover:bg-surface-container-high text-on-surface font-mono text-xs font-semibold inline-flex items-center gap-2 transition-colors cursor-pointer disabled:opacity-50 whitespace-nowrap"
						>
							<Icon name="bluetooth" class="w-4 h-4 text-primary shrink-0" />
							<span>
								{mode === 'device' ? 'Connect Humbled BLE Bridge' : 'Connect Virtual GATT Emulator'}
							</span>
						</button>
					{/if}

					<button
						type="button"
						data-testid="cancel-btn"
						onclick={cancelRequest}
						disabled={isBusy}
						class="px-3.5 py-2.5 rounded-xl border border-error/40 bg-error-container/20 hover:bg-error-container/35 text-error font-mono text-xs font-semibold transition-colors cursor-pointer disabled:opacity-50 whitespace-nowrap"
					>
						Reject
					</button>
				</div>

				<!-- Status Output -->
				<div
					data-testid="status-msg"
					class="rounded-xl border border-outline-variant/40 bg-surface-container-lowest px-4 py-3 text-xs font-mono text-on-surface flex items-center gap-2.5"
				>
					<span
						class="h-2 w-2 rounded-full shrink-0
						{deliveredViaHttp
							? 'bg-primary'
							: effectiveSession
								? 'bg-primary animate-pulse'
								: 'bg-outline'}"
					></span>
					<span>{statusMessage}</span>
				</div>

				{#if errorMessage}
					<div
						data-testid="error-msg"
						class="rounded-xl border border-error/40 bg-error-container/20 px-4 py-3 text-xs font-mono text-error"
						transition:fade={{ duration: 150 }}
					>
						{errorMessage}
					</div>
				{/if}

				{#if pasteFallback}
					<div
						data-testid="paste-fallback-box"
						class="rounded-xl border border-primary/45 bg-primary/8 p-4 space-y-3 shadow-[0_0_24px_rgba(34,229,139,0.12)]"
						transition:slide={{ duration: 200 }}
					>
						<div class="flex flex-wrap items-center justify-between gap-2">
							<span class="font-mono text-xs font-semibold text-primary">
								Single-Use HMBL1: Signature Token
							</span>
							<button
								type="button"
								onclick={copyPasteString}
								class="px-3.5 py-1.5 rounded-lg bg-primary-container hover:bg-primary text-on-primary-container font-mono text-[11px] font-semibold cursor-pointer transition-colors"
							>
								{copied ? 'Copied!' : 'Copy HMBL1: Token'}
							</button>
						</div>
						<p class="text-[11px] text-on-surface-variant">
							Paste this string back into your terminal prompt, then close this tab:
						</p>
						<pre
							data-testid="paste-string"
							class="rounded-lg border border-outline-variant/50 bg-surface-container-lowest p-3 font-mono text-[11px] text-on-surface break-all whitespace-pre-wrap select-all"
						>{pasteFallback}</pre>
					</div>
				{/if}

				<!-- Quiet Transport Mode Toggle -->
				<div class="flex flex-wrap items-center justify-between gap-2 pt-3 border-t border-outline-variant/30 text-[10px] font-mono text-on-surface-variant">
					<div class="inline-flex rounded-lg border border-outline-variant/50 bg-surface-container-lowest p-0.5">
						<button
							type="button"
							data-testid="mode-device-btn"
							onclick={() => handleSwitchMode('device')}
							class="rounded-md px-2.5 py-1 transition-colors cursor-pointer {mode === 'device'
								? 'bg-primary/15 text-primary font-semibold'
								: 'text-on-surface-variant hover:text-on-surface'}"
						>
							Physical ESP32 BLE
						</button>
						<button
							type="button"
							data-testid="mode-simulator-btn"
							onclick={() => handleSwitchMode('simulator')}
							class="rounded-md px-2.5 py-1 transition-colors cursor-pointer {mode === 'simulator'
								? 'bg-[var(--color-wasm-bg)] text-[var(--color-wasm)] font-semibold'
								: 'text-on-surface-variant hover:text-on-surface'}"
						>
							Dev Simulator
						</button>
					</div>

					{#if !webBtSupported && mode === 'device'}
						<span class="text-[var(--color-wasm)]">
							Web Bluetooth requires Chrome/Edge over HTTPS
						</span>
					{:else if deliveredViaHttp}
						<span class="text-primary">Safe to close this tab</span>
					{/if}
				</div>
			</div>
		</div>
	{/if}
</div>

{#if params && !effectiveSession && !deliveredViaHttp && !pasteFallback}
	<div
		class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-surface/75 backdrop-blur-md"
		role="dialog"
		aria-modal="true"
		aria-labelledby="ble-connect-dialog-title"
		transition:fade={{ duration: 180 }}
	>
		<div
			class="w-full max-w-md rounded-2xl border border-outline-variant/70 bg-surface-container-low p-6 sm:p-7 shadow-2xl space-y-5 text-center"
			in:fly={{ y: 12, duration: 220, easing: cubicOut }}
		>
			<div class="mx-auto flex h-14 w-14 items-center justify-center rounded-2xl border border-primary/35 bg-primary/15 text-primary shadow-[0_0_24px_rgba(34,229,139,0.2)]">
				<Icon name="bluetooth" class="w-7 h-7" />
			</div>

			<div class="space-y-1.5">
				<h3 id="ble-connect-dialog-title" class="text-lg font-bold tracking-tight text-on-surface">
					Connect Humbled Device
				</h3>
				<p class="text-xs text-on-surface-variant leading-relaxed">
					An SSH signing request (<code class="font-mono text-primary font-semibold">{params.reqId}</code>) is waiting. Connect your BLE hardware before starting 1P* verification.
				</p>
			</div>

			{#if errorMessage}
				<div class="rounded-xl border border-error/40 bg-error-container/20 px-3.5 py-2.5 text-xs font-mono text-error text-left">
					{errorMessage}
				</div>
			{/if}

			<div class="space-y-2.5">
				<button
					type="button"
					onclick={connectBleDevice}
					disabled={isBusy}
					class="w-full px-4 py-3 rounded-xl bg-primary-container hover:bg-primary text-on-primary-container font-mono text-xs font-semibold inline-flex items-center justify-center gap-2 shadow-[0_0_24px_rgba(34,229,139,0.28)] transition-all cursor-pointer disabled:opacity-50"
				>
					<Icon name="bluetooth" class="w-4 h-4 shrink-0" />
					<span>
						{isBusy
							? 'Connecting...'
							: mode === 'device'
								? 'Connect Humbled BLE Bridge'
								: 'Connect Virtual GATT Emulator'}
					</span>
				</button>

				<button
					type="button"
					onclick={cancelRequest}
					disabled={isBusy}
					class="w-full px-4 py-2.5 rounded-xl border border-outline-variant/60 bg-surface-container hover:bg-surface-container-high text-on-surface-variant font-mono text-xs font-semibold transition-colors cursor-pointer disabled:opacity-50"
				>
					Reject Request
				</button>
			</div>

			<div class="pt-2 border-t border-outline-variant/30 flex items-center justify-center gap-2 text-[10px] font-mono text-on-surface-variant">
				<button
					type="button"
					onclick={() => handleSwitchMode('device')}
					class="px-2 py-1 rounded-md cursor-pointer {mode === 'device' ? 'bg-primary/15 text-primary font-semibold' : 'hover:text-on-surface'}"
				>
					Physical BLE
				</button>
				<span>·</span>
				<button
					type="button"
					onclick={() => handleSwitchMode('simulator')}
					class="px-2 py-1 rounded-md cursor-pointer {mode === 'simulator' ? 'bg-[var(--color-wasm-bg)] text-[var(--color-wasm)] font-semibold' : 'hover:text-on-surface'}"
				>
					Dev Simulator
				</button>
			</div>
		</div>
	</div>
{/if}
</WindowFrame>
