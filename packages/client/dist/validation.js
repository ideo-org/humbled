/**
 * Contract validation and safety checks.
 */
import { MAX_PAYLOAD_LEN, PROTOCOL_VERSION } from './types.js';
export class ContractValidationError extends Error {
    constructor(message) {
        super(message);
        this.name = 'ContractValidationError';
    }
}
export function validateDirection(val) {
    return typeof val === 'string' && ['U', 'D', 'L', 'R', 'S'].includes(val);
}
export function validateSessionId(val) {
    return typeof val === 'string' && val.trim().length > 0 && val.length <= 128;
}
export function validateSubmitPayload(payload) {
    if (!payload || typeof payload !== 'object') {
        throw new ContractValidationError('Payload must be a non-null object');
    }
    const p = payload;
    if (!validateSessionId(p.session_id)) {
        throw new ContractValidationError('session_id must be a non-empty string <= 128 characters');
    }
    if (typeof p.round !== 'number' || p.round < 1) {
        throw new ContractValidationError('round must be a positive integer');
    }
    if (!validateDirection(p.response)) {
        throw new ContractValidationError(`Invalid direction response: ${p.response}. Must be one of U, D, L, R, S`);
    }
    return {
        session_id: p.session_id,
        round: p.round,
        response: p.response
    };
}
export function validateCancelPayload(payload) {
    if (!payload || typeof payload !== 'object') {
        throw new ContractValidationError('Payload must be a non-null object');
    }
    const p = payload;
    if (!validateSessionId(p.session_id)) {
        throw new ContractValidationError('session_id must be a non-empty string <= 128 characters');
    }
    return {
        session_id: p.session_id
    };
}
export function validatePayloadSize(bytes) {
    if (bytes > MAX_PAYLOAD_LEN) {
        throw new ContractValidationError(`Payload size ${bytes} exceeds maximum contract limit of ${MAX_PAYLOAD_LEN} bytes`);
    }
}
export function validateProtocolVersion(version) {
    if (version !== PROTOCOL_VERSION) {
        throw new ContractValidationError(`Unsupported protocol version ${version}. Expected version ${PROTOCOL_VERSION}`);
    }
}
//# sourceMappingURL=validation.js.map