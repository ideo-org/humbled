export type Direction = 'U' | 'D' | 'L' | 'R' | 'S';

export type SessionStatus =
	| 'Idle'
	| 'Loading'
	| 'Challenging'
	| 'Authorized'
	| 'Failed'
	| 'Expired'
	| 'Cancelled'
	| 'Error';

export interface ColorBuckets {
	red: string[];
	green: string[];
	blue: string[];
	yellow: string[];
}

export interface ChallengeData {
	session_id: string;
	round: number;
	total_rounds?: number;
	buckets?: ColorBuckets;
	color_groups?: ColorBuckets;
	expires_in_secs?: number;
	timeout_remaining_secs?: number;
	payload_digest: string;
	key_fingerprint?: string;
	created_at?: string;
	expected_direction?: Direction; // Developer sandbox mock metadata
}

export interface SignerInfo {
	version?: {
		protocol: number;
		implementation: string;
	};
	public_key?: {
		algorithm: string;
		authorized_keys_line: string;
		fingerprint: string;
	};
}

export interface ApiResponse<T = unknown> {
	ok: boolean;
	data?: T;
	error?: string;
	raw?: string;
	version?: SignerInfo['version'];
	public_key?: SignerInfo['public_key'];
}

export interface SubmitResponsePayload {
	session_id: string;
	round: number;
	response: Direction;
}

export interface CancelRequestPayload {
	session_id: string;
}

export interface SessionStatusResponse {
	session_id: string;
	status: string;
	state?: string;
}

export interface AdminSessionStartResponse {
	session_id: string;
	challenge_id: string;
	expires_at: number;
	timeout_secs: number;
}

export interface AdminValidateResponse {
	valid: boolean;
	expires_at: number;
	message: string;
}

export interface AdminLogoutResponse {
	success: boolean;
	message: string;
}
