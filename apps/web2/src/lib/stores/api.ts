import type {
	ApiResponse,
	ChallengeData,
	ColorBuckets,
	Direction,
	SignerInfo,
	KeyEntry,
	ListKeysResponse,
	GenerateKeyResponse,
	SetActiveKeyResponse,
	DeleteKeyResponse,
	DabaoSiliconTelemetry,
	GetEventLogResponse,
	ResetEnclaveResponse,
	SimulateRollbackResponse,
	SetupConfigResponse,
	DiagnosticsResponse
} from '../types/protocol.js';

const DEFAULT_API_BASE = '';

export async function fetchChallenge(
	sessionId: string,
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<ChallengeData>> {
	try {
		const res = await fetch(`${apiBase}/api/challenge?session=${encodeURIComponent(sessionId)}`, {
			headers: { Accept: 'application/json' }
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return {
				ok: false,
				error:
					res.status === 404
						? `Session "${sessionId}" was not found or signer relay is offline (HTTP 404)`
						: `Signer relay returned HTTP ${res.status}`
			};
		}
		const json = (await res.json()) as ApiResponse<ChallengeData>;
		return json;
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error connecting to signer API'
		};
	}
}

export async function submitDirectionResponse(
	sessionId: string,
	round: number,
	response: Direction,
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<{ status: string }>> {
	try {
		const res = await fetch(`${apiBase}/api/response`, {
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
			return {
				ok: false,
				error: `Signer relay returned unexpected response (HTTP ${res.status})`
			};
		}
		const json = (await res.json()) as ApiResponse<{ status: string }>;
		return json;
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error submitting authorization'
		};
	}
}

export async function cancelSigningRequest(
	sessionId: string,
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<void>> {
	try {
		const res = await fetch(`${apiBase}/api/cancel`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ session_id: sessionId })
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return { ok: false, error: `Signer relay returned HTTP ${res.status}` };
		}
		const json = (await res.json()) as ApiResponse<void>;
		return json;
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error cancelling session'
		};
	}
}

export async function fetchSignerInfo(apiBase = DEFAULT_API_BASE): Promise<ApiResponse<SignerInfo>> {
	try {
		const res = await fetch(`${apiBase}/api/info`, {
			headers: { Accept: 'application/json' }
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return { ok: false, error: 'Signer relay offline' };
		}
		const json = (await res.json()) as ApiResponse<SignerInfo>;
		// Handle either nested or root level fields from server.py:
		if (json.ok && !json.data && (json.version || json.public_key)) {
			return {
				ok: true,
				data: {
					version: json.version,
					public_key: json.public_key
				}
			};
		}
		return json;
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Failed to query microkernel info'
		};
	}
}

export async function fetchSessionStatus(
	sessionId: string,
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<{ status?: string; state?: string }>> {
	try {
		const res = await fetch(`${apiBase}/api/status?session=${encodeURIComponent(sessionId)}`, {
			headers: { Accept: 'application/json' }
		});
		const contentType = res.headers.get('content-type') || '';
		if (!contentType.includes('application/json')) {
			return { ok: false, error: 'Signer relay offline' };
		}
		const json = (await res.json()) as ApiResponse<{ status?: string; state?: string }>;
		return json;
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Failed to poll session status'
		};
	}
}

/**
 * Generates synthetic mock challenge data for developer sandbox and offline test workflows
 */
