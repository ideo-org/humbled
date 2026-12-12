import type {
	ActivityStatsResponse,
	ApiResponse,
	AuthPolicyInfo,
	ChallengeData,
	ColorBuckets,
	CompleteOnboardingPayload,
	CompleteOnboardingResponse,
	Direction,
	SignerInfo,
	ListKeysResponse,
	GenerateKeyResponse,
	SetActiveKeyResponse,
	DeleteKeyResponse,
	DabaoSiliconTelemetry,
	GetEventLogResponse,
	ResetEnclaveResponse,
	SimulateRollbackResponse,
	SetupConfigResponse,
	DiagnosticsResponse,
	TransportConfigInfo,
	TransportMode
} from '../types/protocol.js';
import { deviceStore } from './device.svelte.js';
import { relayStore } from './relay.svelte.js';
import { WASM_OP, wasmEnclave } from './wasm.svelte.js';

function resolveBase(apiBase?: string): string {
	return apiBase !== undefined ? apiBase : relayStore.apiBase;
}

function isWasmActive(apiBase?: string): boolean {
	return !apiBase && deviceStore.mode === 'wasm';
}

function isBleActive(apiBase?: string): boolean {
	return !apiBase && deviceStore.mode === 'ble' && Boolean(deviceStore.bleSession?.callHmbl);
}

async function callBleOpcode<T>(op: number, payload?: unknown): Promise<ApiResponse<T>> {
	const callHmbl = deviceStore.bleSession?.callHmbl;
	if (!callHmbl) {
		return { ok: false, error: 'Web Bluetooth session does not support HMBL control opcodes' };
	}
	try {
		const resp = await callHmbl(op, payload);
		if (!resp.ok) {
			const errMsg =
				(typeof resp.json?.error === 'string' && resp.json.error) ||
				resp.bodyText ||
				`HMBL opcode ${op} failed (status ${resp.status})`;
			return { ok: false, error: errMsg };
		}
		return { ok: true, data: (resp.json ?? {}) as T };
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : String(err)
		};
	}
}

async function fetchJsonOrNull<T>(url: string, init?: RequestInit): Promise<ApiResponse<T> | null> {
	try {
		const res = await fetch(url, init);
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return null;
		}
		return (await res.json()) as ApiResponse<T>;
	} catch {
		return null;
	}
}

function sanitizeChallengeResponse(res: ApiResponse<ChallengeData>): ApiResponse<ChallengeData> {
	if (res.ok && res.data && 'legend' in res.data) {
		const { legend: _omitted, ...rest } = res.data;
		return { ...res, data: rest };
	}
	return res;
}

export async function claimDeviceCode(
	code: string,
	apiBase?: string
): Promise<ApiResponse<ChallengeData>> {
	if (isWasmActive(apiBase)) {
		return sanitizeChallengeResponse(
			await wasmEnclave.callOpcode<ChallengeData>(WASM_OP.CLAIM_DEVICE_CODE, { code })
		);
	}
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/device/claim`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
			body: JSON.stringify({ code })
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return {
				ok: false,
				error: `Hardware relay unavailable (HTTP ${res.status})`
			};
		}
		return sanitizeChallengeResponse((await res.json()) as ApiResponse<ChallengeData>);
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Unable to reach hardware relay'
		};
	}
}

export async function fetchChallenge(
	sessionId: string,
	apiBase?: string,
	allowWasmFallback = false
): Promise<ApiResponse<ChallengeData>> {
	if (isBleActive(apiBase)) {
		return sanitizeChallengeResponse(
			await callBleOpcode<ChallengeData>(WASM_OP.GET_CHALLENGE, { session_id: sessionId })
		);
	}
	if (isWasmActive(apiBase)) {
		return sanitizeChallengeResponse(
			await wasmEnclave.callOpcode<ChallengeData>(WASM_OP.GET_CHALLENGE, { session_id: sessionId })
		);
	}
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/challenge?session=${encodeURIComponent(sessionId)}`, {
			headers: { Accept: 'application/json' }
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			if (allowWasmFallback) {
				return sanitizeChallengeResponse(
					await wasmEnclave.callOpcode<ChallengeData>(WASM_OP.GET_CHALLENGE, {
						session_id: sessionId
					})
				);
			}
			return {
				ok: false,
				error:
					res.status === 404
						? `Session "${sessionId}" was not found or hardware relay is offline (HTTP 404)`
						: `Hardware relay returned HTTP ${res.status}`
			};
		}
		return sanitizeChallengeResponse((await res.json()) as ApiResponse<ChallengeData>);
	} catch (err) {
		if (allowWasmFallback) {
			return sanitizeChallengeResponse(
				await wasmEnclave.callOpcode<ChallengeData>(WASM_OP.GET_CHALLENGE, {
					session_id: sessionId
				})
			);
		}
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error connecting to hardware relay'
		};
	}
}

