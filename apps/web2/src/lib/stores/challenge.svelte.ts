import type {
	ChallengeData,
	ColorBuckets,
	DeviceCodeErrorReason,
	Direction,
	SessionStatus
} from '../types/protocol.js';
import {
	cancelSigningRequest,
	claimDeviceCode,
	claimStandaloneEvalCode,
	fetchChallenge,
	fetchSessionStatus,
	generateMockChallenge,
	getActiveStandaloneEvalCode,
	isStandaloneEvalCodeBurned,
	submitDirectionResponse
} from './api.js';

export class ChallengeStore {
	apiBase = $state<string | undefined>(undefined);
	sessionId = $state<string>('');
	deviceCode = $state<string>('');
	round = $state<number>(1);
	totalRounds = $state<number>(1);
	status = $state<SessionStatus>('Idle');
	digest = $state<string>('');
	fingerprint = $state<string>('');
	buckets = $state<ColorBuckets>({
		red: [],
		green: [],
		blue: [],
		yellow: []
	});
	colorBuckets = $state<Record<string, string[]> | null>(null);
	grid = $state<string>('');
	colors = $state<Record<string, string> | null>(null);
	legend = $state<Record<string, Direction> | null>(null);
	remainingSeconds = $state<number>(60);
	selectedDirection = $state<Direction | null>(null);
	isSubmitting = $state<boolean>(false);
	errorMessage = $state<string | null>(null);
	deviceCodeErrorReason = $state<DeviceCodeErrorReason>(null);
	adminToken = $state<string | null>(null);

	// Sandbox / Preview simulation parameters (1P* multi-round passphrase)
	isMock = $state<boolean>(false);
	mockLatencyMs = $state<number>(200);
	expectedDirection = $state<Direction | null>(null);
	mockPassphrase = $state<string>('ha');
	private mockLegend: Record<string, Direction> | null = null;
	private mockFailedDuringRun = false;

	private timerInterval: ReturnType<typeof setInterval> | null = null;
	private pollInterval: ReturnType<typeof setInterval> | null = null;

	canSubmit = $derived<boolean>(
		this.selectedDirection !== null && this.status === 'Challenging' && !this.isSubmitting
	);

	timerUrgency = $derived<'normal' | 'warning' | 'critical' | 'timeout'>(
		this.remainingSeconds <= 0
			? 'timeout'
			: this.remainingSeconds <= 9
				? 'critical'
				: this.remainingSeconds <= 29
					? 'warning'
					: 'normal'
	);

	selectDirection(direction: Direction) {
		if (this.status !== 'Challenging' || this.isSubmitting) return;
		this.selectedDirection = direction;
	}

	clearTimers() {
		if (this.timerInterval) {
			clearInterval(this.timerInterval);
			this.timerInterval = null;
		}
		if (this.pollInterval) {
			clearInterval(this.pollInterval);
			this.pollInterval = null;
		}
	}

	startCountdown() {
		if (this.timerInterval) clearInterval(this.timerInterval);
		this.timerInterval = setInterval(() => {
			if (this.remainingSeconds > 0) {
				this.remainingSeconds--;
				if (this.remainingSeconds <= 0 && this.isMock) {
					this.handleExpiration();
				}
			}
		}, 1000);
	}

	private handleExpiration() {
		// Don't change status to 'Expired' - let user attempt to submit
		// The backend will return an error if the session actually expired
		// This just stops the timer and shows timeout urgency in the UI
		this.clearTimers();
		this.remainingSeconds = 0;
		// Status remains 'Challenging' so user can attempt to submit
	}

	startPolling() {
		if (this.pollInterval) clearInterval(this.pollInterval);
		this.pollInterval = setInterval(async () => {
			if (this.isSubmitting || this.status !== 'Challenging' || !this.sessionId || this.isMock) {
				return;
			}
			try {
				const res = await fetchSessionStatus(this.sessionId, this.apiBase);
				if (res.ok && res.data) {
					const serverRemaining = res.data.timeout_remaining_secs ?? res.data.expires_in_secs;
					if (typeof serverRemaining === 'number' && Number.isFinite(serverRemaining)) {
						this.remainingSeconds = Math.max(0, Math.floor(serverRemaining));
					}
					const state = (res.data.status || res.data.state || '').toLowerCase();
					if (state.includes('authoriz') || state.includes('complete')) {
						this.clearTimers();
						this.status = 'Authorized';
					} else if (state.includes('fail')) {
						this.clearTimers();
						this.status = 'Failed';
					} else if (state.includes('expir')) {
						this.clearTimers();
						this.status = 'Expired';
					} else if (state.includes('cancel')) {
						this.clearTimers();
						this.status = 'Cancelled';
					}
				}
			} catch {
				// Ignore transient polling errors
			}
		}, 2000);
	}

