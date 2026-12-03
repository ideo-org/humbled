/* tslint:disable */
/* eslint-disable */

/**
 * In-browser simulated Humbled hardware enclave backed by the real Rust `SignerService`.
 */
export class WasmHumbledEnclave {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Executes an `HMBL` opcode with a JSON string payload and returns `{ ok, data | error }` JSON.
     */
    call_opcode_json(opcode: number, payload_json: string): string;
    /**
     * Configures the simulated 1P* passphrase, rounds, and decoy policy in memory.
     */
    configure_demo_policy(password: string, ssh_rounds: number, decoys: boolean): void;
    /**
     * Returns a composite `/api/info`-compatible JSON payload for the browser UI.
     */
    get_info_json(): string;
    /**
     * Starts a simulated SSH signing session and returns the `BeginSigningRequest` result (with 6-digit PIN).
     */
    issue_demo_session(digest_hex: string, timeout_secs: bigint): string;
    /**
     * Initializes an ephemeral simulated enclave with an in-memory Ed25519 identity.
     */
    constructor();
    /**
     * Processes a raw `HMBL` v1 binary wire frame and returns the encoded `HMBL` response frame.
     */
    process_hmbl_frame(frame: Uint8Array | number[]): Uint8Array;
    /**
     * Resets the WASM enclave and restores a fresh ephemeral simulated identity.
     */
    reset_and_reprovision(): string;
    /**
     * Generates an OpenSSH `ssh-ed25519` signature inside the WASM enclave only after authorization.
     */
    sign_authorized_payload(data: Uint8Array | number[]): Uint8Array;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_wasmhumbledenclave_free: (a: number, b: number) => void;
    readonly wasmhumbledenclave_call_opcode_json: (a: number, b: number, c: number, d: number) => [number, number];
    readonly wasmhumbledenclave_configure_demo_policy: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly wasmhumbledenclave_get_info_json: (a: number) => [number, number];
    readonly wasmhumbledenclave_issue_demo_session: (a: number, b: number, c: number, d: bigint) => [number, number];
    readonly wasmhumbledenclave_new: () => number;
    readonly wasmhumbledenclave_process_hmbl_frame: (a: number, b: number, c: number) => [number, number, number, number];
    readonly wasmhumbledenclave_reset_and_reprovision: (a: number) => [number, number];
    readonly wasmhumbledenclave_sign_authorized_payload: (a: number, b: number, c: number) => [number, number, number, number];
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