export async function submitDirectionResponse(
	sessionId: string,
	round: number,
	response: Direction,
	apiBase?: string,
	allowWasmFallback = false
): Promise<ApiResponse<{ status: string }>> {
	if (isBleActive(apiBase)) {
		return callBleOpcode<{ status: string }>(WASM_OP.SUBMIT_RESPONSE, {
			session_id: sessionId,
			round,
			response
		});
	}
	if (isWasmActive(apiBase)) {
		const res = await wasmEnclave.callOpcode<{ status: string }>(WASM_OP.SUBMIT_RESPONSE, {
			session_id: sessionId,
			round,
			response
		});
		void deviceStore.refreshWasmSnapshot();
		return res;
	}
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/response`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({
				session_id: sessionId,
				round,
				response
			})
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			if (allowWasmFallback) {
				return wasmEnclave.callOpcode<{ status: string }>(WASM_OP.SUBMIT_RESPONSE, {
					session_id: sessionId,
					round,
					response
				});
			}
			return {
				ok: false,
				error: `Hardware relay returned unexpected response (HTTP ${res.status})`
			};
		}
		return (await res.json()) as ApiResponse<{ status: string }>;
	} catch (err) {
		if (allowWasmFallback) {
			return wasmEnclave.callOpcode<{ status: string }>(WASM_OP.SUBMIT_RESPONSE, {
				session_id: sessionId,
				round,
				response
			});
		}
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error submitting authorization'
		};
	}
}

export async function cancelSigningRequest(
	sessionId: string,
	apiBase?: string
): Promise<ApiResponse<void>> {
	if (isBleActive(apiBase)) {
		return callBleOpcode<void>(WASM_OP.CANCEL_REQUEST, { session_id: sessionId });
	}
	if (isWasmActive(apiBase)) {
		return wasmEnclave.callOpcode<void>(WASM_OP.CANCEL_REQUEST, { session_id: sessionId });
	}
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/cancel`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ session_id: sessionId })
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return { ok: false, error: `Hardware relay returned HTTP ${res.status}` };
		}
		return (await res.json()) as ApiResponse<void>;
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error cancelling session'
		};
	}
}

export async function fetchSignerInfo(apiBase?: string): Promise<ApiResponse<SignerInfo>> {
	if (isWasmActive(apiBase)) {
		return wasmEnclave.getInfo<SignerInfo>();
	}
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/info`, {
			headers: { Accept: 'application/json' }
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			if (!apiBase && deviceStore.mode === 'ble' && deviceStore.fingerprint) {
				return {
					ok: true,
					data: {
						version: {
							name: 'humbled-esp32-ble',
							version: deviceStore.firmwareVersion || '1.1.0',
							implementation: deviceStore.deviceName
						},
						public_key: {
							algorithm: 'ssh-ed25519',
							fingerprint: deviceStore.fingerprint,
							authorized_keys_line: deviceStore.authorizedKeysLine
						}
					}
				};
			}
			return { ok: false, error: 'Hardware relay offline' };
		}
		const json = (await res.json()) as ApiResponse<SignerInfo>;
		if (json.ok && !json.data && (json.version || json.public_key)) {
			return {
				ok: true,
				data: {
					version: json.version,
					public_key: json.public_key,
					auth: json.auth
				}
			};
		}
		return json;
	} catch (err) {
		if (!apiBase && deviceStore.mode === 'ble' && deviceStore.fingerprint) {
			return {
				ok: true,
				data: {
					version: {
						name: 'humbled-esp32-ble',
						version: deviceStore.firmwareVersion || '1.1.0',
						implementation: deviceStore.deviceName
					},
					public_key: {
						algorithm: 'ssh-ed25519',
						fingerprint: deviceStore.fingerprint,
						authorized_keys_line: deviceStore.authorizedKeysLine
					}
				}
			};
		}
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Failed to query enclave info'
		};
	}
}

export type SessionStatusData = {
	status?: string;
	state?: string;
	timeout_remaining_secs?: number;
	expires_in_secs?: number;
};

export async function fetchSessionStatus(
	sessionId: string,
	apiBase?: string
): Promise<ApiResponse<SessionStatusData>> {
	if (isBleActive(apiBase)) {
		return callBleOpcode<SessionStatusData>(WASM_OP.GET_SESSION_STATUS, {
			session_id: sessionId
		});
	}
	if (isWasmActive(apiBase)) {
		return wasmEnclave.callOpcode<SessionStatusData>(WASM_OP.GET_SESSION_STATUS, {
			session_id: sessionId
		});
	}
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/status?session=${encodeURIComponent(sessionId)}`, {
			headers: { Accept: 'application/json' }
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return { ok: false, error: 'Hardware relay offline' };
		}
		return (await res.json()) as ApiResponse<SessionStatusData>;
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Failed to poll session status'
		};
	}
}

