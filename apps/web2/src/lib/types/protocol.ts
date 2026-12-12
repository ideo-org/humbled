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

export type DeviceCodeErrorReason = 'invalid' | 'consumed' | 'expired' | 'offline' | null;

export interface ColorBuckets {
	red: string[];
	green: string[];
	blue: string[];
	yellow: string[];
}

export interface ChallengeData {
	session_id: string;
	challenge_id?: string;
	round: number;
	total_rounds?: number;
	grid?: string;
	buckets?: ColorBuckets;
	color_groups?: ColorBuckets;
	color_buckets?: Record<string, string[]>;
	colors?: Record<string, string>;
	legend?: Record<string, Direction>;
	expires_in_secs?: number;
	timeout_remaining_secs?: number;
	payload_digest: string;
	key_fingerprint?: string;
	correlation_id?: string;
	created_at?: string;
	expected_direction?: Direction; // Sandbox simulation metadata
}

export interface AuthPolicyInfo {
	protocol: string;
	legend_rotation: string;
	ssh_min_rounds: number;
	admin_min_rounds: number;
	ssh_recent_failures: number;
	admin_recent_failures: number;
	ssh_effective_rounds: number;
	admin_effective_rounds: number;
	ssh_lockout_remaining_secs: number;
	admin_lockout_remaining_secs: number;
	decoy_rounds_enabled: boolean;
	password_configured: boolean;
	onboarded?: boolean;
	palette_colors?: Record<string, string>;
	round_timeout_secs?: number;
	cvd_safe?: boolean;
}

export interface CompleteOnboardingPayload {
	password: string;
	ssh_min_rounds?: number;
	decoy_rounds_enabled?: boolean;
	key_comment?: string;
	palette_colors?: Record<string, string>;
	legend?: Record<string, Direction>;
	round_timeout_secs?: number;
	cvd_safe?: boolean;
}

export interface CompleteOnboardingResponse {
	onboarded: boolean;
	public_key: NonNullable<SignerInfo['public_key']>;
	policy: AuthPolicyInfo;
	message: string;
}

export type TransportMode = 'both' | 'usb' | 'esp32';

export interface TransportConfigInfo {
	mode: TransportMode;
	usb_enabled: boolean;
	esp32_enabled: boolean;
	locked?: boolean;
	hardware_serial_attached?: boolean;
	available_routes?: string[];
}

export interface SignerAuthInfo {
	mode: string;
	provider: string;
	totp_augmented: boolean;
}

export interface SignerInfo {
	version?: {
		name?: string;
		version?: string;
		tagline?: string;
		banner?: string;
		protocol?: number;
		implementation?: string;
	};
	public_key?: {
		algorithm: string;
		authorized_keys_line: string;
		fingerprint: string;
	};
	auth?: SignerAuthInfo;
	transport?: TransportConfigInfo;
}

export interface ApiResponse<T = unknown> {
	ok: boolean;
	data?: T;
	error?: string;
	raw?: string;
	version?: SignerInfo['version'];
	public_key?: SignerInfo['public_key'];
	auth?: SignerAuthInfo;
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
	device_code?: string;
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

export interface KeyEntry {
	algorithm: string;
	fingerprint: string;
	comment: string;
	authorized_keys_line: string;
	public_key_raw: number[];
	ssh_wire_blob: number[];
	is_active: boolean;
	is_hardcoded: boolean;
	created_at: number;
}

export interface ListKeysResponse {
	keys: KeyEntry[];
	active_fingerprint: string;
}

export interface GenerateKeyResponse {
	key: KeyEntry;
	message: string;
}

export interface SetActiveKeyResponse {
	success: boolean;
	active_fingerprint: string;
	message: string;
}

export interface DeleteKeyResponse {
	success: boolean;
	message: string;
}

export interface DabaoSiliconTelemetry {
	hardware_enclave_active: boolean;
	silicon_target: string;
	trng_health_status: string;
	trng_reseed_count: number;
	trng_bytes_drawn: number;
	dpa_chaff_passes: number;
	owc_monotonic_counter: number;
	tamper_mesh_status: string;
	tamper_event_count: number;
	active_rram_slots: number;
}

export interface EventRecord {
	id: number;
	timestamp: number;
	correlation_id: string;
	provenance: string;
	category: string;
	summary: string;
	details?: string;
}

export interface GetEventLogResponse {
	events: EventRecord[];
	total_count: number;
}

export interface ResetEnclaveResponse {
	success: boolean;
	message: string;
	active_key_fingerprint: string;
	owc_counter: number;
	tampered: boolean;
}

export interface SimulateRollbackResponse {
	rejected: boolean;
	current_counter: number;
	attempted_counter: number;
	message: string;
}

export interface SetupConfigResponse {
	platform: string;
	identity_agent: string;
	config_snippet: string;
	authorized_keys_line: string;
	public_key?: Record<string, unknown>;
}

export interface DiagnosticItem {
	name: string;
	status: 'PASS' | 'FAIL' | 'WARN' | 'INFO';
	details: string;
}

export interface DiagnosticsResponse {
	all_healthy: boolean;
	diagnostics: DiagnosticItem[];
	telemetry?: DabaoSiliconTelemetry;
}

export interface ActivityDayEntry {
	date: string;
	success_count: number;
	failed_count: number;
	max_difficulty_rounds: number;
}

export interface DifficultyPoint {
	timestamp: number;
	ssh_effective_rounds: number;
	outcome: string;
}

export interface ActivityStatsResponse {
	days: ActivityDayEntry[];
	difficulty_history: DifficultyPoint[];
	total_success_year: number;
	total_failed_year: number;
	current_ssh_rounds: number;
	current_owc: number;
	tampered: boolean;
}
