// The page's script (index.html, docs/web.md): asks for the ROM and the
// game's mode, then starts the module. tools/build-web.sh compiles it to
// index.js beside megafuse.js.
import init, { start, start_net } from "./megafuse.js";

/** The ROM as kept in IndexedDB. */
interface KeptRom {
  name: string;
  bytes: Uint8Array;
}

/** The page's element `id`, which must be a `type`. */
function element<T extends HTMLElement>(id: string, type: { new (): T; prototype: T }): T {
  const e = document.getElementById(id);
  if (!(e instanceof type)) throw new Error(`the page has no ${type.name} #${id}`);
  return e;
}

/** The page's first element matching `selector`, which must be a `type`. */
function query1<T extends Element>(selector: string, type: { new (): T; prototype: T }): T {
  const e = document.querySelector(selector);
  if (!(e instanceof type)) throw new Error(`the page has no ${type.name} ${selector}`);
  return e;
}

// the page's query can name the signalling server and the room
const query = new URLSearchParams(location.search);
function remembered(key: string, dflt: string): string {
  try { return localStorage.getItem(key) || dflt; } catch (e) { return dflt; }
}
function remember(key: string, value: string): void {
  try { localStorage.setItem(key, value); } catch (e) {}
}

// the ROM, kept in IndexedDB
function db(): Promise<IDBDatabase> {
  return new Promise((ok, fail) => {
    const r = indexedDB.open("megafuse", 1);
    r.onupgradeneeded = () => r.result.createObjectStore("files");
    r.onsuccess = () => ok(r.result);
    r.onerror = () => fail(r.error);
  });
}
/** Whether `v`, read back from IndexedDB, is a kept ROM. */
function isKeptRom(v: unknown): v is KeptRom {
  if (typeof v !== "object" || v === null) return false;
  const o = v as Record<string, unknown>;
  return typeof o.name === "string" && o.bytes instanceof Uint8Array;
}
async function kept(): Promise<KeptRom | undefined> {
  try {
    const d = await db();
    return await new Promise<KeptRom | undefined>((ok) => {
      const r = d.transaction("files").objectStore("files").get("rom");
      r.onsuccess = () => ok(isKeptRom(r.result) ? r.result : undefined);
      r.onerror = () => ok(undefined);
    });
  } catch (e) { return undefined; }
}
async function keep(name: string, bytes: Uint8Array): Promise<void> {
  try {
    const d = await db();
    const rom: KeptRom = { name, bytes };
    d.transaction("files", "readwrite").objectStore("files").put(rom, "rom");
  } catch (e) {}
}

function fail(e: unknown): void {
  const s = element("status", HTMLDivElement);
  s.textContent = String(e);
  s.className = "error";
  s.style.display = "";
}

init().then(async () => {
  const setup = element("setup", HTMLDivElement);
  const input = element("rom", HTMLInputElement);
  const button = element("start", HTMLButtonElement);
  const old = await kept();
  if (old) {
    element("kept", HTMLParagraphElement).hidden = false;
    element("kept-name", HTMLSpanElement).textContent = old.name;
    button.disabled = false;
  }
  input.onchange = () => { button.disabled = !input.files?.length && !old; };
  const room = element("room", HTMLInputElement);
  const signal = element("signal", HTMLInputElement);
  const players = element("players", HTMLSelectElement);
  room.value = query.get("room") || "";
  // FoxDen's server by default (docs/NETPLAY.md); the old default, kept
  // from an earlier visit, gives way to it
  const keptSignal = remembered("megafuse-signal", "");
  signal.value = query.get("signal")
    || (keptSignal && keptSignal !== "ws://localhost:3536" ? keptSignal : "wss://netplay.doridian.net/megafuse");
  const stun = element("stun", HTMLInputElement);
  stun.value = query.get("stun") || remembered("megafuse-stun", "") || "stun:netplay.doridian.net:3478";
  const mode = () => query1("input[name=mode]:checked", HTMLInputElement).value;
  // the network settings show for a network game, the players for a host
  const showMode = () => {
    element("net", HTMLDivElement).hidden = mode() === "local";
    element("players-box", HTMLSpanElement).hidden = mode() !== "host";
  };
  for (const r of document.querySelectorAll<HTMLInputElement>("input[name=mode]")) {
    r.onchange = showMode;
  }
  if (query.get("room")) {
    query1("input[value=join]", HTMLInputElement).checked = true;
    showMode();
  }
  setup.hidden = false;
  element("form", HTMLFormElement).onsubmit = async (ev) => {
    ev.preventDefault();
    let bytes = old && old.bytes;
    const f = input.files?.[0];
    if (f) {
      bytes = new Uint8Array(await f.arrayBuffer());
      await keep(f.name, bytes);
    }
    // (Start is enabled only with a ROM, so this doesn't happen)
    if (!bytes) { fail("The game's ROM, please."); return; }
    const m = mode();
    if (m !== "local" && !room.value.trim()) { fail("A room's name, please."); return; }
    setup.hidden = true;
    element("megafuse", HTMLCanvasElement).focus();
    if (m === "local") {
      start(bytes);
    } else {
      remember("megafuse-signal", signal.value.trim());
      remember("megafuse-stun", stun.value.trim());
      start_net(bytes, signal.value.trim(), room.value.trim(), m === "host", Number(players.value), stun.value.trim());
    }
  };
}).catch(fail);