/**
 * Generates synthetic mock challenge data for playground/sandbox and evaluation preview workflows
 */
export function generateMockChallenge(options?: {
	sessionId?: string;
	round?: number;
	totalRounds?: number;
	timeoutSecs?: number;
	secretChar?: string;
	secretDirection?: Direction;
	customLegend?: Record<string, Direction>;
	customColors?: Record<string, string>;
	allowSkip?: boolean;
}): {
	challenge: ChallengeData;
	correctDirection: Direction;
	secretChar: string;
	legend: Record<string, Direction>;
} {
	const sessionId = options?.sessionId || `sess_${Math.random().toString(36).substring(2, 9)}`;
	const round = options?.round ?? 1;
	const totalRounds = options?.totalRounds ?? 1;
	const timeoutSecs = options?.timeoutSecs ?? 60;
	const secretChar = options?.secretChar || 'h';

	let domain = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789#$';
	const cp = secretChar.codePointAt(0) ?? 0;

	if ((cp >= 0x4e00 && cp <= 0x9fff) || (cp >= 0x3400 && cp <= 0x4dbf)) {
		domain = '日月星辰天地玄黄山水木火金石田土风雨雷电海川江河龙虎鸟兽鱼虫花草树竹春夏秋冬东西南北内外上下高低长短大小多女人父母兄弟福寿安康喜';
	} else if (
		(cp >= 0x1f300 && cp <= 0x1faff) ||
		(cp >= 0x2600 && cp <= 0x27bf) ||
		'🚀💎🔥⭐🎯🎨🎉🤖👀✨❤👍🙏😍😎🏆👑⚡🌟🌈🐱🐶🦊🐼🦁🐯🐸🍎🍕☕🎲🎸🎮🕹🔑🔒💡📡🛸🚁🚗🚴⛵⚓⏰⏳📦🎁🔔📣💬💭⚙🔧🛡🗡🔮🧿🪐☀🌙🌊🌲🌸'.includes(
			secretChar
		)
	) {
		domain =
			'🚀💎🔥⭐🎯🎨🎉🤖👀✨❤👍🙏😍😎🏆👑⚡🌟🌈🐱🐶🦊🐼🦁🐯🐸🍎🍕☕🎲🎸🎮🕹🔑🔒💡📡🛸🚁🚗🚴⛵⚓⏰⏳📦🎁🔔📣💬💭⚙🔧🛡🗡🔮🧿🪐☀🌙🌊🌲🌸';
	} else if (cp >= 0x0400 && cp <= 0x04ff) {
		domain = 'АБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдежзийклмнопрстуфхцчшщъыьэюя';
	} else if (
		(cp >= 0x00c0 && cp <= 0x024f) ||
		'ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖØÙÚÛÜÝÞßàáâãäåæçèéêëìíîïðñòóôõöøùúûüýþÿŒœ'.includes(secretChar)
	) {
		domain = 'ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖØÙÚÛÜÝÞßàáâãäåæçèéêëìíîïðñòóôõöøùúûüýþÿŒœ';
	} else if (cp >= 0x0370 && cp <= 0x03ff) {
		domain = 'ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩαβγδεζηθικλμνξοπρστυφχψωΆΈΉΊΌΎΏάέήίόύώΪΫ';
	}

	const charList = Array.from(domain);
	for (let i = charList.length - 1; i > 0; i--) {
		const j = Math.floor(Math.random() * (i + 1));
		[charList[i], charList[j]] = [charList[j], charList[i]];
	}

	const directions: Direction[] = ['U', 'D', 'L', 'R'];
	const allPalette: Array<[string, string]> = [
		['yellow', '#D97706'],
		['green', '#059669'],
		['blue', '#2563EB'],
		['red', '#DC2626'],
		['purple', '#9333EA'],
		['orange', '#EA580C'],
		['cyan', '#0891B2'],
		['pink', '#DB2777'],
		['lime', '#65A30D'],
		['indigo', '#4F46E5'],
		['teal', '#0D9488'],
		['coral', '#E11D48'],
		['slate', '#475569'],
		['sky', '#0284C7'],
		['magenta', '#C026D3'],
		['brown', '#92400E']
	];
	if (options?.customLegend) {
		for (const k of Object.keys(options.customLegend)) {
			if (k !== 'skip' && !allPalette.some(([name]) => name === k)) {
				allPalette.push([k, options.customColors?.[k] || '#64748B']);
			}
		}
	}
	const shuffledPalette = [...allPalette];
	for (let i = shuffledPalette.length - 1; i > 0; i--) {
		const j = Math.floor(Math.random() * (i + 1));
		[shuffledPalette[i], shuffledPalette[j]] = [shuffledPalette[j], shuffledPalette[i]];
	}

	let legend: Record<string, Direction>;
	if (options?.customLegend && Object.keys(options.customLegend).length >= 4) {
		legend = { ...options.customLegend, skip: 'S' };
	} else {
		const pickedFour = shuffledPalette.slice(0, 4).map(([name]) => name);
		const shuffledDirs = [...directions];
		for (let i = shuffledDirs.length - 1; i > 0; i--) {
			const j = Math.floor(Math.random() * (i + 1));
			[shuffledDirs[i], shuffledDirs[j]] = [shuffledDirs[j], shuffledDirs[i]];
		}
		legend = {
			[pickedFour[0]]: shuffledDirs[0],
			[pickedFour[1]]: shuffledDirs[1],
			[pickedFour[2]]: shuffledDirs[2],
			[pickedFour[3]]: shuffledDirs[3],
			skip: 'S'
		};
	}

	const activeColors = Object.entries(legend)
		.filter(([k, v]) => k !== 'skip' && v !== 'S')
		.map(([k]) => k);
	const unmappedColors = allPalette
		.map(([name]) => name)
		.filter((name) => !activeColors.includes(name));

	// Uniform multi-hue distribution across 64 tiles so bucket counts never leak active colors
	const colorSlots: string[] = [];
	const nColors = Math.max(1, shuffledPalette.length);
	const baseCount = Math.floor(charList.length / nColors);
	const extra = charList.length % nColors;
	shuffledPalette.forEach(([name], idx) => {
		const count = baseCount + (idx < extra ? 1 : 0);
		for (let k = 0; k < count; k++) colorSlots.push(name);
	});
	for (let i = colorSlots.length - 1; i > 0; i--) {
		const j = Math.floor(Math.random() * (i + 1));
		[colorSlots[i], colorSlots[j]] = [colorSlots[j], colorSlots[i]];
	}

	const ensureInSlot = (ch: string, targetSlot: string) => {
		const currentIdx = charList.indexOf(ch);
		const targetPos = colorSlots.indexOf(targetSlot);
		if (currentIdx !== -1 && targetPos !== -1) {
			[charList[currentIdx], charList[targetPos]] = [charList[targetPos], charList[currentIdx]];
		} else if (targetPos !== -1) {
			charList[targetPos] = ch;
		}
	};

	if (options?.secretDirection === 'S') {
		ensureInSlot(secretChar, unmappedColors[0] || 'purple');
	} else if (options?.secretDirection) {
		const wantedColor =
			activeColors.find((c) => legend[c] === options.secretDirection) || activeColors[0];
		ensureInSlot(secretChar, wantedColor);
	} else {
		// Keep ~20% Skip parity when allowSkip !== false, otherwise force one of the 4 active colors
		const shouldSkip = (options?.allowSkip ?? true) && Math.random() < 0.2;
		if (!shouldSkip && activeColors.length > 0) {
			const randomActive = activeColors[Math.floor(Math.random() * activeColors.length)];
			ensureInSlot(secretChar, randomActive);
		} else if (shouldSkip && unmappedColors.length > 0) {
			const randomUnmapped = unmappedColors[Math.floor(Math.random() * unmappedColors.length)];
			ensureInSlot(secretChar, randomUnmapped);
		}
	}

	const colorBuckets: Record<string, string[]> = {};
	for (const [name] of allPalette) colorBuckets[name] = [];
	let resolvedSecretColor = 'skip';
	for (let i = 0; i < charList.length; i++) {
		const col = colorSlots[i];
		colorBuckets[col].push(charList[i]);
		if (charList[i] === secretChar) {
			resolvedSecretColor = col;
		}
	}

	const chosenDirection: Direction = legend[resolvedSecretColor] || 'S';

	const buckets: ColorBuckets = {
		red: colorBuckets.red,
		green: colorBuckets.green,
		blue: colorBuckets.blue,
		yellow: colorBuckets.yellow
	};

	const colorsMap: Record<string, string> = {};
	for (const [name, hex] of allPalette) colorsMap[name] = hex;

	const hexChars = '0123456789abcdef';
	let payloadDigest = '';
	for (let i = 0; i < 64; i++) {
		payloadDigest += hexChars[Math.floor(Math.random() * 16)];
	}

	const challenge: ChallengeData = {
		session_id: sessionId,
		round,
		total_rounds: totalRounds,
		grid: charList.join(''),
		buckets,
		color_groups: buckets,
		color_buckets: colorBuckets,
		colors: colorsMap,
		expires_in_secs: timeoutSecs,
		timeout_remaining_secs: timeoutSecs,
		payload_digest: payloadDigest,
		key_fingerprint: 'SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U',
		created_at: new Date().toISOString(),
		expected_direction: chosenDirection
	};

	return {
		challenge,
		correctDirection: chosenDirection,
		secretChar,
		legend
	};
}