export function generateMockChallenge(options?: {
	sessionId?: string;
	timeoutSecs?: number;
	secretChar?: string;
	secretDirection?: Direction;
}): { challenge: ChallengeData; correctDirection: Direction; secretChar: string } {
	const sessionId = options?.sessionId || `sess_${Math.random().toString(36).substring(2, 9)}`;
	const timeoutSecs = options?.timeoutSecs ?? 60;
	const secretChar = options?.secretChar || 'K';

	// Select matching 64-character domain palette based on target character script
	let domain = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789#$';
	const cp = secretChar.codePointAt(0) ?? 0;

	if ((cp >= 0x4e00 && cp <= 0x9fff) || (cp >= 0x3400 && cp <= 0x4dbf)) {
		domain = '日月星辰天地玄黄山水木火金石田土风雨雷电海川江河龙虎鸟兽鱼虫花草树竹春夏秋冬东西南北内外上下高低长短大小多女人父母兄弟福寿安康喜';
	} else if (
		(cp >= 0x1f300 && cp <= 0x1faff) ||
		(cp >= 0x2600 && cp <= 0x27bf) ||
		'🚀💎🔥⭐🎯🎨🎉🤖👀✨❤👍🙏😍😎🏆👑⚡🌟🌈🐱🐶🦊🐼🦁🐯🐸🍎🍕☕🎲🎸🎮🕹🔑🔒💡📡🛸🚁🚗🚴⛵⚓⏰⏳📦🎁🔔📣💬💭⚙🔧🛡🗡🔮🧿🪐☀🌙🌊🌲🌸'.includes(secretChar)
	) {
		domain = '🚀💎🔥⭐🎯🎨🎉🤖👀✨❤👍🙏😍😎🏆👑⚡🌟🌈🐱🐶🦊🐼🦁🐯🐸🍎🍕☕🎲🎸🎮🕹🔑🔒💡📡🛸🚁🚗🚴⛵⚓⏰⏳📦🎁🔔📣💬💭⚙🔧🛡🗡🔮🧿🪐☀🌙🌊🌲🌸';
	} else if (cp >= 0x0400 && cp <= 0x04ff) {
		domain = 'АБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдежзийклмнопрстуфхцчшщъыьэюя';
	} else if ((cp >= 0x00c0 && cp <= 0x024f) || 'ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖØÙÚÛÜÝÞßàáâãäåæçèéêëìíîïðñòóôõöøùúûüýþÿŒœ'.includes(secretChar)) {
		domain = 'ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖØÙÚÛÜÝÞßàáâãäåæçèéêëìíîïðñòóôõöøùúûüýþÿŒœ';
	} else if (cp >= 0x0370 && cp <= 0x03ff) {
		domain = 'ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩαβγδεζηθικλμνξοπρστυφχψωΆΈΉΊΌΎΏάέήίόύώΪΫ';
	}

	const charList = Array.from(domain);
	// Fisher-Yates shuffle
	for (let i = charList.length - 1; i > 0; i--) {
		const j = Math.floor(Math.random() * (i + 1));
		[charList[i], charList[j]] = [charList[j], charList[i]];
	}

	const directions: Direction[] = ['U', 'D', 'L', 'R'];
	const chosenDirection: Direction =
		options?.secretDirection || directions[Math.floor(Math.random() * directions.length)];

	const dirToColor: Record<Direction, keyof ColorBuckets> = {
		U: 'red',
		D: 'green',
		L: 'blue',
		R: 'yellow',
		S: 'red'
	};

	const secretBucketName = dirToColor[chosenDirection];

	const redChars = charList.slice(0, 16);
	const greenChars = charList.slice(16, 32);
	const blueChars = charList.slice(32, 48);
	const yellowChars = charList.slice(48, 64);

	const buckets: ColorBuckets = {
		red: redChars,
		green: greenChars,
		blue: blueChars,
		yellow: yellowChars
	};

	// Ensure secretChar is guaranteed present in the chosen secret bucket
	if (!buckets[secretBucketName].includes(secretChar)) {
		buckets[secretBucketName][0] = secretChar;
	}

	const hexChars = '0123456789abcdef';
	let payloadDigest = '';
	for (let i = 0; i < 64; i++) {
		payloadDigest += hexChars[Math.floor(Math.random() * 16)];
	}

	const challenge: ChallengeData = {
		session_id: sessionId,
		round: 1,
		buckets,
		color_groups: buckets,
		expires_in_secs: timeoutSecs,
		timeout_remaining_secs: timeoutSecs,
		payload_digest: payloadDigest,
		key_fingerprint: 'SHA256:d8N7xM9qP4zKv8Lm2Ts1W6yR0cBn5E3uHj9F4pA7o=',
		created_at: new Date().toISOString(),
		expected_direction: chosenDirection
	};

	return {
		challenge,
		correctDirection: chosenDirection,
		secretChar
	};
}

