// Humbled WebHID Transport (RailBao Architecture)
// Direct 64-byte binary HMBL-HID communication with standalone `humbled-enclave`
// on Baochip-1x / Dabao (`VID = 0x1D50`, `PID = 0x6197`, `usagePage = 0xF1D0`).

import {
	decodeHmblResponsePacket,
	encodeHmblPacket,
	HMBL_OP_GET_DABAO_TELEMETRY,
	HMBL_OP_GET_PUBLIC_KEY,
	HMBL_OP_GET_VERSION
} from '../ble/transport.js';

export const BAOCHIP_DABAO_VID = 0x1d50;
export const BAOCHIP_DABAO_PID = 0x6197;
export const BAOCHIP_HID_USAGE_PAGE = 0xf1d0;

export const HID_PACKET_SIZE = 64;
export const HMBL_HID_CHANNEL = [0x48, 0x4d] as const; // "HM"
export const HMBL_HID_TAG = 0x05;
export const HID_INIT_HEADER_LEN = 9;
export const HID_CONT_HEADER_LEN = 5;
export const HID_INIT_DATA_LEN = HID_PACKET_SIZE - HID_INIT_HEADER_LEN; // 55
export const HID_CONT_DATA_LEN = HID_PACKET_SIZE - HID_CONT_HEADER_LEN; // 59

export interface HidDeviceLike {
	opened: boolean;
	productName?: string;
	open(): Promise<void>;
	close(): Promise<void>;
	sendReport(reportId: number, data: BufferSource): Promise<void>;
	addEventListener(type: string, listener: (event: Event) => void): void;
	removeEventListener(type: string, listener: (event: Event) => void): void;
}

interface NavigatorWithHid {
	hid?: {
		requestDevice(options: {
			filters: Array<{ vendorId: number; productId: number; usagePage?: number }>;
		}): Promise<HidDeviceLike[]>;
		getDevices(): Promise<HidDeviceLike[]>;
	};
}

export function isWebHidAvailable(): boolean {
	return typeof navigator !== 'undefined' && 'hid' in navigator;
}

/**
 * Encodes a complete binary HMBL frame into 64-byte HMBL-HID packets.
 */
export function encodeHidPackets(frame: Uint8Array): Uint8Array[] {
	if (frame.length === 0) {
		throw new Error('Cannot encode empty HMBL-HID frame');
	}
	const packets: Uint8Array[] = [];

	const first = new Uint8Array(HID_PACKET_SIZE);
	first[0] = HMBL_HID_CHANNEL[0];
	first[1] = HMBL_HID_CHANNEL[1];
	first[2] = HMBL_HID_TAG;
	first[3] = 0;
	first[4] = 0;
	const view = new DataView(first.buffer);
	view.setUint32(5, frame.length, false);

	const firstChunk = Math.min(frame.length, HID_INIT_DATA_LEN);
	first.set(frame.subarray(0, firstChunk), HID_INIT_HEADER_LEN);
	packets.push(first);

	let offset = firstChunk;
	let seq = 1;
	while (offset < frame.length) {
		const pkt = new Uint8Array(HID_PACKET_SIZE);
		pkt[0] = HMBL_HID_CHANNEL[0];
		pkt[1] = HMBL_HID_CHANNEL[1];
		pkt[2] = HMBL_HID_TAG;
		pkt[3] = (seq >> 8) & 0xff;
		pkt[4] = seq & 0xff;

		const chunk = Math.min(frame.length - offset, HID_CONT_DATA_LEN);
		pkt.set(frame.subarray(offset, offset + chunk), HID_CONT_HEADER_LEN);
		packets.push(pkt);

		offset += chunk;
		seq += 1;
	}

	return packets;
}

export class HidFrameAssembler {
	private expectedLen = 0;
	private nextSeq = 0;
	private buf: Uint8Array = new Uint8Array(0);
	private writePos = 0;
	private active = false;

	reset(): void {
		this.expectedLen = 0;
		this.nextSeq = 0;
		this.buf = new Uint8Array(0);
		this.writePos = 0;
		this.active = false;
	}

