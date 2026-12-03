import type { WasmHumbledEnclave } from '../wasm/humbled_wasm_enclave.js';

export const WASM_OP = {
	PING: 0,
	GET_VERSION: 1,
	GET_CAPABILITIES: 2,
	GENERATE_IDENTITY: 3,
	GET_PUBLIC_KEY: 4,
	SIGN: 5,
	BEGIN_SIGNING_REQUEST: 6,
	GET_CHALLENGE: 7,
	SUBMIT_RESPONSE: 8,
	GET_SESSION_STATUS: 9,
	CANCEL_REQUEST: 10,
	GET_DABAO_TELEMETRY: 18,
	TRIGGER_TAMPER: 19,
	RESET_ENCLAVE: 20,
	GET_EVENT_LOG: 21,
	SIMULATE_ROLLBACK: 22,
	CLAIM_DEVICE_CODE: 23,
	GET_AUTH_POLICY: 24,
	UPDATE_AUTH_POLICY: 25,
	COMPLETE_ONBOARDING: 26
} as const;

class WasmEnclaveBridge {
	private instancePromise: Promise<WasmHumbledEnclave> | null = null;
	private instance: WasmHumbledEnclave | null = null;
	isLoaded = $state(false);
	isLoading = $state(false);
	loadError = $state<string | null>(null);

	async ensureReady(): Promise<WasmHumbledEnclave> {
		if (typeof window === 'undefined') {
			throw new Error('WASM enclave is only available in the browser');
		}
		if (this.instance) return this.instance;
		if (this.instancePromise) return this.instancePromise;

		this.isLoading = true;
		this.loadError = null;
		this.instancePromise = (async () => {
			try {
				const mod = await import('../wasm/humbled_wasm_enclave.js');
				await mod.default();
				const enclave = new mod.WasmHumbledEnclave();
				this.instance = enclave;
				this.isLoaded = true;
				return enclave;
			} catch (err) {
				const msg = err instanceof Error ? err.message : 'Failed to initialize WASM enclave';
				this.loadError = msg;
				this.instancePromise = null;
				throw err;
			} finally {
				this.isLoading = false;
			}
		})();

		return this.instancePromise;
	}

	async callOpcode<T>(opcode: number, payload?: unknown): Promise<{ ok: boolean; data?: T; error?: string }> {
		try {
			const enclave = await this.ensureReady();
			const rawJson = payload === undefined ? '' : JSON.stringify(payload);
			const resStr = enclave.call_opcode_json(opcode, rawJson);
			return JSON.parse(resStr) as { ok: boolean; data?: T; error?: string };
		} catch (err) {
			return {
				ok: false,
				error: err instanceof Error ? err.message : 'WASM enclave invocation failed'
			};
		}
	}

	async getInfo<T>(): Promise<{ ok: boolean; data?: T; error?: string }> {
		try {
			const enclave = await this.ensureReady();
			return JSON.parse(enclave.get_info_json()) as { ok: boolean; data?: T; error?: string };
		} catch (err) {
			return {
				ok: false,
				error: err instanceof Error ? err.message : 'WASM enclave info query failed'
			};
		}
	}

	async issueDemoSession<T>(
		digestHex = '',
		timeoutSecs = 60
	): Promise<{ ok: boolean; data?: T; error?: string }> {
		try {
			const enclave = await this.ensureReady();
			return JSON.parse(enclave.issue_demo_session(digestHex, BigInt(timeoutSecs))) as {
				ok: boolean;
				data?: T;
				error?: string;
			};
		} catch (err) {
			return {
				ok: false,
				error: err instanceof Error ? err.message : 'Failed to start WASM demo session'
			};
		}
	}

	async configurePolicy(password: string, rounds: number, decoys: boolean): Promise<void> {
		const enclave = await this.ensureReady();
		enclave.configure_demo_policy(password, rounds, decoys);
	}

	async resetEnclave<T>(): Promise<{ ok: boolean; data?: T; error?: string }> {
		try {
			const enclave = await this.ensureReady();
			return JSON.parse(enclave.reset_and_reprovision()) as {
				ok: boolean;
				data?: T;
				error?: string;
			};
		} catch (err) {
			return {
				ok: false,
				error: err instanceof Error ? err.message : 'WASM enclave reset failed'
			};
		}
	}

	async processHmblFrame(frame: Uint8Array): Promise<Uint8Array> {
		const enclave = await this.ensureReady();
		return enclave.process_hmbl_frame(frame);
	}

	async signAuthorized(data: Uint8Array): Promise<Uint8Array> {
		const enclave = await this.ensureReady();
		return enclave.sign_authorized_payload(data);
	}
}

export const wasmEnclave = new WasmEnclaveBridge();