const EVAL_ACTIVE_KEY = 'humbled_eval_active_code';
const EVAL_BURNED_KEY = 'humbled_eval_burned_codes';

export function issueStandaloneEvalCode(): string {
	const code = String(Math.floor(100000 + Math.random() * 900000));
	if (typeof window !== 'undefined') {
		window.sessionStorage.setItem(
			EVAL_ACTIVE_KEY,
			JSON.stringify({ code, issuedAt: Date.now() })
		);
	}
	return code;
}

export function getActiveStandaloneEvalCode(): string | null {
	if (typeof window === 'undefined') return null;
	try {
		const raw = window.sessionStorage.getItem(EVAL_ACTIVE_KEY);
		if (!raw) return null;
		const parsed = JSON.parse(raw) as { code?: string };
		return parsed.code || null;
	} catch {
		return null;
	}
}

export function isStandaloneEvalCodeBurned(code: string): boolean {
	if (typeof window === 'undefined') return false;
	try {
		const raw = window.sessionStorage.getItem(EVAL_BURNED_KEY);
		const burned = raw ? (JSON.parse(raw) as string[]) : [];
		return burned.includes(code);
	} catch {
		return false;
	}
}

export function claimStandaloneEvalCode(
	rawCode: string
):
	| {
			ok: true;
			challenge: ChallengeData;
			correctDirection: Direction;
			passphrase: string;
			legend: Record<string, Direction>;
	  }
	| { ok: false; reason: 'consumed' | 'invalid'; error: string } {
	const clean = rawCode.replace(/[\s-]/g, '');
	if (!/^\d{6}$/.test(clean)) {
		return { ok: false, reason: 'invalid', error: 'Invalid 6-digit verification code format.' };
	}
	if (isStandaloneEvalCodeBurned(clean)) {
		return {
			ok: false,
			reason: 'consumed',
			error: 'This one-time device code has already been used or invalidated.'
		};
	}
	const active = getActiveStandaloneEvalCode();
	if (!active || active !== clean) {
		return {
			ok: false,
			reason: 'invalid',
			error: 'Unrecognized verification code. Issue a new code from your terminal or preview panel.'
		};
	}
	// Burn immediately on claim
	if (typeof window !== 'undefined') {
		window.sessionStorage.removeItem(EVAL_ACTIVE_KEY);
		const raw = window.sessionStorage.getItem(EVAL_BURNED_KEY);
		const burned = raw ? (JSON.parse(raw) as string[]) : [];
		if (!burned.includes(clean)) {
			burned.push(clean);
			window.sessionStorage.setItem(EVAL_BURNED_KEY, JSON.stringify(burned));
		}
	}
	const passphrase = 'ha';
	const mock = generateMockChallenge({
		round: 1,
		totalRounds: 2,
		secretChar: passphrase[0],
		timeoutSecs: 60
	});
	return {
		ok: true,
		challenge: mock.challenge,
		correctDirection: mock.correctDirection,
		passphrase,
		legend: mock.legend
	};
}

