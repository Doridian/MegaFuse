// The module wasm-bindgen makes of the crate (megafuse.js, beside the page
// in the web build): its exports as the page uses them. Keep it in step
// with the #[wasm_bindgen] functions of crates/megafuse/src/web.rs;
// tools/build-web.sh checks index.ts against the declarations wasm-bindgen
// writes too.

/** Loads and starts the module (megafuse_bg.wasm, beside it). */
export default function init(): Promise<unknown>;

/** Plays `rom` (the cartridge's bytes) in the page's canvas. */
export function start(rom: Uint8Array): void;

/**
 * Plays `rom` in the page's canvas in a network game: `room` on the
 * signalling server `signal`, hosted (for `players`, 2-4) or joined;
 * `stun`, a STUN server's URL, or empty or `none` for none.
 */
export function start_net(rom: Uint8Array, signal: string, room: string, host: boolean,
  players: number, stun: string): void;
