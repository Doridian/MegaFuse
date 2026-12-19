# The browser build

The port runs in a browser as WebAssembly (`wasm32-unknown-unknown`),
without Emscripten, as VacationDestination's does: winit draws into a
`<canvas>`, wgpu renders with WebGPU or WebGL2, cpal plays through
WebAudio, and wasm-bindgen glues it to the page. The game is the same
code as natively, and runs the same way (docs/PORT.md, "Playing it"):
the window's event loop runs the game ahead into a queue of finished
frames and shows them at the console's pace, so nothing waits.

## Building

Needs the `wasm32-unknown-unknown` target and the `wasm-bindgen` CLI in
the version the crates pin (`wasm-bindgen = "=0.2.130"` in
`crates/megafuse/Cargo.toml` and `crates/platform/Cargo.toml`; the CLI
refuses a module from another version),:

```sh
cargo install wasm-bindgen-cli --version 0.2.130
npm ci                        # the TypeScript compiler for the page (once)
tools/build-web.sh            # release build into web/
tools/build-web.sh --debug    # quicker to build, slow to play
```

`web/` (ignored by git) gets `index.html` (from
`crates/megafuse/web/index.html`), `index.js` (the page's script, compiled
by tsc from `crates/megafuse/web/index.ts`), `megafuse.js` and
`megafuse_bg.wasm`.

The page's script is TypeScript, strict (`crates/megafuse/web/tsconfig.json`).
`crates/megafuse/web/megafuse.d.ts` declares what it uses of the module
(the `#[wasm_bindgen]` functions of `crates/megafuse/src/web.rs`), so that
`npm run typecheck` works without building; `tools/build-web.sh` also checks
`index.ts` against the declarations wasm-bindgen writes for the module it
built, and stops if they disagree. Node is needed only for the browser
build: native builds don't touch it.

## Playing

Any static HTTP server does; the module can't load from `file://`:

```sh
python3 -m http.server -d web 8000    # then open http://localhost:8000/
```

The page asks for the game's ROM (Mega Bomberman, USA), keeps it in the
browser's IndexedDB for the next time, and **Start** hands it to the
module (`start`, crates/megafuse/src/web.rs). The ROM never leaves the
browser. The keys are the native ones (docs/PORT.md); the sound starts
with the first key press (the browser's autoplay rules).

## Network play

The page's **Online** box plays a network game with the same rollback
session as natively (docs/NETPLAY.md), and browser and native players
share rooms. Choose **Host a room** (with 2-4 players) or **Join a
room**, give the room's name, the signalling server and a STUN server,
and **Start** calls `start_net` (crates/megafuse/src/web.rs) instead of
`start`. That builds the same `netplay::Join` as `megafuse --host` /
`--join` and starts the game in the canvas with `GameApp::net`.

Nothing blocks the page. `netplay::connect` returns at once. The matchbox
socket (crates/net/src/matchbox.rs) runs its message loop on the page's
event loop (`wasm_bindgen_futures::spawn_local`) over the browser's own
`RTCPeerConnection`, and the game polls it each frame. The host plays at
once, with its other seats empty. A joining page boots the game, catches
up on the pads so far without showing them, then takes its seat. The page's
status line shows "connecting to the room...", "waiting for the host to
let this player in...", "catching up with the game: frame N of M..." or
"waiting for the other players..."; a desync or the host leaving ends
the game with an error there.

The fields start with FoxDen's signalling server
(`wss://netplay.doridian.net/megafuse`) and STUN server
(`stun:netplay.doridian.net:3478`). A server of your own is
`megafuse-server` (crates/server, `ws://HOST:3536`). `?room=...`,
`&signal=...` and `&stun=...` in the page's URL fill the fields in (a
room in the URL also picks **Join**), and the page remembers the last
signalling and STUN servers. A page needs a STUN server even to play
a native peer on the same machine (`none` turns it off), since the
browser hides its own addresses behind mDNS names (docs/NETPLAY.md,
"STUN"). There's no TURN field on the page (natively it's `--turn`).