export async function startAdminSession(
	timeoutSecs = 900,
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<{ session_id: string; expires_at: number; timeout_secs: number }>> {
	try {
		const res = await fetch(`${apiBase}/api/admin/login`, {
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
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<{ valid: boolean; expires_at: number; message: string }>> {
	try {
		const res = await fetch(`${apiBase}/api/admin/status?token=${encodeURIComponent(token)}`, {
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
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<{ success: boolean; message: string }>> {
	try {
		const res = await fetch(`${apiBase}/api/admin/logout`, {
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
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<{ admin: { mode: string; provider: string; totp_configured: boolean; redacted_summary: string } }>> {
	try {
		const res = await fetch(`${apiBase}/api/admin/info`, {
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

export async function fetchAdminKeys(
	token = '',
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<ListKeysResponse>> {
	try {
		const url = token
			? `${apiBase}/api/admin/keys?token=${encodeURIComponent(token)}`
			: `${apiBase}/api/admin/keys`;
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
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<GenerateKeyResponse>> {
	try {
		const headers: Record<string, string> = {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		};
		if (token) {
			headers['Authorization'] = `Bearer ${token}`;
		}
		const res = await fetch(`${apiBase}/api/admin/keys/generate`, {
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
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<SetActiveKeyResponse>> {
	try {
		const headers: Record<string, string> = {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		};
		if (token) {
			headers['Authorization'] = `Bearer ${token}`;
		}
		const res = await fetch(`${apiBase}/api/admin/keys/active`, {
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
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<DeleteKeyResponse>> {
	try {
		const headers: Record<string, string> = {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		};
		if (token) {
			headers['Authorization'] = `Bearer ${token}`;
		}
		const res = await fetch(`${apiBase}/api/admin/keys/delete`, {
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
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<DabaoSiliconTelemetry>> {
	try {
		const res = await fetch(`${apiBase}/api/telemetry`, {
			headers: { Accept: 'application/json' }
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error fetching telemetry'
		};
	}
}

export async function triggerTamperSimulation(
	reason: string,
	token = '',
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<{ tampered: boolean; message: string }>> {
	try {
		const headers: Record<string, string> = {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		};
		if (token) {
			headers['Authorization'] = `Bearer ${token}`;
		}
		const res = await fetch(`${apiBase}/api/admin/tamper`, {
			method: 'POST',
			headers,
			body: JSON.stringify({ reason, token })
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error triggering tamper simulation'
		};
	}
}

export async function fetchEventLog(
	correlationId = '',
	limit = 100,
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<GetEventLogResponse>> {
	try {
		const url = new URL(`${apiBase}/api/events`, window.location.origin);
		if (correlationId) url.searchParams.set('correlation_id', correlationId);
		if (limit) url.searchParams.set('limit', String(limit));
		const res = await fetch(url.toString(), {
			headers: { Accept: 'application/json' }
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error fetching event log'
		};
	}
}

export async function resetEnclave(
	token = '',
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<ResetEnclaveResponse>> {
	try {
		const headers: Record<string, string> = {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		};
		if (token) {
			headers['Authorization'] = `Bearer ${token}`;
		}
		const res = await fetch(`${apiBase}/api/admin/reset`, {
			method: 'POST',
			headers,
			body: JSON.stringify({ token })
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error resetting enclave'
		};
	}
}

export async function simulateRollback(
	targetCounter: number,
	token = '',
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<SimulateRollbackResponse>> {
	try {
		const headers: Record<string, string> = {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		};
		if (token) {
			headers['Authorization'] = `Bearer ${token}`;
		}
		const res = await fetch(`${apiBase}/api/admin/rollback`, {
			method: 'POST',
			headers,
			body: JSON.stringify({ target_counter: targetCounter, token })
		});
		return await res.json();
	} catch (err) {
		return {
			ok: false,
			error: err instanceof Error ? err.message : 'Network error simulating rollback'
		};
	}
}

export async function fetchSetupConfig(
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<SetupConfigResponse>> {
	try {
		const res = await fetch(`${apiBase}/api/setup/config`, {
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
	apiBase = DEFAULT_API_BASE
): Promise<ApiResponse<DiagnosticsResponse>> {
	try {
		const res = await fetch(`${apiBase}/api/diagnostics`, {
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
