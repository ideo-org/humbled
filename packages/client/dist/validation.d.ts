/**
 * Contract validation and safety checks.
 */
import { Direction, SubmitResponsePayload, CancelRequestPayload } from './types.js';
export declare class ContractValidationError extends Error {
    constructor(message: string);
}
export declare function validateDirection(val: unknown): val is Direction;
export declare function validateSessionId(val: unknown): val is string;
export declare function validateSubmitPayload(payload: unknown): SubmitResponsePayload;
export declare function validateCancelPayload(payload: unknown): CancelRequestPayload;
export declare function validatePayloadSize(bytes: number): void;
export declare function validateProtocolVersion(version: number): void;
//# sourceMappingURL=validation.d.ts.map