export async function startAdminSession(
	timeoutSecs = 900,
	apiBase?: string
): Promise<ApiResponse<{ session_id: string; device_code?: string; expires_at: number; timeout_secs: number }>> {
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/admin/login`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ timeout_secs: timeoutSecs })
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error starting admin session'
		};
	}
}

export async function validateAdminSession(
	token: string,
	apiBase?: string
): Promise<ApiResponse<{ valid: boolean; expires_at: number; message: string }>> {
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/admin/status?token=${encodeURIComponent(token)}`, {
			headers: { Accept: 'application/json' }
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error validating admin session'
		};
	}
}

export async function logoutAdminSession(
	token: string,
	apiBase?: string
): Promise<ApiResponse<{ success: boolean; message: string }>> {
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/admin/logout`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ token })
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error logging out'
		};
	}
}

export async function fetchAdminInfo(
	apiBase?: string
): Promise<ApiResponse<{ admin: { mode: string; provider: string; totp_configured: boolean; redacted_summary: string }; policy?: AuthPolicyInfo | null }>> {
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/admin/info`, {
			headers: { Accept: 'application/json' }
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error fetching admin info'
		};
	}
}

function sanitizePolicyResponse(res: ApiResponse<AuthPolicyInfo>): ApiResponse<AuthPolicyInfo> {
	if (res.ok && res.data && 'palette_colors' in res.data) {
		const { palette_colors: _omitted, ...rest } = res.data;
		return { ...res, data: rest };
	}
	return res;
}

