// Humbled v1.1.0: Hardened Web Bluetooth (BLE GATT) Transport & Paste Fallback Codec
// Matches docs/protocols/v1.1.0-ble-spec.md, apps/agent/src/v11_ble.rs, and sim/esp32/runner.py

export const BLE_SERVICE_UUID = '7a540001-686d-626c-6564-313130000001';
export const BLE_RX_CHAR_UUID = '7a540001-686d-626c-6564-313130000002';
export const BLE_TX_CHAR_UUID = '7a540001-686d-626c-6564-313130000003';
export const BLE_STATUS_CHAR_UUID = '7a540001-686d-626c-6564-313130000004';

export const HMBL_MAGIC = [0x48, 0x4d, 0x42, 0x4c] as const; // "HMBL"
export const HMBL_VERSION = 1;
export const HMBL_HEADER_LEN = 14;
export const HMBL_OP_PING = 0;
export const HMBL_OP_GET_VERSION = 1;
export const HMBL_OP_GET_PUBLIC_KEY = 4;
export const HMBL_OP_SIGN = 5;
export const HMBL_OP_BEGIN_SIGNING_REQUEST = 6;
export const HMBL_OP_GET_CHALLENGE = 7;
export const HMBL_OP_SUBMIT_RESPONSE = 8;
export const HMBL_OP_GET_SESSION_STATUS = 9;
export const HMBL_OP_CANCEL_REQUEST = 10;
export const HMBL_OP_GET_DABAO_TELEMETRY = 18;
export const HMBL_OP_CLAIM_DEVICE_CODE = 23;
export const HMBL_OP_GET_AUTH_POLICY = 24;

export const BLE_MAX_CHUNK_BYTES = 512;
export const BLE_MAX_FRAME_BYTES = 8192;
export const DEFAULT_LOCAL_PORT = '9999';
export const DEFAULT_LOCAL_AGENT_URL = 'http://127.0.0.1:9999';
export const DEFAULT_ESP32_SIM_URL = 'http://127.0.0.1:8080';

export interface FragmentParams {
	reqId: string;
	token: string;
	localPort: string;
	simUrl: string;
}

export interface BleSignRequestInput {
	reqId: string;
	keyFingerprint: string;
	payloadDigest: string;
	dataToSignB64: string;
}

/**
 * Validates `#port=` strictly as an unprivileged TCP port (`1024..=65535`) to prevent
 * URL/path/userinfo injection into loopback fetches (HMB-2026-016).
 */
export function validateLocalPort(rawPort: string | null | undefined): string {
	const trimmed = (rawPort ?? '').trim();
	if (!/^\d{1,5}$/.test(trimmed)) return DEFAULT_LOCAL_PORT;
	const parsed = Number(trimmed);
	if (!Number.isInteger(parsed) || parsed < 1024 || parsed > 65535) {
		return DEFAULT_LOCAL_PORT;
	}
	return String(parsed);
}

/**
 * Validates optional loopback ESP32 BLE simulator URL (`http://127.0.0.1:<port>` or `localhost`).
 */
export function validateLoopbackSimUrl(rawUrl: string | null | undefined): string {
	const trimmed = (rawUrl ?? '').trim();
	if (!trimmed) return DEFAULT_ESP32_SIM_URL;
	try {
		const u = new URL(trimmed);
		if (
			u.protocol === 'http:' &&
			u.hostname === '127.0.0.1' &&
			(!u.port || validateLocalPort(u.port) === u.port)
		) {
			return `${u.protocol}//${u.host}`;
		}
	} catch {
		// Fall back to default loopback simulator endpoint
	}
	return DEFAULT_ESP32_SIM_URL;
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
	const localPort = validateLocalPort(params.get('port'));
	const simUrl = validateLoopbackSimUrl(params.get('sim'));
	if (!reqId || !token) return null;
	return { reqId, token, localPort, simUrl };
}

export function base64ToBytes(b64: string): Uint8Array {
	const normalized = b64.replace(/-/g, '+').replace(/_/g, '/');
	const padLen = (4 - (normalized.length % 4)) % 4;
	const bin = atob(normalized + '='.repeat(padLen));
	const bytes = new Uint8Array(bin.length);
	for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
	return bytes;
}

