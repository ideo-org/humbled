/**
 * @humbled/client
 * Shared application contract and request helpers for Humbled clients.
 */
export * from './types.js';
export * from './validation.js';
import { validateSubmitPayload, validateCancelPayload } from './validation.js';
export class HttpTransportClient {
    baseUrl;
    constructor(baseUrl = '') {
        this.baseUrl = baseUrl;
    }
    async fetchChallenge(sessionId) {
        const res = await fetch(`${this.baseUrl}/api/challenge?session=${encodeURIComponent(sessionId)}`, {
            headers: { Accept: 'application/json' }
        });
        return (await res.json());
    }
    async submitResponse(payload) {
        const validated = validateSubmitPayload(payload);
        const res = await fetch(`${this.baseUrl}/api/response`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(validated)
        });
        return (await res.json());
    }
    async cancelRequest(payload) {
        const validated = validateCancelPayload(payload);
        const res = await fetch(`${this.baseUrl}/api/cancel`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(validated)
        });
        return (await res.json());
    }
    async fetchInfo() {
        const res = await fetch(`${this.baseUrl}/api/info`, {
            headers: { Accept: 'application/json' }
        });
        return (await res.json());
    }
    async fetchStatus(sessionId) {
        const res = await fetch(`${this.baseUrl}/api/status?session=${encodeURIComponent(sessionId)}`, {
            headers: { Accept: 'application/json' }
        });
        return (await res.json());
    }
}
//# sourceMappingURL=index.js.map