	private applyChallengeData(data: ChallengeData) {
		this.sessionId = data.session_id;
		this.round = data.round || 1;
		this.totalRounds = data.total_rounds || 1;
		this.digest = data.payload_digest || '';
		this.fingerprint = data.key_fingerprint || 'SHA256:bT5+L9uKbDUZSYOoTt3wubfeQz4eGfqPY9xFnClUu5U';

		const buckets = data.buckets || data.color_groups;
		if (buckets) {
			this.buckets = {
				red: [...(buckets.red || [])],
				green: [...(buckets.green || [])],
				blue: [...(buckets.blue || [])],
				yellow: [...(buckets.yellow || [])]
			};
		}
		this.colorBuckets = data.color_buckets ? { ...data.color_buckets } : null;
		this.grid = data.grid || '';
		this.colors = data.colors ? { ...data.colors } : null;
		// Never retain or expose sealed 1P* legend mappings from live enclave challenges
		this.legend = this.isMock && data.legend ? { ...data.legend } : null;

		this.remainingSeconds = data.timeout_remaining_secs ?? data.expires_in_secs ?? 60;
		this.status = 'Challenging';

		this.startCountdown();
		if (!this.isMock) {
			this.startPolling();
		}
	}

	async claimDeviceSession(rawCode: string) {
		this.clearTimers();
		this.isMock = false;
		this.expectedDirection = null;
		this.mockLegend = null;
		this.mockFailedDuringRun = false;
		this.selectedDirection = null;
		this.errorMessage = null;
		this.deviceCodeErrorReason = null;

		const clean = rawCode.replace(/[\s-]/g, '');
		this.deviceCode = clean;

		if (!/^\d{6}$/.test(clean)) {
			this.deviceCodeErrorReason = 'invalid';
			this.errorMessage = 'Please enter a valid 6-digit verification code.';
			this.status = 'Error';
			return;
		}

		this.status = 'Loading';

		// Check local browser evaluation mode codes first (used when previewing without hardware relay)
		if (isStandaloneEvalCodeBurned(clean) || getActiveStandaloneEvalCode() === clean) {
			const evalRes = claimStandaloneEvalCode(clean);
			if (evalRes.ok) {
				this.isMock = true;
				this.mockLatencyMs = 150;
				this.mockPassphrase = evalRes.passphrase;
				this.mockLegend = evalRes.legend;
				this.mockFailedDuringRun = false;
				this.expectedDirection = evalRes.correctDirection;
				this.applyChallengeData(evalRes.challenge);
				return;
			}
			this.deviceCodeErrorReason = evalRes.reason;
			this.errorMessage = evalRes.error;
			this.status = 'Error';
			return;
		}

		const res = await claimDeviceCode(clean, this.apiBase);

		if (!res.ok || !res.data) {
			const err = res.error || 'Unable to verify one-time device code.';
			this.errorMessage = err;
			const lower = err.toLowerCase();
			if (lower.includes('already been used') || lower.includes('consumed') || lower.includes('invalidated')) {
				this.deviceCodeErrorReason = 'consumed';
				this.status = 'Error';
			} else if (lower.includes('expired')) {
				this.deviceCodeErrorReason = 'expired';
				this.status = 'Expired';
			} else if (
				lower.includes('offline') ||
				lower.includes('failed to fetch') ||
				lower.includes('networkerror') ||
				lower.includes('unable to reach') ||
				lower.includes('unavailable')
			) {
				this.deviceCodeErrorReason = 'offline';
				this.status = 'Error';
			} else {
				this.deviceCodeErrorReason = 'invalid';
				this.status = 'Error';
			}
			return;
		}

		this.applyChallengeData(res.data);
	}

	async loadSession(sessionId: string) {
		this.clearTimers();
		this.isMock = false;
		this.deviceCode = '';
		this.deviceCodeErrorReason = null;
		this.expectedDirection = null;
		this.mockLegend = null;
		this.mockFailedDuringRun = false;
		this.sessionId = sessionId.trim();
		this.selectedDirection = null;
		this.errorMessage = null;

		if (!this.sessionId) {
			this.status = 'Idle';
			return;
		}

		this.status = 'Loading';

		const res = await fetchChallenge(this.sessionId, this.apiBase);

		if (!res.ok || !res.data) {
			const err = res.error || 'Failed to retrieve challenge from enclave';
			this.errorMessage = err;
			const lower = err.toLowerCase();
			if (lower.includes('expired')) {
				this.status = 'Expired';
			} else if (lower.includes('failed')) {
				this.status = 'Failed';
			} else if (lower.includes('cancel')) {
				this.status = 'Cancelled';
			} else {
				this.status = 'Error';
			}
			return;
		}

		this.applyChallengeData(res.data);
	}