export async function fetchAuthPolicy(apiBase?: string): Promise<ApiResponse<AuthPolicyInfo>> {
	if (isBleActive(apiBase)) {
		return sanitizePolicyResponse(
			await callBleOpcode<AuthPolicyInfo>(WASM_OP.GET_AUTH_POLICY)
		);
	}
	if (isWasmActive(apiBase)) {
		return sanitizePolicyResponse(
			await wasmEnclave.callOpcode<AuthPolicyInfo>(WASM_OP.GET_AUTH_POLICY)
		);
	}
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/admin/policy`, {
			headers: { Accept: 'application/json' }
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return { ok: false, error: 'Auth policy unavailable' };
		}
		return sanitizePolicyResponse((await res.json()) as ApiResponse<AuthPolicyInfo>);
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error fetching 1P* auth policy'
		};
	}
}

export async function updateAuthPolicy(
	payload: {
		token: string;
		ssh_min_rounds?: number;
		admin_min_rounds?: number;
		decoy_rounds_enabled?: boolean;
		new_password?: string;
	},
	apiBase?: string
): Promise<ApiResponse<AuthPolicyInfo>> {
	if (isBleActive(apiBase)) {
		return callBleOpcode<AuthPolicyInfo>(WASM_OP.UPDATE_AUTH_POLICY, payload);
	}
	if (isWasmActive(apiBase)) {
		return wasmEnclave.callOpcode<AuthPolicyInfo>(WASM_OP.UPDATE_AUTH_POLICY, payload);
	}
	const base = resolveBase(apiBase);
	try {
		const headers: Record<string, string> = {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		};
		if (payload.token) {
			headers['Authorization'] = `Bearer ${payload.token}`;
		}
		const res = await fetch(`${base}/api/admin/policy`, {
			method: 'POST',
			headers,
			body: JSON.stringify(payload)
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error updating 1P* auth policy'
		};
	}
}

export async function fetchAdminKeys(
	token = '',
	apiBase?: string
): Promise<ApiResponse<ListKeysResponse>> {
	const base = resolveBase(apiBase);
	try {
		const url = token
			? `${base}/api/admin/keys?token=${encodeURIComponent(token)}`
			: `${base}/api/admin/keys`;
		const headers: Record<string, string> = { Accept: 'application/json' };
		if (token) {
			headers['Authorization'] = `Bearer ${token}`;
		}
		const res = await fetch(url, { headers });
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error fetching admin keys'
		};
	}
}

export async function generateAdminKey(
	comment: string,
	token = '',
	apiBase?: string
): Promise<ApiResponse<GenerateKeyResponse>> {
	const base = resolveBase(apiBase);
	try {
		const headers: Record<string, string> = {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		};
		if (token) {
			headers['Authorization'] = `Bearer ${token}`;
		}
		const res = await fetch(`${base}/api/admin/keys/generate`, {
			method: 'POST',
			headers,
			body: JSON.stringify({ comment, token })
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error generating key'
		};
	}
}

export async function setActiveAdminKey(
	fingerprint: string,
	token = '',
	apiBase?: string
): Promise<ApiResponse<SetActiveKeyResponse>> {
	const base = resolveBase(apiBase);
	try {
		const headers: Record<string, string> = {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		};
		if (token) {
			headers['Authorization'] = `Bearer ${token}`;
		}
		const res = await fetch(`${base}/api/admin/keys/active`, {
			method: 'POST',
			headers,
			body: JSON.stringify({ fingerprint, token })
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error setting active key'
		};
	}
}

export async function deleteAdminKey(
	fingerprint: string,
	token = '',
	apiBase?: string
): Promise<ApiResponse<DeleteKeyResponse>> {
	const base = resolveBase(apiBase);
	try {
		const headers: Record<string, string> = {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		};
		if (token) {
			headers['Authorization'] = `Bearer ${token}`;
		}
		const res = await fetch(`${base}/api/admin/keys/delete`, {
			method: 'POST',
			headers,
			body: JSON.stringify({ fingerprint, token })
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error deleting key'
		};
	}
}

export async function fetchDabaoTelemetry(
	apiBase?: string,
	allowWasmFallback = false
): Promise<ApiResponse<DabaoSiliconTelemetry>> {
	if (isBleActive(apiBase)) {
		return callBleOpcode<DabaoSiliconTelemetry>(WASM_OP.GET_DABAO_TELEMETRY);
	}
	if (isWasmActive(apiBase)) {
		return wasmEnclave.callOpcode<DabaoSiliconTelemetry>(WASM_OP.GET_DABAO_TELEMETRY);
	}
	const base = resolveBase(apiBase);
	const httpRes = await fetchJsonOrNull<DabaoSiliconTelemetry>(`${base}/api/telemetry`, {
		headers: { Accept: 'application/json' }
	});
	if (httpRes) return httpRes;
	if (allowWasmFallback) {
		return wasmEnclave.callOpcode<DabaoSiliconTelemetry>(WASM_OP.GET_DABAO_TELEMETRY);
	}
	return { ok: false, error: 'Network error fetching telemetry' };
}

export async function triggerTamperSimulation(
	reason: string,
	token = '',
	apiBase?: string,
	allowWasmFallback = false
): Promise<ApiResponse<{ tampered: boolean; message: string }>> {
	if (isBleActive(apiBase)) {
		const res = await callBleOpcode<{ tampered: boolean; message: string }>(
			WASM_OP.TRIGGER_TAMPER,
			{ reason, token: token || undefined }
		);
		if (res.ok) void deviceStore.refresh();
		return res;
	}
	if (isWasmActive(apiBase)) {
		const res = await wasmEnclave.callOpcode<{ tampered: boolean; message: string }>(
			WASM_OP.TRIGGER_TAMPER,
			{ reason, token: token || undefined }
		);
		void deviceStore.refreshWasmSnapshot();
		return res;
	}
	const base = resolveBase(apiBase);
	const headers: Record<string, string> = {
		'Content-Type': 'application/json',
		Accept: 'application/json'
	};
	if (token) headers['Authorization'] = `Bearer ${token}`;
	const httpRes = await fetchJsonOrNull<{ tampered: boolean; message: string }>(
		`${base}/api/admin/tamper`,
		{
			method: 'POST',
			headers,
			body: JSON.stringify({ reason, token })
		}
	);
	if (httpRes) return httpRes;
	if (allowWasmFallback) {
		return wasmEnclave.callOpcode<{ tampered: boolean; message: string }>(
			WASM_OP.TRIGGER_TAMPER,
			{ reason, token: token || undefined }
		);
	}
	return { ok: false, error: 'Network error triggering tamper simulation' };
}

export async function fetchEventLog(
	correlationId = '',
	limit = 100,
	apiBase?: string,
	allowWasmFallback = false
): Promise<ApiResponse<GetEventLogResponse>> {
	if (isBleActive(apiBase)) {
		return callBleOpcode<GetEventLogResponse>(WASM_OP.GET_EVENT_LOG, {
			correlation_id: correlationId || undefined,
			limit
		});
	}
	if (isWasmActive(apiBase)) {
		return wasmEnclave.callOpcode<GetEventLogResponse>(WASM_OP.GET_EVENT_LOG, {
			correlation_id: correlationId || undefined,
			limit
		});
	}
	const base = resolveBase(apiBase);
	const origin = typeof window !== 'undefined' ? window.location.origin : 'http://127.0.0.1:9999';
	const url = new URL(`${base || ''}/api/events`, base || origin);
	if (correlationId) url.searchParams.set('correlation_id', correlationId);
	if (limit) url.searchParams.set('limit', String(limit));
	const httpRes = await fetchJsonOrNull<GetEventLogResponse>(url.toString(), {
		headers: { Accept: 'application/json' }
	});
	if (httpRes) return httpRes;
	if (allowWasmFallback) {
		return wasmEnclave.callOpcode<GetEventLogResponse>(WASM_OP.GET_EVENT_LOG, {
			correlation_id: correlationId || undefined,
			limit
		});
	}
	return { ok: false, error: 'Network error fetching event log' };
}

export async function resetEnclave(
	token = '',
	apiBase?: string,
	allowWasmFallback = false
): Promise<ApiResponse<ResetEnclaveResponse>> {
	if (isBleActive(apiBase)) {
		const res = await callBleOpcode<ResetEnclaveResponse>(WASM_OP.RESET_ENCLAVE, {
			token: token || undefined
		});
		if (res.ok) void deviceStore.refresh();
		return res;
	}
	if (isWasmActive(apiBase)) {
		const res = await wasmEnclave.resetEnclave<ResetEnclaveResponse>();
		void deviceStore.refreshWasmSnapshot();
		return res;
	}
	const base = resolveBase(apiBase);
	const headers: Record<string, string> = {
		'Content-Type': 'application/json',
		Accept: 'application/json'
	};
	if (token) headers['Authorization'] = `Bearer ${token}`;
	const httpRes = await fetchJsonOrNull<ResetEnclaveResponse>(`${base}/api/admin/reset`, {
		method: 'POST',
		headers,
		body: JSON.stringify({ token })
	});
	if (httpRes) return httpRes;
	if (allowWasmFallback) {
		return wasmEnclave.resetEnclave<ResetEnclaveResponse>();
	}
	return { ok: false, error: 'Network error resetting enclave' };
}

export async function simulateRollback(
	targetCounter: number,
	token = '',
	apiBase?: string,
	allowWasmFallback = false
): Promise<ApiResponse<SimulateRollbackResponse>> {
	if (isBleActive(apiBase)) {
		return callBleOpcode<SimulateRollbackResponse>(WASM_OP.SIMULATE_ROLLBACK, {
			target_counter: targetCounter,
			token: token || undefined
		});
	}
	if (isWasmActive(apiBase)) {
		return wasmEnclave.callOpcode<SimulateRollbackResponse>(WASM_OP.SIMULATE_ROLLBACK, {
			target_counter: targetCounter,
			token: token || undefined
		});
	}
	const base = resolveBase(apiBase);
	const headers: Record<string, string> = {
		'Content-Type': 'application/json',
		Accept: 'application/json'
	};
	if (token) headers['Authorization'] = `Bearer ${token}`;
	const httpRes = await fetchJsonOrNull<SimulateRollbackResponse>(`${base}/api/admin/rollback`, {
		method: 'POST',
		headers,
		body: JSON.stringify({ target_counter: targetCounter, token })
	});
	if (httpRes) return httpRes;
	if (allowWasmFallback) {
		return wasmEnclave.callOpcode<SimulateRollbackResponse>(WASM_OP.SIMULATE_ROLLBACK, {
			target_counter: targetCounter,
			token: token || undefined
		});
	}
	return { ok: false, error: 'Network error simulating rollback' };
}

export async function fetchSetupConfig(
	apiBase?: string
): Promise<ApiResponse<SetupConfigResponse>> {
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/setup/config`, {
			headers: { Accept: 'application/json' }
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error fetching setup configuration'
		};
	}
}

