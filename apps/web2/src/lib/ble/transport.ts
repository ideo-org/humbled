// Humbled v1.1.0: Web Bluetooth (BLE GATT) Transport & Paste Fallback Codec
// Matches docs/v1.1.0-ble-spec.md and apps/agent/src/v11_ble.rs

export const BLE_SERVICE_UUID = '7a540001-686d-626c-6564-313130000001';
export const BLE_RX_CHAR_UUID = '7a540001-686d-626c-6564-313130000002';
export const BLE_TX_CHAR_UUID = '7a540001-686d-626c-6564-313130000003';
export const BLE_STATUS_CHAR_UUID = '7a540001-686d-626c-6564-313130000004';

export const BLE_MAX_CHUNK_BYTES = 512;
export const BLE_MAX_FRAME_BYTES = 4096;
export const DEFAULT_LOCAL_AGENT_URL = 'http://127.0.0.1:9999';

export interface FragmentParams {
	reqId: string;
	token: string;
	localPort: string;
}

/**
 * Parses `#req=<id>&tok=<token>` from the URL fragment (never sent to servers).
 */
export function parseSignFragment(hash: string): FragmentParams | null {
	const cleaned = hash.startsWith('#') ? hash.slice(1) : hash;
	if (!cleaned) return null;
	const params = new URLSearchParams(cleaned);
	const reqId = (params.get('req') ?? '').trim();
	const token = (params.get('tok') ?? '').trim();
	const localPort = (params.get('port') ?? '9999').trim();
	if (!reqId || !token) return null;
	return { reqId, token, localPort };
}

/**
 * Splits a length-prefixed HMBL frame into <=512-byte BLE GATT write chunks.
 */
export function chunkBleFrame(payload: Uint8Array): Uint8Array[] {
	if (payload.byteLength > BLE_MAX_FRAME_BYTES) {
		throw new Error(`BLE frame exceeds ${BLE_MAX_FRAME_BYTES} byte limit`);
	}
	const framed = new Uint8Array(4 + payload.byteLength);
	const view = new DataView(framed.buffer);
	view.setUint32(0, payload.byteLength, false);
	framed.set(payload, 4);

	const chunks: Uint8Array[] = [];
	for (let offset = 0; offset < framed.byteLength; offset += BLE_MAX_CHUNK_BYTES) {
		chunks.push(framed.slice(offset, offset + BLE_MAX_CHUNK_BYTES));
	}
	return chunks;
}

function bytesToBase64(bytes: Uint8Array): string {
	let bin = '';
	for (let i = 0; i < bytes.length; i++) {
		bin += String.fromCharCode(bytes[i]);
	}
	return btoa(bin);
}

function bytesToBase64UrlNoPad(bytes: Uint8Array): string {
	return bytesToBase64(bytes).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/g, '');
}

async function sha256Hex(text: string): Promise<string> {
	const encoded = new TextEncoder().encode(text);
	const digest = await crypto.subtle.digest('SHA-256', encoded);
	return Array.from(new Uint8Array(digest))
		.map((b) => b.toString(16).padStart(2, '0'))
		.join('');
}

/**
 * Builds the `HMBL1:<base64url>` single-use paste fallback string.
 * Contains only `{ v: 1, req_id, sig, sha256 }` — never any private key, seed, or token.
 */
export async function buildPasteFallbackString(
	reqId: string,
	signatureBytes: Uint8Array
): Promise<string> {
	const sigB64 = bytesToBase64(signatureBytes);
	const checksum = await sha256Hex(`v1|${reqId}|${sigB64}`);
	const envelope = JSON.stringify({
		v: 1,
		req_id: reqId,
		sig: sigB64,
		sha256: checksum
	});
	const envBytes = new TextEncoder().encode(envelope);
	return `HMBL1:${bytesToBase64UrlNoPad(envBytes)}`;
}

export function isWebBluetoothAvailable(): boolean {
	return typeof navigator !== 'undefined' && 'bluetooth' in navigator;
}

export interface BleDeviceSession {
	mode: 'device' | 'simulator';
	deviceName: string;
	disconnect: () => void;
}

/**
 * Starts Chrome's Web Bluetooth chooser from a user click gesture.
 */
export async function connectPhysicalBleBridge(): Promise<BleDeviceSession> {
	if (!isWebBluetoothAvailable()) {
		throw new Error('Web Bluetooth API is unavailable (requires Chrome on HTTPS or localhost)');
	}
	const bt = (navigator as unknown as {
		bluetooth: {
			requestDevice: (opts: unknown) => Promise<{
				name?: string;
				gatt?: {
					connect: () => Promise<{
						disconnect: () => void;
						getPrimaryService: (uuid: string) => Promise<unknown>;
					}>;
				};
			}>;
		};
	}).bluetooth;

	const device = await bt.requestDevice({
		filters: [{ services: [BLE_SERVICE_UUID] }],
		optionalServices: [BLE_SERVICE_UUID]
	});
	if (!device.gatt) {
		throw new Error('Selected BLE device has no GATT server');
	}
	const server = await device.gatt.connect();
	await server.getPrimaryService(BLE_SERVICE_UUID);
	return {
		mode: 'device',
		deviceName: device.name || 'Humbled ESP32 BLE Bridge',
		disconnect: () => server.disconnect()
	};
}
