import {
	connectPhysicalBleBridge,
	connectVirtualBleSimulator,
	DEFAULT_ESP32_SIM_URL,
	isWebBluetoothAvailable,
	type BleDeviceSession,
	type BleTelemetryInfo
} from '../ble/transport.js';
import {
	connectPhysicalWebHid,
	isWebHidAvailable,
	type WebHidSession
} from '../hid/transport.js';
import type { DabaoSiliconTelemetry, SignerInfo } from '../types/protocol.js';
import { relayStore } from './relay.svelte.js';
import { WASM_OP, wasmEnclave } from './wasm.svelte.js';

export type DeviceConnectionMode = 'disconnected' | 'ble' | 'webhid' | 'local' | 'simulator' | 'wasm';

export interface RememberedHardwareDevice {
	deviceName: string;
	fingerprint: string;
	authorizedKeysLine: string;
	transport: 'ble' | 'local';
	lastSeenAt: string;
}

const MODE_STORAGE_KEY = 'humbled_preferred_connection';
const REMEMBERED_HW_KEY = 'humbled_remembered_hardware';
const BT_ASSISTANT_DISMISSED_KEY = 'humbled_bt_assistant_dismissed';

function loadAssistantDismissed(): boolean {
	if (typeof window === 'undefined') return false;
	try {
		return window.localStorage.getItem(BT_ASSISTANT_DISMISSED_KEY) === '1';
	} catch {
		return false;
	}
}

function loadRememberedHardware(): RememberedHardwareDevice | null {
	if (typeof window === 'undefined') return null;
	try {
		const raw = window.localStorage.getItem(REMEMBERED_HW_KEY);
		if (!raw) return null;
		const parsed = JSON.parse(raw) as Partial<RememberedHardwareDevice>;
		if (parsed && parsed.fingerprint && parsed.authorizedKeysLine) {
			return {
				deviceName: parsed.deviceName || 'Humbled Hardware',
				fingerprint: parsed.fingerprint,
				authorizedKeysLine: parsed.authorizedKeysLine,
				transport: parsed.transport === 'ble' ? 'ble' : 'local',
				lastSeenAt: parsed.lastSeenAt || ''
			};
		}
	} catch {
		// Ignore malformed storage
	}
	return null;
}

class DeviceStore {
	mode = $state<DeviceConnectionMode>('disconnected');
	connecting = $state(false);
	connectingTarget = $state<'ble' | 'webhid' | 'local' | 'simulator' | 'wasm' | null>(null);
	modalOpen = $state(false);
	assistantOpen = $state(false);
	simulatorAssistantOpen = $state(false);
	daemonAssistantOpen = $state(false);
	assistantDismissed = $state<boolean>(loadAssistantDismissed());
	bluetoothAvailable = $state<boolean | null>(null);
	checkingBluetooth = $state(false);
	error = $state<string | null>(null);

	deviceName = $state('');
	firmwareVersion = $state('');
	statusText = $state('DISCONNECTED');
	dabaoOnline = $state(false);
	fingerprint = $state('');
	authorizedKeysLine = $state('');
	owcCounter = $state<number | null>(null);
	hardwareAttached = $state(false);
	totpAugmented = $state(false);
	backendOnboarded = $state(false);
	rememberedHardware = $state<RememberedHardwareDevice | null>(loadRememberedHardware());

	bleSession = $state<BleDeviceSession | null>(null);
	hidSession = $state<WebHidSession | null>(null);
	private detachBleDisconnect: (() => void) | null = null;
	private startupPromise: Promise<void> | null = null;

	get isConnected(): boolean {
		return this.mode !== 'disconnected';
	}

	get isSimulated(): boolean {
		return this.mode === 'wasm' || this.mode === 'simulator';
	}

	get isLocalRelay(): boolean {
		return this.mode === 'local' || this.mode === 'simulator';
	}

	get isHardwareOrSimulator(): boolean {
		return this.mode === 'ble' || this.mode === 'webhid' || this.mode === 'local' || this.mode === 'simulator';
	}

