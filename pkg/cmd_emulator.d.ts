/* tslint:disable */
/* eslint-disable */

/**
 * The state the terminal is in
 */
export class CmdState {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * When a key is pressed, JS will call this function to tell us which key is pressed and we will
     * act accordingly
     *
     * # Arguments
     *
     * * `&mut self` - the state we're changing
     * * `e` - Type [&str], it is the key pressed from JS
     *
     * # Returns
     *
     * `Result<(), JsError> - if anything goes wrong, it will return JsError, otherwise nothing
     */
    key_listener(e: string): void;
    /**
     * Gives a new [CmdState] struct
     *
     * # Returns
     *
     * [CmdState] - it gives the new [CmdState]
     */
    constructor();
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_cmdstate_free: (a: number, b: number) => void;
    readonly cmdstate_key_listener: (a: number, b: number, c: number) => [number, number];
    readonly cmdstate_new: () => number;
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
