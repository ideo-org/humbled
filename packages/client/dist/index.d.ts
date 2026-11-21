/**
 * @humbled/client
 * Shared application contract and request helpers for Humbled clients.
 */
export * from './types.js';
export * from './validation.js';
import { ApiResponse, ChallengeData, SignerInfo, SubmitResponsePayload, CancelRequestPayload } from './types.js';
export interface TransportClient {
    fetchChallenge(sessionId: string): Promise<ApiResponse<ChallengeData>>;
    submitResponse(payload: SubmitResponsePayload): Promise<ApiResponse<{
        status: string;
    }>>;
    cancelRequest(payload: CancelRequestPayload): Promise<ApiResponse<void>>;
    fetchInfo(): Promise<ApiResponse<SignerInfo>>;
    fetchStatus(sessionId: string): Promise<ApiResponse<{
        status?: string;
        state?: string;
    }>>;
}
export declare class HttpTransportClient implements TransportClient {
    private baseUrl;
    constructor(baseUrl?: string);
    fetchChallenge(sessionId: string): Promise<ApiResponse<ChallengeData>>;
    submitResponse(payload: SubmitResponsePayload): Promise<ApiResponse<{
        status: string;
    }>>;
    cancelRequest(payload: CancelRequestPayload): Promise<ApiResponse<void>>;
    fetchInfo(): Promise<ApiResponse<SignerInfo>>;
    fetchStatus(sessionId: string): Promise<ApiResponse<{
        status?: string;
        state?: string;
    }>>;
}
//# sourceMappingURL=index.d.ts.map