	get shortFingerprint(): string {
		if (!this.fingerprint) return '';
		const clean = this.fingerprint.replace(/^SHA256:/, '');
		if (clean.length <= 12) return clean;
		return `${clean.slice(0, 6)}…${clean.slice(-4)}`;
	}

	get transportBadge(): string {
		switch (this.mode) {
			case 'ble':
				return 'BLE GATT';
			case 'webhid':
				return 'USB HID';
			case 'local':
				return 'USB-C';
			case 'simulator':
				return 'BAO SIM';
			case 'wasm':
				return 'WASM SIM';
			default:
				return 'OFFLINE';
		}
	}

	get webBluetoothSupported(): boolean {
		return isWebBluetoothAvailable();
	}

	get webHidSupported(): boolean {
		return isWebHidAvailable();
	}

	openConnectModal() {
		this.error = null;
		this.assistantOpen = false;
		this.simulatorAssistantOpen = false;
		this.daemonAssistantOpen = false;
		this.modalOpen = true;
	}

	closeConnectModal() {
		this.modalOpen = false;
	}

	openSimulatorAssistant() {
		this.modalOpen = false;
		this.assistantOpen = false;
		this.daemonAssistantOpen = false;
		this.simulatorAssistantOpen = true;
	}

	closeSimulatorAssistant() {
		this.simulatorAssistantOpen = false;
	}

	openDaemonAssistant() {
		this.modalOpen = false;
		this.assistantOpen = false;
		this.simulatorAssistantOpen = false;
		this.daemonAssistantOpen = true;
	}

	closeDaemonAssistant() {
		this.daemonAssistantOpen = false;
	}

	async checkBluetoothAvailability(): Promise<boolean> {
		this.checkingBluetooth = true;
		try {
			const bt =
				typeof navigator !== 'undefined'
					? (navigator as Navigator & { bluetooth?: { getAvailability?: () => Promise<boolean> } })
							.bluetooth
					: undefined;
			if (!bt) {
				this.bluetoothAvailable = false;
				return false;
			}
			if (typeof bt.getAvailability === 'function') {
				const avail = await bt.getAvailability();
				this.bluetoothAvailable = Boolean(avail);
				return this.bluetoothAvailable;
			}
			this.bluetoothAvailable = true;
			return true;
		} catch {
			this.bluetoothAvailable = false;
			return false;
		} finally {
			this.checkingBluetooth = false;
		}
	}

	openAssistant() {
		this.error = null;
		this.modalOpen = false;
		this.assistantOpen = true;
		void this.checkBluetoothAvailability();
	}

	dismissAssistant(persist = true) {
		this.assistantOpen = false;
		if (persist) {
			this.assistantDismissed = true;
			if (typeof window !== 'undefined') {
				try {
					window.localStorage.setItem(BT_ASSISTANT_DISMISSED_KEY, '1');
				} catch {
					// Ignore storage restrictions
				}
			}
		}
	}

	resetAssistantPreference() {
		this.assistantDismissed = false;
		if (typeof window !== 'undefined') {
			try {
				window.localStorage.removeItem(BT_ASSISTANT_DISMISSED_KEY);
			} catch {
				// Ignore storage restrictions
			}
		}
	}

