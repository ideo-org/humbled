/**
 * @humbled/client
 * Shared application contract and request helpers for Humbled clients.
 */

export * from './types.js';
export * from './validation.js';

import {
  ApiResponse,
  ChallengeData,
  Direction,
  SignerInfo,
  SubmitResponsePayload,
  CancelRequestPayload
} from './types.js';
import {
  validateSubmitPayload,
  validateCancelPayload
} from './validation.js';

export interface TransportClient {
  fetchChallenge(sessionId: string): Promise<ApiResponse<ChallengeData>>;
  submitResponse(payload: SubmitResponsePayload): Promise<ApiResponse<{ status: string }>>;
  cancelRequest(payload: CancelRequestPayload): Promise<ApiResponse<void>>;
  fetchInfo(): Promise<ApiResponse<SignerInfo>>;
  fetchStatus(sessionId: string): Promise<ApiResponse<{ status?: string; state?: string }>>;
}

export class HttpTransportClient implements TransportClient {
  constructor(private baseUrl: string = '') {}

  async fetchChallenge(sessionId: string): Promise<ApiResponse<ChallengeData>> {
    const res = await fetch(`${this.baseUrl}/api/challenge?session=${encodeURIComponent(sessionId)}`, {
      headers: { Accept: 'application/json' }
    });
    return (await res.json()) as ApiResponse<ChallengeData>;
  }

  async submitResponse(payload: SubmitResponsePayload): Promise<ApiResponse<{ status: string }>> {
    const validated = validateSubmitPayload(payload);
    const res = await fetch(`${this.baseUrl}/api/response`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(validated)
    });
    return (await res.json()) as ApiResponse<{ status: string }>;
  }

  async cancelRequest(payload: CancelRequestPayload): Promise<ApiResponse<void>> {
    const validated = validateCancelPayload(payload);
    const res = await fetch(`${this.baseUrl}/api/cancel`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(validated)
    });
    return (await res.json()) as ApiResponse<void>;
  }

  async fetchInfo(): Promise<ApiResponse<SignerInfo>> {
    const res = await fetch(`${this.baseUrl}/api/info`, {
      headers: { Accept: 'application/json' }
    });
    return (await res.json()) as ApiResponse<SignerInfo>;
  }

  async fetchStatus(sessionId: string): Promise<ApiResponse<{ status?: string; state?: string }>> {
    const res = await fetch(`${this.baseUrl}/api/status?session=${encodeURIComponent(sessionId)}`, {
      headers: { Accept: 'application/json' }
    });
    return (await res.json()) as ApiResponse<{ status?: string; state?: string }>;
  }
}
