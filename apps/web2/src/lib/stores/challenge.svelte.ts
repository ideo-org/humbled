import type { ColorBuckets, Direction, SessionStatus } from '../types/protocol.js';
import {
	cancelSigningRequest,
	fetchChallenge,
	fetchSessionStatus,
	generateMockChallenge,
	submitDirectionResponse
} from './api.js';

export class ChallengeStore {
	sessionId = $state<string>('');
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
	remainingSeconds = $state<number>(60);
	selectedDirection = $state<Direction | null>(null);
	isSubmitting = $state<boolean>(false);
	errorMessage = $state<string | null>(null);
	adminToken = $state<string | null>(null);

	// Simulation / Mock parameters
	isMock = $state<boolean>(false);
	mockLatencyMs = $state<number>(200);
	expectedDirection = $state<Direction | null>(null);
	secretChar = $state<string | null>(null);

	private timerInterval: ReturnType<typeof setInterval> | null = null;
	private pollInterval: ReturnType<typeof setInterval> | null = null;

	canSubmit = $derived<boolean>(
		this.selectedDirection !== null && this.status === 'Challenging' && !this.isSubmitting
	);

	timerUrgency = $derived<'normal' | 'warning' | 'critical'>(
		this.remainingSeconds <= 9 ? 'critical' : this.remainingSeconds <= 29 ? 'warning' : 'normal'
	);

	constructor() {}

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
				if (this.remainingSeconds <= 0) {
					this.handleExpiration();
				}
			}
		}, 1000);
	}

	private handleExpiration() {
		this.clearTimers();
		this.remainingSeconds = 0;
		this.status = 'Expired';
	}

	startPolling() {
		if (this.pollInterval) clearInterval(this.pollInterval);
		this.pollInterval = setInterval(async () => {
			if (this.isSubmitting || this.status !== 'Challenging' || !this.sessionId || this.isMock) {
				return;
			}
			try {
				const res = await fetchSessionStatus(this.sessionId);
				if (res.ok && res.data) {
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
				// Ignore transient network errors during background poll
			}
		}, 2000);
	}

	async loadSession(sessionId: string) {
		this.clearTimers();
		this.isMock = false;
		this.sessionId = sessionId.trim();
		this.selectedDirection = null;
		this.errorMessage = null;

		if (!this.sessionId) {
			this.status = 'Idle';
			return;
		}

		this.status = 'Loading';

		const res = await fetchChallenge(this.sessionId);

		if (!res.ok || !res.data) {
			const err = res.error || 'Failed to retrieve challenge from microkernel';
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

		const data = res.data;
		this.round = data.round || 1;
		this.totalRounds = data.total_rounds || 1;
		this.digest = data.payload_digest || '';
		this.fingerprint = data.key_fingerprint || 'SHA256:d8N7xM9qP4zKv8Lm2Ts1W6yR0cBn5E3uHj9F4pA7o=';

		const buckets = data.buckets || data.color_groups;
		if (buckets) {
			this.buckets = {
				red: [...(buckets.red || [])],
				green: [...(buckets.green || [])],
				blue: [...(buckets.blue || [])],
				yellow: [...(buckets.yellow || [])]
			};
		}

		this.remainingSeconds = data.timeout_remaining_secs ?? data.expires_in_secs ?? 60;
		this.status = 'Challenging';

		this.startCountdown();
		this.startPolling();
	}

	initMock(options?: {
		sessionId?: string;
		timeoutSecs?: number;
		secretDirection?: Direction;
		secretChar?: string;
		latencyMs?: number;
	}) {
		this.clearTimers();
		this.isMock = true;
		this.mockLatencyMs = options?.latencyMs ?? 200;
		this.selectedDirection = null;
		this.errorMessage = null;

		const mock = generateMockChallenge({
			sessionId: options?.sessionId,
			timeoutSecs: options?.timeoutSecs ?? 60,
			secretDirection: options?.secretDirection,
			secretChar: options?.secretChar
		});

		this.sessionId = mock.challenge.session_id;
		this.round = mock.challenge.round;
		this.totalRounds = mock.challenge.total_rounds || 1;
		this.digest = mock.challenge.payload_digest;
		this.fingerprint = mock.challenge.key_fingerprint || '';
		this.buckets = mock.challenge.buckets!;
		this.remainingSeconds = mock.challenge.expires_in_secs!;
		this.expectedDirection = mock.correctDirection;
		this.secretChar = mock.secretChar;
		this.status = 'Challenging';

		this.startCountdown();
	}

	async submit() {
		if (!this.selectedDirection || this.status !== 'Challenging' || this.isSubmitting) return;

		this.isSubmitting = true;
		this.errorMessage = null;

		if (this.isMock) {
			if (this.mockLatencyMs > 0) {
				await new Promise((r) => setTimeout(r, this.mockLatencyMs));
			}
			this.clearTimers();
			this.isSubmitting = false;

			if (this.selectedDirection === this.expectedDirection) {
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
				this.selectedDirection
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
					// Round passed! Load next round challenge
					await this.loadSession(this.sessionId);
				} else {
					this.status = 'Failed';
				}
			} else {
				this.errorMessage = res.error || 'Submission rejected by microkernel';
				this.status = 'Failed';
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
				await cancelSigningRequest(currentSessionId);
			} catch {
				// Cancel best-effort
			}
		}
	}

	reset() {
		this.clearTimers();
		this.sessionId = '';
		this.status = 'Idle';
		this.selectedDirection = null;
		this.digest = '';
		this.errorMessage = null;
		this.adminToken = null;
		this.isSubmitting = false;
	}

	destroy() {
		this.clearTimers();
	}
}

export const challengeStore = new ChallengeStore();