	async connectWebHid(): Promise<boolean> {
		this.error = null;
		this.connecting = true;
		this.connectingTarget = 'webhid';
		try {
			this.cleanupBleOnly();
			if (this.hidSession) {
				await this.hidSession.close().catch(() => {});
				this.hidSession = null;
			}
			relayStore.setRelayUrl('');
			const session = await connectPhysicalWebHid();
			this.hidSession = session;

			const summary = await session.queryDeviceSummary();
			const pub = summary.publicKey as {
				fingerprint?: string;
				authorized_keys_line?: string;
			};
			const telem = summary.telemetry as {
				owc_monotonic_counter?: number;
				tamper_mesh_status?: string;
			};
			const ver = summary.version as { version?: string; signer?: string };

			this.mode = 'webhid';
			this.deviceName = session.deviceName;
			this.firmwareVersion = ver?.version ? `humbled-enclave ${ver.version}` : 'xous-hid';
			this.dabaoOnline = true;
			this.statusText = telem?.tamper_mesh_status?.includes('BREACHED') ? 'TAMPERED' : 'READY';
			this.hardwareAttached = true;
			this.totpAugmented = false;
			if (pub?.fingerprint && pub?.authorized_keys_line) {
				this.fingerprint = pub.fingerprint;
				this.authorizedKeysLine = pub.authorized_keys_line;
				this.owcCounter = telem?.owc_monotonic_counter ?? null;
				this.saveRememberedHardware({
					deviceName: this.deviceName,
					fingerprint: pub.fingerprint,
					authorizedKeysLine: pub.authorized_keys_line,
					transport: 'local',
					lastSeenAt: new Date().toISOString()
				});
			}
			return true;
		} catch (err) {
			this.error = err instanceof Error ? err.message : String(err);
			return false;
		} finally {
			this.connecting = false;
			this.connectingTarget = null;
		}
	}

	async connectBle(): Promise<boolean> {
		this.error = null;
		this.connecting = true;
		this.connectingTarget = 'ble';
		try {
			this.cleanupBleOnly();
			relayStore.setRelayUrl('');
			const session = await connectPhysicalBleBridge();
			this.bleSession = session;
			this.detachBleDisconnect =
				session.onDisconnect?.(() => {
					if (this.mode === 'ble') {
						this.resetState();
						this.error = 'ESP32 BLE bridge disconnected.';
					}
				}) ?? null;

			this.mode = 'ble';
			this.deviceName = session.deviceName || 'Humbled-ESP32-BLE';
			this.firmwareVersion = session.firmwareVersion || 'esp32-ble v1.1.0';
			this.dabaoOnline = Boolean(session.dabaoOnline);
			this.statusText = session.dabaoOnline ? 'READY' : session.statusText || 'DEVICE_ABSENT';
			this.hardwareAttached = Boolean(session.dabaoOnline);
			this.totpAugmented = false;
			if (session.publicKeyInfo) {
				this.fingerprint = session.publicKeyInfo.fingerprint;
				this.authorizedKeysLine = session.publicKeyInfo.authorizedKeysLine;
				this.owcCounter = session.publicKeyInfo.owc;
				this.saveRememberedHardware({
					deviceName: this.deviceName,
					fingerprint: session.publicKeyInfo.fingerprint,
					authorizedKeysLine: session.publicKeyInfo.authorizedKeysLine,
					transport: 'ble',
					lastSeenAt: new Date().toISOString()
				});
			}
			this.savePreferredMode('ble');
			return true;
		} catch (err) {
			this.error = err instanceof Error ? err.message : String(err);
			return false;
		} finally {
			this.connecting = false;
			this.connectingTarget = null;
		}
	}

	async connectBleSimulator(simUrl = DEFAULT_ESP32_SIM_URL): Promise<boolean> {
		this.error = null;
		this.connecting = true;
		this.connectingTarget = 'ble';
		try {
			this.cleanupBleOnly();
			relayStore.setRelayUrl('');
			const session = await connectVirtualBleSimulator(simUrl);
			if (!session.dabaoOnline && session.statusText === 'SIM_HOOK_READY') {
				throw new Error(
					`ESP32 BLE simulator not reachable at ${simUrl}. Start it with: python sim/esp32/runner.py --port 8080 --signer 127.0.0.1:44555`
				);
			}
			this.bleSession = session;
			this.mode = 'ble';
			this.deviceName = session.deviceName;
			this.firmwareVersion = session.firmwareVersion || 'esp32-ble-sim v1.1.0';
			this.dabaoOnline = Boolean(session.dabaoOnline);
			this.statusText = session.dabaoOnline ? 'READY' : session.statusText || 'DEVICE_ABSENT';
			this.hardwareAttached = Boolean(session.dabaoOnline);
			this.totpAugmented = false;
			if (session.publicKeyInfo) {
				this.fingerprint = session.publicKeyInfo.fingerprint;
				this.authorizedKeysLine = session.publicKeyInfo.authorizedKeysLine;
				this.owcCounter = session.publicKeyInfo.owc;
			}
			this.savePreferredMode('ble');
			return true;
		} catch (err) {
			this.error = err instanceof Error ? err.message : String(err);
			return false;
		} finally {
			this.connecting = false;
			this.connectingTarget = null;
		}
	}