export function hexToBytes(hex: string): Uint8Array {
	const clean = hex.trim();
	if (clean.length % 2 !== 0 || !/^[0-9a-fA-F]*$/.test(clean)) {
		throw new Error('Invalid hex string');
	}
	const out = new Uint8Array(clean.length / 2);
	for (let i = 0; i < out.length; i++) {
		out[i] = parseInt(clean.slice(i * 2, i * 2 + 2), 16);
	}
	return out;
}

export function bytesToBase64(bytes: Uint8Array): string {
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

export function encodeHmblFrame(op: number, reqId: number, payload: Uint8Array): Uint8Array {
	const frame = new Uint8Array(HMBL_HEADER_LEN + payload.byteLength);
	frame.set(HMBL_MAGIC, 0);
	frame[4] = HMBL_VERSION;
	frame[5] = op & 0xff;
	const view = new DataView(frame.buffer);
	view.setUint32(6, reqId >>> 0, false);
	view.setUint32(10, payload.byteLength >>> 0, false);
	frame.set(payload, HMBL_HEADER_LEN);
	return frame;
}

export function decodeHmblFrame(frame: Uint8Array): {
	version: number;
	status: number;
	reqId: number;
	payload: Uint8Array;
} {
	if (frame.byteLength < HMBL_HEADER_LEN) {
		throw new Error(`Truncated HMBL response (${frame.byteLength} bytes)`);
	}
	for (let i = 0; i < 4; i++) {
		if (frame[i] !== HMBL_MAGIC[i]) {
			throw new Error('Invalid HMBL magic bytes in BLE response');
		}
	}
	const version = frame[4];
	if (version !== HMBL_VERSION) {
		throw new Error(`Unsupported HMBL version: ${version}`);
	}
	const view = new DataView(frame.buffer, frame.byteOffset, frame.byteLength);
	const status = frame[5];
	const reqId = view.getUint32(6, false);
	const plen = view.getUint32(10, false);
	if (HMBL_HEADER_LEN + plen > frame.byteLength) {
		throw new Error('Incomplete HMBL response payload');
	}
	return {
		version,
		status,
		reqId,
		payload: frame.slice(HMBL_HEADER_LEN, HMBL_HEADER_LEN + plen)
	};
}

/**
 * Wraps a raw 64-byte Ed25519 signature (from `HUMBLED_SIG:<128-hex>:<owc>:<trng>` or hex)
 * into the OpenSSH wire signature blob: `u32(11) + "ssh-ed25519" + u32(64) + raw_sig64`.
 */
export function buildOpenSshEd25519SignatureBlob(sigHexOrLine: string): Uint8Array {
	const trimmed = sigHexOrLine.trim();
	const rawHex = trimmed.startsWith('HUMBLED_SIG:') ? trimmed.split(':')[1] || '' : trimmed;
	const rawSig = hexToBytes(rawHex);
	if (rawSig.byteLength !== 64) {
		throw new Error(`Expected 64-byte Ed25519 signature, got ${rawSig.byteLength} bytes`);
	}
	const alg = new TextEncoder().encode('ssh-ed25519');
	const blob = new Uint8Array(4 + alg.byteLength + 4 + rawSig.byteLength);
	const view = new DataView(blob.buffer);
	view.setUint32(0, alg.byteLength, false);
	blob.set(alg, 4);
	view.setUint32(4 + alg.byteLength, rawSig.byteLength, false);
	blob.set(rawSig, 8 + alg.byteLength);
	return blob;
}

/**
 * Encodes a v1 `HMBL` wire packet (`"HMBL" + ver + op + req_id + len + json_payload`).
 */
export function encodeHmblPacket(opcode: number, payload: unknown, reqId = 1): Uint8Array {
	const jsonBytes = new TextEncoder().encode(JSON.stringify(payload));
	return encodeHmblFrame(opcode, reqId, jsonBytes);
}

/**
 * Decodes and validates a v1 `HMBL` response packet from the ESP32 / Dabao bridge.
 */
export function decodeHmblResponsePacket(bytes: Uint8Array): {
	status: number;
	reqId: number;
	bodyText: string;
	json: Record<string, unknown> | null;
} {
	const decoded = decodeHmblFrame(bytes);
	const bodyText = new TextDecoder().decode(decoded.payload);
	let json: Record<string, unknown> | null = null;
	try {
		json = JSON.parse(bodyText) as Record<string, unknown>;
	} catch {
		json = null;
	}
	return { status: decoded.status, reqId: decoded.reqId, bodyText, json };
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

/**
 * Reassembles length-prefixed BLE TX notification chunks into a complete HMBL frame.
 */
export class BleFrameReassembler {
	private buf: number[] = [];
	private expectedLen: number | null = null;

	pushChunk(chunk: Uint8Array): Uint8Array | null {
		if (chunk.byteLength > BLE_MAX_CHUNK_BYTES) {
			throw new Error(`BLE RX/TX chunk exceeds ${BLE_MAX_CHUNK_BYTES} bytes`);
		}
		for (let i = 0; i < chunk.byteLength; i++) {
			this.buf.push(chunk[i]);
		}
		if (this.expectedLen === null && this.buf.length >= 4) {
			const header = new Uint8Array(this.buf.slice(0, 4));
			const len = new DataView(header.buffer).getUint32(0, false);
			if (len === 0 || len > BLE_MAX_FRAME_BYTES) {
				this.reset();
				throw new Error(`Invalid BLE frame length: ${len}`);
			}
			this.expectedLen = len;
		}
		if (this.expectedLen !== null && this.buf.length >= 4 + this.expectedLen) {
			const frame = new Uint8Array(this.buf.slice(4, 4 + this.expectedLen));
			this.reset();
			return frame;
		}
		return null;
	}

	reset(): void {
		this.buf = [];
		this.expectedLen = null;
	}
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

export interface BlePublicKeyInfo {
	owc: number;
	pubHex: string;
	fingerprint: string;
	authorizedKeysLine: string;
}

export interface BleTelemetryInfo {
	ok: boolean;
	status: string;
	owc: number;
	pubHex: string;
	raw: string;
}

export interface BleDeviceSession {
	mode: 'device' | 'simulator';
	deviceName: string;
	statusText: string;
	dabaoOnline?: boolean;
	firmwareVersion?: string;
	publicKeyInfo?: BlePublicKeyInfo | null;
	ping?: () => Promise<{ ok: boolean; dabao_online: boolean }>;
	getVersion?: () => Promise<{ name: string; version: string; dabao_online: boolean }>;
	getPublicKey?: () => Promise<BlePublicKeyInfo>;
	getTelemetry?: () => Promise<BleTelemetryInfo>;
	callHmbl?: (
		op: number,
		payload?: unknown
	) => Promise<{
		ok: boolean;
		status: number;
		json: Record<string, unknown> | null;
		bodyText: string;
	}>;
	onDisconnect?: (cb: () => void) => () => void;
	signPayload: (input: BleSignRequestInput) => Promise<Uint8Array>;
	disconnect: () => void;
}

function getRawDataFromInput(input: BleSignRequestInput): Uint8Array {
	return input.dataToSignB64
		? base64ToBytes(input.dataToSignB64)
		: new TextEncoder().encode(input.payloadDigest || input.reqId);
}

function buildSignHmblFrame(input: BleSignRequestInput, reqId = 1): Uint8Array {
	const rawData = getRawDataFromInput(input);
	return encodeHmblPacket(
		HMBL_OP_SIGN,
		{
			data: Array.from(rawData),
			key_fingerprint:
				input.keyFingerprint && input.keyFingerprint !== 'unknown'
					? input.keyFingerprint
					: undefined
		},
		reqId
	);
}

function extractSshSignatureFromHmbl(frame: Uint8Array): Uint8Array {
	const resp = decodeHmblResponsePacket(frame);
	if (resp.status !== 0) {
		throw new Error(
			(resp.json?.error as string) || resp.bodyText || 'ESP32 / Dabao rejected signing frame'
		);
	}
	if (typeof resp.json?.sig_line === 'string' && resp.json.sig_line.length > 0) {
		return buildOpenSshEd25519SignatureBlob(resp.json.sig_line);
	}
	const sigArr = resp.json?.ssh_signature_blob;
	if (!Array.isArray(sigArr) || sigArr.length === 0) {
		throw new Error('Missing signature in BLE HMBL response');
	}
	return new Uint8Array(sigArr.map((n) => Number(n) & 0xff));
}

interface WebBtCharacteristic {
	value?: DataView | null;
	readValue?: () => Promise<DataView>;
	writeValueWithResponse?: (value: BufferSource) => Promise<void>;
	writeValue?: (value: BufferSource) => Promise<void>;
	startNotifications: () => Promise<WebBtCharacteristic>;
	addEventListener: (type: string, listener: (ev: Event) => void) => void;
	removeEventListener: (type: string, listener: (ev: Event) => void) => void;
}

/**
 * Encodes a 32-byte raw Ed25519 public key into OpenSSH wire format + SHA256 fingerprint.
 */
export async function formatEd25519PublicKey(
	pubBytes: Uint8Array,
	comment = 'dabao@humbled-chip'
): Promise<{ fingerprint: string; authorizedKeysLine: string }> {
	if (pubBytes.byteLength !== 32) {
		throw new Error(`Expected 32-byte Ed25519 public key, got ${pubBytes.byteLength}`);
	}
	const alg = new TextEncoder().encode('ssh-ed25519');
	const wire = new Uint8Array(4 + alg.byteLength + 4 + 32);
	const view = new DataView(wire.buffer);
	view.setUint32(0, alg.byteLength, false);
	wire.set(alg, 4);
	view.setUint32(4 + alg.byteLength, 32, false);
	wire.set(pubBytes, 8 + alg.byteLength);

	const digest = await crypto.subtle.digest('SHA-256', wire);
	const fpB64 = bytesToBase64(new Uint8Array(digest)).replace(/=+$/g, '');
	const wireB64 = bytesToBase64(wire);
	return {
		fingerprint: `SHA256:${fpB64}`,
		authorizedKeysLine: `ssh-ed25519 ${wireB64} ${comment}`
	};
}

/**
 * Connects Chrome's Web Bluetooth GATT session to the ESP32 XX5R69 BLE bridge,
 * subscribes to TX/STATUS notifications, and executes length-prefixed HMBL frame exchange.
 */
export async function connectPhysicalBleBridge(): Promise<BleDeviceSession> {
	if (!isWebBluetoothAvailable()) {
		throw new Error('Web Bluetooth API is unavailable (requires Chrome on HTTPS or localhost)');
	}
	const bt = (navigator as unknown as {
		bluetooth: {
			requestDevice: (opts: unknown) => Promise<{
				name?: string;
				addEventListener?: (type: string, listener: () => void) => void;
				removeEventListener?: (type: string, listener: () => void) => void;
				gatt?: {
					connect: () => Promise<{
						disconnect: () => void;
						getPrimaryService: (uuid: string) => Promise<{
							getCharacteristic: (uuid: string) => Promise<WebBtCharacteristic>;
						}>;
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
	const service = await server.getPrimaryService(BLE_SERVICE_UUID);
	const rxChar = await service.getCharacteristic(BLE_RX_CHAR_UUID);
	const txChar = await service.getCharacteristic(BLE_TX_CHAR_UUID);
	const statusChar = await service.getCharacteristic(BLE_STATUS_CHAR_UUID).catch(() => null);

	let statusText = 'READY';
	if (statusChar?.readValue) {
		try {
			const initialStatus = await statusChar.readValue();
			statusText = new TextDecoder().decode(initialStatus) || 'READY';
		} catch {
			// Status characteristic read is informational.
		}
	}
	if (statusChar) {
		await statusChar.startNotifications().catch(() => undefined);
	}

	const reassembler = new BleFrameReassembler();
	let nextReqId = 1;
	let writeQueue = Promise.resolve();
	const pending = new Map<
		number,
		{
			resolve: (frame: Uint8Array) => void;
			reject: (err: Error) => void;
			timer: ReturnType<typeof setTimeout>;
		}
	>();

	const handleTxNotify = (ev: Event) => {
		const target = ev.target as unknown as WebBtCharacteristic;
		const dv = target?.value;
		if (!dv || dv.byteLength === 0) return;
		const chunk = new Uint8Array(dv.buffer, dv.byteOffset, dv.byteLength);
		try {
			const frameBytes = reassembler.pushChunk(chunk);
			if (!frameBytes) return;
			const decoded = decodeHmblFrame(frameBytes);
			const entry = pending.get(decoded.reqId);
			if (entry) {
				clearTimeout(entry.timer);
				pending.delete(decoded.reqId);
				entry.resolve(frameBytes);
			}
		} catch {
			reassembler.reset();
		}
	};

	txChar.addEventListener('characteristicvaluechanged', handleTxNotify);
	await txChar.startNotifications();

	const sendHmblFrame = (
		reqId: number,
		frame: Uint8Array,
		timeoutMs = 15000
	): Promise<Uint8Array> => {
		const chunks = chunkBleFrame(frame);
		const opPromise = new Promise<Uint8Array>((resolve, reject) => {
			const timer = setTimeout(() => {
				pending.delete(reqId);
				reject(new Error(`Timed out waiting for ESP32 BLE TX notification (${timeoutMs}ms)`));
			}, timeoutMs);
			pending.set(reqId, { resolve, reject, timer });
		});

		writeQueue = writeQueue
			.then(async () => {
				for (const chunk of chunks) {
					const copy = new Uint8Array(chunk);
					if (rxChar.writeValueWithResponse) {
						await rxChar.writeValueWithResponse(copy);
					} else if (rxChar.writeValue) {
						await rxChar.writeValue(copy);
					} else {
						throw new Error('BLE RX characteristic does not support writes');
					}
				}
			})
			.catch((err) => {
				const entry = pending.get(reqId);
				if (entry) {
					clearTimeout(entry.timer);
					pending.delete(reqId);
					entry.reject(err instanceof Error ? err : new Error(String(err)));
				}
			});

		return opPromise;
	};

	const disconnectListeners = new Set<() => void>();
	const handleGattDisconnected = () => {
		for (const entry of pending.values()) {
			clearTimeout(entry.timer);
			entry.reject(new Error('BLE device disconnected'));
		}
		pending.clear();
		for (const cb of disconnectListeners) cb();
	};
	device.addEventListener?.('gattserverdisconnected', handleGattDisconnected);

	const ping = async (): Promise<{ ok: boolean; dabao_online: boolean }> => {
		const reqId = nextReqId++;
		const frame = encodeHmblFrame(HMBL_OP_PING, reqId, new Uint8Array(0));
		const respFrame = await sendHmblFrame(reqId, frame, 5000);
		const resp = decodeHmblResponsePacket(respFrame);
		if (resp.status !== 0) {
			throw new Error((resp.json?.error as string) || 'ESP32 BLE bridge ping failed');
		}
		const dabaoOnline =
			resp.json && 'dabao_online' in resp.json ? Boolean(resp.json.dabao_online) : true;
		return { ok: true, dabao_online: dabaoOnline };
	};

	const getVersion = async (): Promise<{
		name: string;
		version: string;
		dabao_online: boolean;
	}> => {
		const reqId = nextReqId++;
		const frame = encodeHmblFrame(HMBL_OP_GET_VERSION, reqId, new Uint8Array(0));
		const respFrame = await sendHmblFrame(reqId, frame, 5000);
		const resp = decodeHmblResponsePacket(respFrame);
		if (resp.status !== 0 || !resp.json) {
			throw new Error((resp.json?.error as string) || 'Failed to read BLE bridge version');
		}
		return {
			name: String(resp.json.name || 'humbled-esp32-ble'),
			version: String(resp.json.version || '1.1.0'),
			dabao_online: Boolean(resp.json.dabao_online)
		};
	};

	const getPublicKey = async (): Promise<BlePublicKeyInfo> => {
		const reqId = nextReqId++;
		const frame = encodeHmblFrame(HMBL_OP_GET_PUBLIC_KEY, reqId, new Uint8Array(0));
		const respFrame = await sendHmblFrame(reqId, frame, 7000);
		const resp = decodeHmblResponsePacket(respFrame);
		if (resp.status !== 0 || !resp.json) {
			throw new Error((resp.json?.error as string) || 'Dabao public key unavailable over BLE');
		}
		const pubHex = String(resp.json.pub_hex || '');
		const owc = Number(resp.json.owc ?? 0);
		if (pubHex.length === 64) {
			const formatted = await formatEd25519PublicKey(hexToBytes(pubHex));
			return {
				owc,
				pubHex,
				fingerprint: formatted.fingerprint,
				authorizedKeysLine: formatted.authorizedKeysLine
			};
		}
		if (typeof resp.json.authorized_keys_line === 'string') {
			const rawArr = Array.isArray(resp.json.public_key_raw)
				? (resp.json.public_key_raw as number[])
				: [];
			const derivedHex = rawArr
				.map((b) => (Number(b) & 0xff).toString(16).padStart(2, '0'))
				.join('');
			return {
				owc,
				pubHex: derivedHex,
				fingerprint: String(resp.json.fingerprint || ''),
				authorizedKeysLine: resp.json.authorized_keys_line
			};
		}
		throw new Error('Dabao public key missing in BLE response');
	};

	const getTelemetry = async (): Promise<BleTelemetryInfo> => {
		const reqId = nextReqId++;
		const frame = encodeHmblFrame(HMBL_OP_GET_DABAO_TELEMETRY, reqId, new Uint8Array(0));
		const respFrame = await sendHmblFrame(reqId, frame, 7000);
		const resp = decodeHmblResponsePacket(respFrame);
		if (resp.status !== 0 || !resp.json) {
			throw new Error((resp.json?.error as string) || 'Dabao telemetry unavailable over BLE');
		}
		return {
			ok: true,
			status: String(resp.json.tamper_mesh_status || resp.json.status || 'READY'),
			owc: Number(resp.json.owc_monotonic_counter ?? resp.json.owc ?? 0),
			pubHex: String(resp.json.pub_hex || ''),
			raw: String(resp.json.raw || JSON.stringify(resp.json))
		};
	};

	let dabaoOnline = statusText === 'READY';
	let firmwareVersion = '';
	let publicKeyInfo: BlePublicKeyInfo | null = null;
	try {
		const pingInfo = await ping();
		dabaoOnline = pingInfo.dabao_online;
		const ver = await getVersion().catch(() => null);
		if (ver) {
			firmwareVersion = `${ver.name} v${ver.version}`;
		}
		if (dabaoOnline) {
			publicKeyInfo = await getPublicKey().catch(() => null);
		}
	} catch {
		// Keep initial GATT connection even if Dabao is temporarily absent or using web-bridge relay.
	}

	return {
		mode: 'device',
		deviceName: device.name || 'Humbled ESP32 BLE Bridge (XX5R69)',
		statusText,
		dabaoOnline,
		firmwareVersion,
		publicKeyInfo,
		ping,
		getVersion,
		getPublicKey,
		getTelemetry,
		callHmbl: async (op: number, payload?: unknown) => {
			const reqId = nextReqId++;
			const frame =
				payload === undefined
					? encodeHmblFrame(op, reqId, new Uint8Array(0))
					: encodeHmblPacket(op, payload, reqId);
			const respFrame = await sendHmblFrame(reqId, frame, 15000);
			const resp = decodeHmblResponsePacket(respFrame);
			return {
				ok: resp.status === 0,
				status: resp.status,
				json: resp.json,
				bodyText: resp.bodyText
			};
		},
		onDisconnect: (cb: () => void) => {
			disconnectListeners.add(cb);
			return () => disconnectListeners.delete(cb);
		},
		signPayload: async (input: BleSignRequestInput): Promise<Uint8Array> => {
			const reqId = nextReqId++;
			const frame = buildSignHmblFrame(input, reqId);
			const fullResponse = await sendHmblFrame(reqId, frame, 20000);
			return extractSshSignatureFromHmbl(fullResponse);
		},
		disconnect: () => {
			device.removeEventListener?.('gattserverdisconnected', handleGattDisconnected);
			txChar.removeEventListener('characteristicvaluechanged', handleTxNotify);
			for (const entry of pending.values()) {
				clearTimeout(entry.timer);
				entry.reject(new Error('BLE connection closed'));
			}
			pending.clear();
			server.disconnect();
		}
	};
}

/**
 * Connects to the Humbled ESP32 Virtual BLE GATT Emulator (`sim/esp32/runner.py`)
 * or test hook (`window.__humbledSimSign`) for CI and browser development without radio hardware.
 */
export async function connectVirtualBleSimulator(simBaseUrl: string): Promise<BleDeviceSession> {
	const validatedBase = validateLoopbackSimUrl(simBaseUrl);
	let bridgeReachable = false;
	let statusText = 'SIM_HOOK_READY';
	let deviceLabel = 'Simulated ESP32-WROOM-32 (XX5R69 BLE Emulator)';

	try {
		const res = await fetch(`${validatedBase}/api/esp32/ble/status`);
		if (res.ok) {
			const json = (await res.json()) as {
				ok?: boolean;
				state?: string;
				device?: string;
			};
			if (json.ok) {
				bridgeReachable = true;
				statusText = json.state || 'READY';
				if (json.device) deviceLabel = `${json.device} (Virtual GATT Emulator)`;
			}
		}
	} catch {
		// Virtual ESP32 server offline; E2E hook fallback still available
	}

	const sendVirtualHmbl = async (hmblPacket: Uint8Array): Promise<Uint8Array> => {
		const chunks = chunkBleFrame(hmblPacket);
		const reassembler = new BleFrameReassembler();
		let fullResponse: Uint8Array | null = null;

		for (let idx = 0; idx < chunks.length; idx++) {
			const res = await fetch(`${validatedBase}/api/esp32/ble/rx`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					chunk_b64: bytesToBase64(chunks[idx]),
					chunk_index: idx,
					total_chunks: chunks.length
				})
			});
			const json = (await res.json().catch(() => ({}))) as {
				ok?: boolean;
				error?: string;
				complete?: boolean;
				tx_chunks_b64?: string[];
			};
			if (!res.ok || !json.ok) {
				throw new Error(json.error || `ESP32 BLE emulator rejected RX chunk (${res.status})`);
			}
			if (json.complete && Array.isArray(json.tx_chunks_b64)) {
				for (const txB64 of json.tx_chunks_b64) {
					const decodedChunk = base64ToBytes(txB64);
					const assembled = reassembler.pushChunk(decodedChunk);
					if (assembled) {
						fullResponse = assembled;
						break;
					}
				}
			}
		}

		if (!fullResponse) {
			throw new Error('ESP32 BLE emulator did not emit a complete TX response frame');
		}
		return fullResponse;
	};

	let simNextReqId = 1;

	const simPing = async (): Promise<{ ok: boolean; dabao_online: boolean }> => {
		const reqId = simNextReqId++;
		const frame = encodeHmblFrame(HMBL_OP_PING, reqId, new Uint8Array(0));
		const respFrame = await sendVirtualHmbl(frame);
		const resp = decodeHmblResponsePacket(respFrame);
		if (resp.status !== 0) {
			throw new Error((resp.json?.error as string) || 'Virtual ESP32 BLE ping failed');
		}
		return { ok: true, dabao_online: true };
	};

	const simGetVersion = async () => {
		const reqId = simNextReqId++;
		const frame = encodeHmblFrame(HMBL_OP_GET_VERSION, reqId, new Uint8Array(0));
		const respFrame = await sendVirtualHmbl(frame);
		const resp = decodeHmblResponsePacket(respFrame);
		if (resp.status !== 0 || !resp.json) {
			throw new Error((resp.json?.error as string) || 'Failed to read virtual BLE version');
		}
		return {
			name: String(resp.json.name || 'humbled-esp32-ble-sim'),
			version: String(resp.json.version || '1.1.0'),
			dabao_online: true
		};
	};

	const simGetPublicKey = async (): Promise<BlePublicKeyInfo> => {
		const reqId = simNextReqId++;
		const frame = encodeHmblFrame(HMBL_OP_GET_PUBLIC_KEY, reqId, new Uint8Array(0));
		const respFrame = await sendVirtualHmbl(frame);
		const resp = decodeHmblResponsePacket(respFrame);
		if (resp.status !== 0 || !resp.json) {
			throw new Error((resp.json?.error as string) || 'Dabao public key unavailable over virtual BLE');
		}
		if (typeof resp.json.authorized_keys_line === 'string') {
			const rawArr = Array.isArray(resp.json.public_key_raw)
				? (resp.json.public_key_raw as number[])
				: [];
			const derivedHex = rawArr
				.map((b) => (Number(b) & 0xff).toString(16).padStart(2, '0'))
				.join('');
			return {
				owc: Number(resp.json.owc ?? 0),
				pubHex: derivedHex,
				fingerprint: String(resp.json.fingerprint || ''),
				authorizedKeysLine: resp.json.authorized_keys_line
			};
		}
		throw new Error('Dabao public key missing in virtual BLE response');
	};

	const simGetTelemetry = async (): Promise<BleTelemetryInfo> => {
		const reqId = simNextReqId++;
		const frame = encodeHmblFrame(HMBL_OP_GET_DABAO_TELEMETRY, reqId, new Uint8Array(0));
		const respFrame = await sendVirtualHmbl(frame);
		const resp = decodeHmblResponsePacket(respFrame);
		if (resp.status !== 0 || !resp.json) {
			throw new Error((resp.json?.error as string) || 'Telemetry unavailable over virtual BLE');
		}
		return {
			ok: true,
			status: String(resp.json.tamper_mesh_status || resp.json.status || 'READY'),
			owc: Number(resp.json.owc_monotonic_counter ?? 0),
			pubHex: String(resp.json.pub_hex || ''),
			raw: JSON.stringify(resp.json)
		};
	};

	let simDabaoOnline = false;
	let simFirmwareVersion = 'esp32-ble-sim v1.1.0';
	let simPublicKeyInfo: BlePublicKeyInfo | null = null;
	if (bridgeReachable && statusText === 'READY') {
		try {
			await simPing();
			simDabaoOnline = true;
			const ver = await simGetVersion().catch(() => null);
			if (ver) simFirmwareVersion = `${ver.name} v${ver.version}`;
			simPublicKeyInfo = await simGetPublicKey().catch(() => null);
			const telem = await simGetTelemetry().catch(() => null);
			if (telem && simPublicKeyInfo) {
				simPublicKeyInfo.owc = telem.owc;
			}
		} catch {
			// Virtual bridge reachable, signer offline
		}
	}

	return {
		mode: 'simulator',
		deviceName: deviceLabel,
		statusText,
		dabaoOnline: simDabaoOnline,
		firmwareVersion: simFirmwareVersion,
		publicKeyInfo: simPublicKeyInfo,
		ping: simPing,
		getVersion: simGetVersion,
		getPublicKey: simGetPublicKey,
		getTelemetry: simGetTelemetry,
		callHmbl: async (op: number, payload?: unknown) => {
			if (!bridgeReachable) {
				throw new Error(
					`ESP32 BLE emulator unreachable at ${validatedBase} and no simulator hook attached`
				);
			}
			const reqId = simNextReqId++;
			const hmblPacket =
				payload === undefined
					? encodeHmblFrame(op, reqId, new Uint8Array(0))
					: encodeHmblPacket(op, payload, reqId);
			const fullResponse = await sendVirtualHmbl(hmblPacket);
			const resp = decodeHmblResponsePacket(fullResponse);
			return {
				ok: resp.status === 0,
				status: resp.status,
				json: resp.json,
				bodyText: resp.bodyText
			};
		},
		signPayload: async (input: BleSignRequestInput) => {
			const testSigHook = (window as unknown as { __humbledSimSign?: () => Promise<string> })
				.__humbledSimSign;
			if (typeof testSigHook === 'function') {
				const b64 = await testSigHook();
				return base64ToBytes(b64);
			}

			if (!bridgeReachable) {
				throw new Error(
					`ESP32 BLE emulator unreachable at ${validatedBase} and no simulator hook attached`
				);
			}

			const hmblPacket = buildSignHmblFrame(input, simNextReqId++);
			const fullResponse = await sendVirtualHmbl(hmblPacket);
			return extractSshSignatureFromHmbl(fullResponse);
		},
		disconnect: () => {}
	};
}