export async function fetchDiagnostics(
	apiBase?: string
): Promise<ApiResponse<DiagnosticsResponse>> {
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/diagnostics`, {
			headers: { Accept: 'application/json' }
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error fetching diagnostics'
		};
	}
}

export async function completeOnboarding(
	payload: CompleteOnboardingPayload,
	apiBase?: string
): Promise<ApiResponse<CompleteOnboardingResponse>> {
	if (isBleActive(apiBase)) {
		const res = await callBleOpcode<CompleteOnboardingResponse>(WASM_OP.COMPLETE_ONBOARDING, payload);
		if (res.ok) {
			void deviceStore.refresh();
		}
		return res;
	}
	if (isWasmActive(apiBase)) {
		const res = await wasmEnclave.callOpcode<CompleteOnboardingResponse>(
			WASM_OP.COMPLETE_ONBOARDING,
			payload
		);
		void deviceStore.refreshWasmSnapshot();
		return res;
	}
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/onboarding`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
			body: JSON.stringify(payload)
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return {
				ok: false,
				error: `Hardware relay unavailable (HTTP ${res.status})`
			};
		}
		return (await res.json()) as ApiResponse<CompleteOnboardingResponse>;
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Unable to reach hardware relay'
		};
	}
}

export async function fetchTransportConfig(
	apiBase?: string
): Promise<ApiResponse<TransportConfigInfo>> {
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/transport`, {
			headers: { Accept: 'application/json' }
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return { ok: false, error: 'Transport endpoint unavailable' };
		}
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error fetching transport configuration'
		};
	}
}

export async function updateTransportMode(
	mode: TransportMode,
	apiBase?: string
): Promise<ApiResponse<TransportConfigInfo>> {
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/transport`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
			body: JSON.stringify({ mode })
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return { ok: false, error: 'Hardware relay offline (saved locally)' };
		}
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error updating transport mode'
		};
	}
}

export async function fetchActivityStats(
	apiBase?: string
): Promise<ApiResponse<ActivityStatsResponse>> {
	const base = resolveBase(apiBase);
	try {
		const res = await fetch(`${base}/api/activity`, {
			headers: { Accept: 'application/json' }
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return { ok: false, error: 'Activity endpoint unavailable' };
		}
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error fetching hardware activity stats'
		};
	}
}