	async connectLocal(customUrl?: string, silent = false): Promise<boolean> {
		if (!silent) {
			this.error = null;
			this.connecting = true;
			this.connectingTarget = 'local';
		}
		try {
			if (customUrl !== undefined) {
				relayStore.setRelayUrl(customUrl);
			}
			const candidates = customUrl !== undefined
				? [relayStore.apiBase]
				: Array.from(
						new Set([
							relayStore.apiBase,
							'',
							'http://127.0.0.1:44556',
							...(typeof window !== 'undefined' && window.location.port === '44556'
								? []
								: ['http://127.0.0.1:9999'])
						])
					);

			let sawSimulatorOnly = false;
			for (const base of candidates) {
				if (base === '' && typeof window !== 'undefined' && window.location.hostname.endsWith('ideomind.org')) {
					// On static Cloudflare production hosting, same-origin has no local agent API
					continue;
				}
				try {
					const infoRes = await fetch(`${base}/api/info`, {
						headers: { Accept: 'application/json' },
						signal: AbortSignal.timeout(1500)
					});
					const contentType = infoRes.headers.get('content-type') || '';
					if (!infoRes.ok || !contentType.includes('application/json')) continue;
					const infoJson = (await infoRes.json()) as {
						ok?: boolean;
						data?: SignerInfo;
						version?: SignerInfo['version'];
						public_key?: SignerInfo['public_key'];
						auth?: SignerInfo['auth'];
						transport?: SignerInfo['transport'];
					};
					if (!infoJson.ok) continue;
					const info: SignerInfo = infoJson.data ?? {
						version: infoJson.version,
						public_key: infoJson.public_key,
						auth: infoJson.auth,
						transport: infoJson.transport
					};
					if (!info.version && !info.public_key) continue;

					// Never auto-fallback to software simulator when connecting USB-C hardware
					if (!info.transport?.hardware_serial_attached) {
						sawSimulatorOnly = true;
						continue;
					}
					if (silent && (this.mode !== 'disconnected' || this.modalOpen)) return false;

					this.cleanupBleOnly();
					if (base && base !== relayStore.apiBase) {
						relayStore.setRelayUrl(base);
					}
					this.mode = 'local';
					this.hardwareAttached = true;
					this.deviceName = 'Baochip Dabao (USB-C)';
					this.firmwareVersion = info.version
						? `${info.version.implementation || info.version.name || 'humbled-signer'} v${info.version.version || '1.1'}`
						: 'humbled-signer';
					this.fingerprint = info.public_key?.fingerprint || '';
					this.authorizedKeysLine = info.public_key?.authorized_keys_line || '';
					this.totpAugmented = Boolean(info.auth?.totp_augmented);
					this.dabaoOnline = true;
					this.statusText = 'READY';
					this.daemonAssistantOpen = false;

					await this.syncRelayTelemetryAndPolicy(base);

					this.savePreferredMode('local');
					if (this.fingerprint && this.authorizedKeysLine) {
						this.saveRememberedHardware({
							deviceName: this.deviceName,
							fingerprint: this.fingerprint,
							authorizedKeysLine: this.authorizedKeysLine,
							transport: 'local',
							lastSeenAt: new Date().toISOString()
						});
					}
					return true;
				} catch {
					// Try next candidate
				}
			}

			if (!silent) {
				this.error = sawSimulatorOnly
					? 'Local daemon is running in Baochip Simulator mode (no USB-C silicon attached). Choose "Baochip Simulator" or plug in Baochip USB-C and run `humbled start`.'
					: 'No USB-C Baochip hardware daemon detected on localhost:44556 / :9999. Run `humbled daemon` or `humbled start`.';
				if (!sawSimulatorOnly) {
					this.openDaemonAssistant();
				}
			}
			return false;
		} finally {
			if (!silent) {
				this.connecting = false;
				this.connectingTarget = null;
			}
		}
	}

