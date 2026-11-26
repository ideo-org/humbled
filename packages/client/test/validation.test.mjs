import test from 'node:test';
import assert from 'node:assert/strict';
import {
  ContractValidationError,
  MAX_PAYLOAD_LEN,
  PROTOCOL_MAGIC,
  PROTOCOL_VERSION,
  validateCancelPayload,
  validateDirection,
  validatePayloadSize,
  validateProtocolVersion,
  validateSessionId,
  validateSubmitPayload,
} from '../dist/index.js';

test('protocol constants match HMBL v1 contract', () => {
  assert.equal(PROTOCOL_MAGIC, 'HMBL');
  assert.equal(PROTOCOL_VERSION, 1);
  assert.equal(MAX_PAYLOAD_LEN, 65536);
});

test('validateDirection accepts valid directions and rejects invalid ones', () => {
  for (const dir of ['U', 'D', 'L', 'R', 'S']) {
    assert.equal(validateDirection(dir), true);
  }
  for (const bad of ['u', 'X', '', null, 1, 'UP']) {
    assert.equal(validateDirection(bad), false);
  }
});

test('validateSessionId enforces non-empty and <= 128 chars', () => {
  assert.equal(validateSessionId('sess-1234abcd'), true);
  assert.equal(validateSessionId('   '), false);
  assert.equal(validateSessionId('a'.repeat(129)), false);
});

test('validateSubmitPayload accepts valid payloads and rejects invalid fields', () => {
  const valid = validateSubmitPayload({ session_id: 'sess-abc', round: 1, response: 'U' });
  assert.deepEqual(valid, { session_id: 'sess-abc', round: 1, response: 'U' });

  assert.throws(() => validateSubmitPayload({ session_id: '', round: 1, response: 'U' }), ContractValidationError);
  assert.throws(() => validateSubmitPayload({ session_id: 'sess-abc', round: 0, response: 'U' }), ContractValidationError);
  assert.throws(() => validateSubmitPayload({ session_id: 'sess-abc', round: 1, response: 'Z' }), ContractValidationError);
});

test('validateCancelPayload enforces valid session_id', () => {
  assert.deepEqual(validateCancelPayload({ session_id: 'sess-xyz' }), { session_id: 'sess-xyz' });
  assert.throws(() => validateCancelPayload({}), ContractValidationError);
});

test('validatePayloadSize and validateProtocolVersion enforce boundaries', () => {
  validatePayloadSize(MAX_PAYLOAD_LEN);
  assert.throws(() => validatePayloadSize(MAX_PAYLOAD_LEN + 1), ContractValidationError);

  validateProtocolVersion(1);
  assert.throws(() => validateProtocolVersion(2), ContractValidationError);
});