	initMock(options?: {
		sessionId?: string;
		timeoutSecs?: number;
		passphrase?: string;
		rounds?: number;
		secretDirection?: Direction;
		latencyMs?: number;
	}) {
		this.clearTimers();
		this.isMock = true;
		this.deviceCode = '';
		this.deviceCodeErrorReason = null;
		this.mockLatencyMs = options?.latencyMs ?? 200;
		this.selectedDirection = null;
		this.errorMessage = null;
		this.mockFailedDuringRun = false;

		const cleanPhrase = (options?.passphrase ?? 'ha').trim() || 'ha';
		this.mockPassphrase = cleanPhrase;
		const chars = Array.from(cleanPhrase);
		const totalRounds = Math.max(2, options?.rounds ?? chars.length);

		const mock = generateMockChallenge({
			sessionId: options?.sessionId,
			round: 1,
			totalRounds,
			timeoutSecs: options?.timeoutSecs ?? 60,
			secretDirection: options?.secretDirection,
			secretChar: chars[0]
		});

		this.mockLegend = mock.legend;
		this.expectedDirection = mock.correctDirection;
		this.applyChallengeData(mock.challenge);
	}

	async submit() {
		if (!this.selectedDirection || this.status !== 'Challenging' || this.isSubmitting) return;

		this.isSubmitting = true;
		this.errorMessage = null;

		if (this.isMock) {
			if (this.mockLatencyMs > 0) {
				await new Promise((r) => setTimeout(r, this.mockLatencyMs));
			}
			const roundOk = this.selectedDirection === this.expectedDirection;
			const nextFailed = this.mockFailedDuringRun || !roundOk;

			if (this.round < this.totalRounds) {
				this.mockFailedDuringRun = nextFailed;
				const nextRound = this.round + 1;
				const chars = Array.from(this.mockPassphrase || 'ha');
				const target = chars[(nextRound - 1) % chars.length];
				const nextMock = generateMockChallenge({
					sessionId: this.sessionId,
					round: nextRound,
					totalRounds: this.totalRounds,
					timeoutSecs: this.remainingSeconds > 0 ? this.remainingSeconds : 60,
					secretChar: target,
					customLegend: this.mockLegend ?? undefined
				});
				this.isSubmitting = false;
				this.selectedDirection = null;
				this.expectedDirection = nextMock.correctDirection;
				this.applyChallengeData(nextMock.challenge);
				return;
			}

			this.clearTimers();
			this.isSubmitting = false;

			if (!nextFailed) {
				this.status = 'Authorized';
			} else {
				this.status = 'Failed';
			}
			return;
		}

		try {
			const res = await submitDirectionResponse(
				this.sessionId,
				this.round,
				this.selectedDirection,
				this.apiBase
			);
			this.clearTimers();
			this.isSubmitting = false;

			if (res.ok && res.data) {
				const rawData = res.data as { status?: string; admin_token?: string };
				if (rawData.admin_token) {
					this.adminToken = rawData.admin_token;
				}
				const returnedStatus = (res.data.status || '').toLowerCase();
				if (returnedStatus.includes('authoriz') || returnedStatus.includes('complete')) {
					this.status = 'Authorized';
				} else if (returnedStatus.includes('challeng')) {
					await this.loadSession(this.sessionId);
				} else {
					this.status = 'Failed';
				}
			} else {
				const err = res.error || 'Submission rejected by enclave';
				this.errorMessage = err;
				const lower = err.toLowerCase();
				if (lower.includes('throttl') || lower.includes('wait') || lower.includes('rate')) {
					// Keep Challenging state active during exponential backoff cooldown
					this.status = 'Challenging';
					this.startCountdown();
					this.startPolling();
				} else if (lower.includes('locked out')) {
					this.status = 'Error';
				} else {
					this.status = 'Failed';
				}
			}
		} catch (err) {
			this.isSubmitting = false;
			this.errorMessage = err instanceof Error ? err.message : 'Error submitting response';
		}
	}

	async cancel() {
		if (this.status !== 'Challenging') return;

		this.clearTimers();
		const currentSessionId = this.sessionId;
		this.status = 'Cancelled';

		if (!this.isMock && currentSessionId) {
			try {
				await cancelSigningRequest(currentSessionId, this.apiBase);
			} catch {
				// Best-effort cancel
			}
		}
	}

	reset() {
		this.clearTimers();
		this.sessionId = '';
		this.deviceCode = '';
		this.deviceCodeErrorReason = null;
		this.status = 'Idle';
		this.selectedDirection = null;
		this.digest = '';
		this.errorMessage = null;
		this.adminToken = null;
		this.legend = null;
		this.isSubmitting = false;
		this.isMock = false;
	}

	destroy() {
		this.clearTimers();
	}
}

export const challengeStore = new ChallengeStore();