	async connectSimulator(customUrl?: string, silent = false): Promise<boolean> {
		if (!silent) {
			this.error = null;
			this.connecting = true;
			this.connectingTarget = 'simulator';
		}
		try {
			if (customUrl !== undefined) {
				relayStore.setRelayUrl(customUrl);
			}
			const candidates = customUrl !== undefined
				? [relayStore.apiBase]
				: Array.from(
						new Set([
							relayStore.apiBase,
							'',
							'http://127.0.0.1:44556',
							...(typeof window !== 'undefined' && window.location.port === '44556'
								? []
								: ['http://127.0.0.1:9999'])
						])
					);

			for (const base of candidates) {
				if (base === '' && typeof window !== 'undefined' && window.location.hostname.endsWith('ideomind.org')) {
					continue;
				}
				try {
					const infoRes = await fetch(`${base}/api/info`, {
						headers: { Accept: 'application/json' },
						signal: AbortSignal.timeout(1500)
					});
					const contentType = infoRes.headers.get('content-type') || '';
					if (!infoRes.ok || !contentType.includes('application/json')) continue;
					const infoJson = (await infoRes.json()) as {
						ok?: boolean;
						data?: SignerInfo;
						version?: SignerInfo['version'];
						public_key?: SignerInfo['public_key'];
						auth?: SignerInfo['auth'];
						transport?: SignerInfo['transport'];
					};
					if (!infoJson.ok) continue;
					const info: SignerInfo = infoJson.data ?? {
						version: infoJson.version,
						public_key: infoJson.public_key,
						auth: infoJson.auth,
						transport: infoJson.transport
					};
					if (!info.version && !info.public_key) continue;
					if (silent && (this.mode !== 'disconnected' || this.modalOpen)) return false;

					this.cleanupBleOnly();
					if (base && base !== relayStore.apiBase) {
						relayStore.setRelayUrl(base);
					}
					this.mode = 'simulator';
					this.hardwareAttached = Boolean(info.transport?.hardware_serial_attached);
					this.deviceName = this.hardwareAttached
						? 'Baochip Dabao (USB-C via Simulator Slot)'
						: 'Baochip Simulator (DabaoEnclave)';
					this.firmwareVersion = info.version
						? `${info.version.implementation || info.version.name || 'humbled-signer'} v${info.version.version || '1.1'}`
						: 'humbled-signer (simulator)';
					this.fingerprint = info.public_key?.fingerprint || '';
					this.authorizedKeysLine = info.public_key?.authorized_keys_line || '';
					this.totpAugmented = Boolean(info.auth?.totp_augmented);
					this.dabaoOnline = true;
					this.statusText = 'SIMULATOR';
					this.simulatorAssistantOpen = false;

					await this.syncRelayTelemetryAndPolicy(base);
					this.savePreferredMode('simulator');
					return true;
				} catch {
					// Try next candidate
				}
			}

			if (!silent) {
				this.error = 'humbled simulator is not running on 127.0.0.1:44556.';
				this.openSimulatorAssistant();
			}
			return false;
		} finally {
			if (!silent) {
				this.connecting = false;
				this.connectingTarget = null;
			}
		}
	}

	private async syncRelayTelemetryAndPolicy(base: string): Promise<void> {
		try {
			const [tRes, pRes] = await Promise.all([
				fetch(`${base}/api/telemetry`, {
					headers: { Accept: 'application/json' },
					signal: AbortSignal.timeout(1200)
				}).catch(() => null),
				fetch(`${base}/api/admin/policy`, {
					headers: { Accept: 'application/json' },
					signal: AbortSignal.timeout(1200)
				}).catch(() => null)
			]);
			if (tRes && tRes.ok) {
				const tJson = (await tRes.json()) as { ok?: boolean; data?: DabaoSiliconTelemetry };
				if (tJson.ok && tJson.data) {
					this.owcCounter = tJson.data.owc_monotonic_counter;
					if (tJson.data.tamper_mesh_status?.includes('BREACHED')) {
						this.statusText = 'TAMPERED';
					}
				}
			}
			if (pRes && pRes.ok) {
				const pJson = (await pRes.json()) as { ok?: boolean; data?: { onboarded?: boolean } };
				if (pJson.ok && pJson.data) {
					this.backendOnboarded = Boolean(pJson.data.onboarded);
				}
			}
		} catch {
			// Ignore telemetry/policy failure
		}
	}

