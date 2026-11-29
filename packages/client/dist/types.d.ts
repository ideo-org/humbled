/**
 * Humbled Unified Client Contract Types (PRD v0.3)
 * Shared across apps/web, apps/web2, and simulated ESP32 environments.
 */
export declare const PROTOCOL_MAGIC = "HMBL";
export declare const PROTOCOL_VERSION = 1;
export declare const MAX_PAYLOAD_LEN = 65536;
export declare const HEADER_LEN = 14;
export type Direction = 'U' | 'D' | 'L' | 'R' | 'S';
export type SessionState = 'Idle' | 'Loading' | 'Challenging' | 'Authorized' | 'Failed' | 'Expired' | 'Cancelled' | 'Error';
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
    legend?: Record<string, Direction>;
    expires_in_secs?: number;
    timeout_remaining_secs?: number;
    payload_digest: string;
    key_fingerprint?: string;
    created_at?: string;
    expected_direction?: Direction;
}
export interface VersionInfo {
    name: string;
    version: string;
    tagline: string;
    banner?: string;
    protocol?: number;
    implementation?: string;
}
export interface PublicKeyInfo {
    algorithm: string;
    public_key_raw?: number[];
    ssh_wire_blob?: number[];
    authorized_keys_line: string;
    fingerprint: string;
}
export interface SignerInfo {
    version?: VersionInfo;
    public_key?: PublicKeyInfo;
}
export interface ApiResponse<T = unknown> {
    ok: boolean;
    data?: T;
    error?: string;
    raw?: string;
    version?: VersionInfo;
    public_key?: PublicKeyInfo;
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
    state?: SessionState;
    message?: string;
    created_at?: number;
    expires_at?: number;
    payload_digest?: string;
}
export declare enum Opcode {
    Ping = 0,
    GetVersion = 1,
    GetCapabilities = 2,
    GenerateIdentity = 3,
    GetPublicKey = 4,
    Sign = 5,
    BeginSigningRequest = 6,
    GetChallenge = 7,
    SubmitResponse = 8,
    GetSessionStatus = 9,
    CancelRequest = 10
}
export declare enum StatusCode {
    Ok = 0,
    Error = 1
}
//# sourceMappingURL=types.d.ts.map