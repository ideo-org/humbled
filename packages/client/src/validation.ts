/**
 * Contract validation and safety checks.
 */

import {
  Direction,
  MAX_PAYLOAD_LEN,
  PROTOCOL_MAGIC,
  PROTOCOL_VERSION,
  SubmitResponsePayload,
  CancelRequestPayload
} from './types.js';

export class ContractValidationError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'ContractValidationError';
  }
}

export function validateDirection(val: unknown): val is Direction {
  return typeof val === 'string' && ['U', 'D', 'L', 'R', 'S'].includes(val);
}

export function validateSessionId(val: unknown): val is string {
  return typeof val === 'string' && val.trim().length > 0 && val.length <= 128;
}

export function validateSubmitPayload(payload: unknown): SubmitResponsePayload {
  if (!payload || typeof payload !== 'object') {
    throw new ContractValidationError('Payload must be a non-null object');
  }

  const p = payload as Partial<SubmitResponsePayload>;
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

export function validateCancelPayload(payload: unknown): CancelRequestPayload {
  if (!payload || typeof payload !== 'object') {
    throw new ContractValidationError('Payload must be a non-null object');
  }

  const p = payload as Partial<CancelRequestPayload>;
  if (!validateSessionId(p.session_id)) {
    throw new ContractValidationError('session_id must be a non-empty string <= 128 characters');
  }

  return {
    session_id: p.session_id
  };
}

export function validatePayloadSize(bytes: number): void {
  if (bytes > MAX_PAYLOAD_LEN) {
    throw new ContractValidationError(
      `Payload size ${bytes} exceeds maximum contract limit of ${MAX_PAYLOAD_LEN} bytes`
    );
  }
}

export function validateProtocolVersion(version: number): void {
  if (version !== PROTOCOL_VERSION) {
    throw new ContractValidationError(
      `Unsupported protocol version ${version}. Expected version ${PROTOCOL_VERSION}`
    );
  }
}