	pushPacket(pkt: Uint8Array): Uint8Array | null {
		if (pkt.length < HID_PACKET_SIZE) {
			throw new Error(`Short HID packet: ${pkt.length} bytes`);
		}
		if (pkt[0] !== HMBL_HID_CHANNEL[0] || pkt[1] !== HMBL_HID_CHANNEL[1]) {
			throw new Error(`Invalid HMBL-HID channel: ${pkt[0]},${pkt[1]}`);
		}
		if (pkt[2] !== HMBL_HID_TAG) {
			throw new Error(`Unexpected HMBL-HID tag: ${pkt[2]}`);
		}
		const seq = (pkt[3] << 8) | pkt[4];

		if (seq === 0) {
			const view = new DataView(pkt.buffer, pkt.byteOffset, pkt.byteLength);
			const totalLen = view.getUint32(5, false);
			if (totalLen === 0 || totalLen > 65550) {
				this.reset();
				throw new Error(`Invalid HMBL-HID total length: ${totalLen}`);
			}
			this.buf = new Uint8Array(totalLen);
			const take = Math.min(totalLen, HID_INIT_DATA_LEN);
			this.buf.set(pkt.subarray(HID_INIT_HEADER_LEN, HID_INIT_HEADER_LEN + take), 0);
			this.writePos = take;
			if (this.writePos >= totalLen) {
				const done = this.buf;
				this.reset();
				return done;
			}
			this.expectedLen = totalLen;
			this.nextSeq = 1;
			this.active = true;
			return null;
		}

		if (!this.active) {
			throw new Error('Received continuation HID packet before init packet');
		}
		if (seq !== this.nextSeq) {
			const expected = this.nextSeq;
			this.reset();
			throw new Error(`Unexpected HMBL-HID seq: expected ${expected}, got ${seq}`);
		}

		const remaining = this.expectedLen - this.writePos;
		const take = Math.min(remaining, HID_CONT_DATA_LEN);
		this.buf.set(pkt.subarray(HID_CONT_HEADER_LEN, HID_CONT_HEADER_LEN + take), this.writePos);
		this.writePos += take;
		this.nextSeq += 1;

		if (this.writePos >= this.expectedLen) {
			const done = this.buf;
			this.reset();
			return done;
		}
		return null;
	}
}

export class WebHidSession {
	private device: HidDeviceLike;
	private nextReqId = 1;
	private queue: Promise<void> = Promise.resolve();

	constructor(device: HidDeviceLike) {
		this.device = device;
	}

	get deviceName(): string {
		return this.device.productName || 'Baochip Dabao (WebHID)';
	}

	async close(): Promise<void> {
		if (this.device.opened) {
			await this.device.close();
		}
	}

	async callHmbl<T = unknown>(opcode: number, payload: unknown = null, timeoutMs = 6000): Promise<T> {
		const run = async (): Promise<T> => {
			const reqId = this.nextReqId++;
			const frame = encodeHmblPacket(opcode, payload, reqId);
			const packets = encodeHidPackets(frame);
			const assembler = new HidFrameAssembler();

			const responsePromise = new Promise<Uint8Array>((resolve, reject) => {
				const timer = setTimeout(() => {
					this.device.removeEventListener('inputreport', onReport);
					reject(new Error(`WebHID HMBL timeout after ${timeoutMs}ms (op=${opcode})`));
				}, timeoutMs);

				const onReport = (ev: Event) => {
					const reportEvent = ev as Event & { data?: DataView };
					if (!reportEvent.data) return;
					const bytes = new Uint8Array(
						reportEvent.data.buffer,
						reportEvent.data.byteOffset,
						reportEvent.data.byteLength
					);
					try {
						const assembled = assembler.pushPacket(bytes);
						if (assembled) {
							clearTimeout(timer);
							this.device.removeEventListener('inputreport', onReport);
							resolve(assembled);
						}
					} catch (err) {
						clearTimeout(timer);
						this.device.removeEventListener('inputreport', onReport);
						reject(err);
					}
				};

				this.device.addEventListener('inputreport', onReport);
			});

			for (const pkt of packets) {
				await this.device.sendReport(0, pkt as unknown as BufferSource);
			}

			const rawResp = await responsePromise;
			const decoded = decodeHmblResponsePacket(rawResp);
			if (decoded.status !== 0) {
				throw new Error(decoded.bodyText || `HMBL error (op=${opcode})`);
			}
			return (decoded.json ?? decoded.bodyText) as T;
		};

		const next = this.queue.then(run, run);
		this.queue = next.then(
			() => undefined,
			() => undefined
		);
		return next;
	}

	async queryDeviceSummary(): Promise<{
		version: unknown;
		publicKey: unknown;
		telemetry: unknown;
	}> {
		const [version, publicKey, telemetry] = await Promise.all([
			this.callHmbl(HMBL_OP_GET_VERSION),
			this.callHmbl(HMBL_OP_GET_PUBLIC_KEY),
			this.callHmbl(HMBL_OP_GET_DABAO_TELEMETRY)
		]);
		return { version, publicKey, telemetry };
	}
}

export async function connectPhysicalWebHid(): Promise<WebHidSession> {
	if (!isWebHidAvailable()) {
		throw new Error('WebHID API is unavailable (requires Chrome/Edge/Chromium on HTTPS or localhost)');
	}
	const nav = navigator as unknown as NavigatorWithHid;
	const devices = await nav.hid!.requestDevice({
		filters: [
			{
				vendorId: BAOCHIP_DABAO_VID,
				productId: BAOCHIP_DABAO_PID,
				usagePage: BAOCHIP_HID_USAGE_PAGE
			}
		]
	});
	if (!devices || devices.length === 0) {
		throw new Error('No Baochip Dabao WebHID device selected');
	}
	const dev = devices[0];
	if (!dev.opened) {
		await dev.open();
	}
	return new WebHidSession(dev);
}
