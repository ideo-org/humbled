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
	DabaoSiliconTelemetry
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

	const alphabet = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789#@!&%*?';
	const shuffled = [...alphabet].sort(() => 0.5 - Math.random());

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

	const redChars = shuffled.slice(0, 4);
	const greenChars = shuffled.slice(4, 8);
	const blueChars = shuffled.slice(8, 12);
	const yellowChars = shuffled.slice(12, 16);

	const buckets: ColorBuckets = {
		red: redChars,
		green: greenChars,
		blue: blueChars,
		yellow: yellowChars
	};

	const secretChar = options?.secretChar || buckets[secretBucketName][0];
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