	async connectWasm(): Promise<boolean> {
		this.error = null;
		this.connecting = true;
		this.connectingTarget = 'wasm';
		try {
			this.cleanupBleOnly();
			relayStore.setRelayUrl('');
			const res = await wasmEnclave.getInfo<{
				version?: { name?: string; version?: string };
				public_key?: { fingerprint?: string; authorized_keys_line?: string };
				telemetry?: DabaoSiliconTelemetry;
			}>();
			if (!res.ok || !res.data) {
				throw new Error(res.error || 'Failed to start Rust WASM enclave');
			}
			this.mode = 'wasm';
			this.deviceName = 'Rust WASM Enclave (Simulated)';
			this.firmwareVersion = `${res.data.version?.name || 'humbled-wasm'} v${res.data.version?.version || '1.1'}`;
			this.fingerprint = res.data.public_key?.fingerprint || '';
			this.authorizedKeysLine = res.data.public_key?.authorized_keys_line || '';
			this.owcCounter = res.data.telemetry?.owc_monotonic_counter ?? 0;
			this.dabaoOnline = true;
			this.hardwareAttached = false;
			this.totpAugmented = false;
			this.statusText = res.data.telemetry?.tamper_mesh_status?.includes('BREACHED')
				? 'TAMPERED'
				: 'SIMULATED';
			this.savePreferredMode('wasm');
			return true;
		} catch (err) {
			this.error = err instanceof Error ? err.message : String(err);
			return false;
		} finally {
			this.connecting = false;
			this.connectingTarget = null;
		}
	}

	async refresh(): Promise<void> {
		if (this.mode === 'ble' && this.bleSession) {
			try {
				const pingInfo = await this.bleSession.ping?.();
				this.dabaoOnline = Boolean(pingInfo?.dabao_online);
				this.statusText = this.dabaoOnline ? 'READY' : 'DEVICE_ABSENT';
				this.hardwareAttached = this.dabaoOnline;
				if (this.dabaoOnline && this.bleSession.getPublicKey) {
					const pk = await this.bleSession.getPublicKey();
					this.fingerprint = pk.fingerprint;
					this.authorizedKeysLine = pk.authorizedKeysLine;
					this.owcCounter = pk.owc;
				}
			} catch (err) {
				this.error = err instanceof Error ? err.message : String(err);
			}
		} else if (this.mode === 'local') {
			await this.connectLocal(relayStore.apiBase || undefined, false);
		} else if (this.mode === 'simulator') {
			await this.connectSimulator(relayStore.apiBase || undefined, false);
		} else if (this.mode === 'wasm') {
			await this.refreshWasmSnapshot();
		}
	}

	async probeBleTelemetry(): Promise<BleTelemetryInfo | null> {
		if (this.mode !== 'ble' || !this.bleSession?.getTelemetry) return null;
		this.error = null;
		try {
			const tel = await this.bleSession.getTelemetry();
			this.dabaoOnline = true;
			this.hardwareAttached = true;
			this.statusText = tel.status || 'READY';
			this.owcCounter = tel.owc;
			return tel;
		} catch (err) {
			this.dabaoOnline = false;
			this.hardwareAttached = false;
			this.statusText = 'DEVICE_ABSENT';
			this.error = err instanceof Error ? err.message : String(err);
			return null;
		}
	}

