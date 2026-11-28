import type { TransportMode } from '../types/protocol.js';

const STORAGE_KEY = 'humbled_relay_url';
const TRANSPORT_STORAGE_KEY = 'humbled_transport_mode';

function normalizeRelayUrl(raw: string): string {
	const trimmed = raw.trim().replace(/\/+$/, '');
	if (!trimmed) return '';
	if (!/^https?:\/\//i.test(trimmed)) {
		return `http://${trimmed}`;
	}
	return trimmed;
}

function normalizeTransportMode(raw: string | null): TransportMode {
	if (raw === 'usb' || raw === 'esp32' || raw === 'both') {
		return raw;
	}
	return 'both';
}

class RelayStore {
	apiBase = $state<string>('');
	transportMode = $state<TransportMode>('both');

	constructor() {
		if (typeof window !== 'undefined') {
			try {
				const params = new URLSearchParams(window.location.search);
				const paramMode = params.get('transport');
				if (paramMode) {
					this.transportMode = normalizeTransportMode(paramMode);
					window.localStorage.setItem(TRANSPORT_STORAGE_KEY, this.transportMode);
				} else {
					const savedMode = window.localStorage.getItem(TRANSPORT_STORAGE_KEY);
					if (savedMode) {
						this.transportMode = normalizeTransportMode(savedMode);
					}
				}

				const paramRelay = params.get('relay');
				if (paramRelay !== null) {
					const norm = normalizeRelayUrl(paramRelay);
					this.apiBase = norm;
					if (norm) {
						window.localStorage.setItem(STORAGE_KEY, norm);
					} else {
						window.localStorage.removeItem(STORAGE_KEY);
					}
					return;
				}
				const saved = window.localStorage.getItem(STORAGE_KEY);
				if (saved) {
					this.apiBase = normalizeRelayUrl(saved);
				}
			} catch {
				// Ignore storage access errors in restricted frames
			}
		}
	}

	setRelayUrl(url: string) {
		const norm = normalizeRelayUrl(url);
		this.apiBase = norm;
		if (typeof window !== 'undefined') {
			try {
				if (norm) {
					window.localStorage.setItem(STORAGE_KEY, norm);
				} else {
					window.localStorage.removeItem(STORAGE_KEY);
				}
			} catch {
				// Ignore storage access errors
			}
		}
	}

	setTransportMode(mode: TransportMode) {
		this.transportMode = mode;
		if (typeof window !== 'undefined') {
			try {
				window.localStorage.setItem(TRANSPORT_STORAGE_KEY, mode);
			} catch {
				// Ignore storage access errors
			}
		}
	}

	resetToSameOrigin() {
		this.setRelayUrl('');
	}

	get usbEnabled(): boolean {
		return this.transportMode === 'both' || this.transportMode === 'usb';
	}

	get esp32Enabled(): boolean {
		return this.transportMode === 'both' || this.transportMode === 'esp32';
	}

	get displayEndpoint(): string {
		if (this.apiBase) return this.apiBase;
		if (typeof window !== 'undefined') return window.location.origin;
		return 'Same-Origin Relay';
	}
}

export const relayStore = new RelayStore();