	async refreshWasmSnapshot(): Promise<void> {
		if (this.mode !== 'wasm') return;
		const telemRes = await wasmEnclave.callOpcode<DabaoSiliconTelemetry>(WASM_OP.GET_DABAO_TELEMETRY);
		const pkRes = await wasmEnclave.callOpcode<{ fingerprint?: string; authorized_keys_line?: string }>(
			WASM_OP.GET_PUBLIC_KEY
		);
		if (telemRes.ok && telemRes.data) {
			this.owcCounter = telemRes.data.owc_monotonic_counter;
			this.statusText = telemRes.data.tamper_mesh_status?.includes('BREACHED')
				? 'TAMPERED'
				: 'SIMULATED';
		}
		if (pkRes.ok && pkRes.data) {
			this.fingerprint = pkRes.data.fingerprint || '';
			this.authorizedKeysLine = pkRes.data.authorized_keys_line || '';
		} else {
			this.fingerprint = '';
			this.authorizedKeysLine = '';
		}
	}

	disconnect() {
		this.cleanupBleOnly();
		this.resetState();
		relayStore.setRelayUrl('');
		this.savePreferredMode('disconnected');
	}

	async autoProbeOnStartup(): Promise<void> {
		if (this.startupPromise) return this.startupPromise;
		this.startupPromise = (async () => {
			let savedMode: string | null = null;
			if (typeof window !== 'undefined') {
				try {
					savedMode = window.localStorage.getItem(MODE_STORAGE_KEY);
				} catch {
					// Ignore storage access restrictions
				}
			}

			// 1. Honor explicit WASM sandbox, Simulator, or explicit Disconnect across page navigations
			if (savedMode === 'wasm') {
				await this.connectWasm();
				return;
			}
			if (savedMode === 'simulator') {
				const simFound = await this.connectSimulator(undefined, true);
				if (
					!simFound &&
					this.mode === 'disconnected' &&
					typeof navigator !== 'undefined' &&
					!navigator.webdriver
				) {
					this.openSimulatorAssistant();
				}
				return;
			}
			if (savedMode === 'disconnected') {
				return;
			}

			// 2. Otherwise probe physical USB-C hardware only (never auto-fallback to simulator)
			const localFound = await this.connectLocal(undefined, true);
			if (
				!localFound &&
				this.mode === 'disconnected' &&
				!this.assistantDismissed &&
				typeof navigator !== 'undefined' &&
				!navigator.webdriver
			) {
				this.assistantOpen = true;
				void this.checkBluetoothAvailability();
			}
		})();
		return this.startupPromise;
	}

	async whenReady(): Promise<void> {
		if (this.startupPromise) {
			await this.startupPromise;
		}
	}

	private cleanupBleOnly() {
		if (this.detachBleDisconnect) {
			this.detachBleDisconnect();
			this.detachBleDisconnect = null;
		}
		if (this.bleSession) {
			try {
				this.bleSession.disconnect();
			} catch {
				// Ignore disconnect error
			}
			this.bleSession = null;
		}
	}

	private resetState() {
		this.mode = 'disconnected';
		this.deviceName = '';
		this.firmwareVersion = '';
		this.statusText = 'DISCONNECTED';
		this.dabaoOnline = false;
		this.fingerprint = '';
		this.authorizedKeysLine = '';
		this.owcCounter = null;
		this.hardwareAttached = false;
		this.totpAugmented = false;
		this.backendOnboarded = false;
	}

	forgetRememberedHardware() {
		this.rememberedHardware = null;
		if (typeof window === 'undefined') return;
		try {
			window.localStorage.removeItem(REMEMBERED_HW_KEY);
		} catch {
			// Ignore storage restrictions
		}
	}

	private saveRememberedHardware(record: RememberedHardwareDevice) {
		this.rememberedHardware = record;
		if (typeof window === 'undefined') return;
		try {
			window.localStorage.setItem(REMEMBERED_HW_KEY, JSON.stringify(record));
		} catch {
			// Ignore storage restrictions
		}
	}

	private savePreferredMode(mode: DeviceConnectionMode) {
		if (typeof window === 'undefined') return;
		try {
			window.localStorage.setItem(MODE_STORAGE_KEY, mode);
		} catch {
			// Ignore storage restrictions
		}
	}
}

export const deviceStore = new DeviceStore();
