#!/bin/sh
# Builds the browser version (docs/web.md) into web/: the page and its
# script (TypeScript, compiled by tsc), the wasm-bindgen glue and the
# module.  Needs the wasm32-unknown-unknown target, the wasm-bindgen CLI
# of the version the crates pin (crates/megafuse/Cargo.toml) and the
# TypeScript compiler (package.json, into node_modules/):
#
#   cargo install wasm-bindgen-cli --version 0.2.130
#   npm ci
#
#   tools/build-web.sh            # release build into web/
#   tools/build-web.sh --debug    # debug build (slow game, quick build)
#   tools/build-web.sh --out DIR  # somewhere else
#
# Then serve the directory over HTTP, e.g.
#   python3 -m http.server -d web 8000
# and open http://localhost:8000/.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
out="$root/web"
profile=release
while [ $# -gt 0 ]; do
    case "$1" in
        --debug) profile=debug ;;
        --out) out=$2; shift ;;
        *) echo "usage: $0 [--debug] [--out DIR]" >&2; exit 2 ;;
    esac
    shift
done

bindgen=${WASM_BINDGEN:-wasm-bindgen}
if ! command -v "$bindgen" >/dev/null 2>&1 && [ -x "$HOME/.cargo/bin/wasm-bindgen" ]; then
    bindgen=$HOME/.cargo/bin/wasm-bindgen
fi
want=$(sed -n 's/^wasm-bindgen = "=\(.*\)"$/\1/p' "$root/crates/megafuse/Cargo.toml")
have=$("$bindgen" --version | cut -d' ' -f2)
if [ "$want" != "$have" ]; then
    echo "wasm-bindgen $have, but the crates need $want: cargo install wasm-bindgen-cli --version $want" >&2
    exit 1
fi

tsc=${TSC:-$root/node_modules/.bin/tsc}
if ! [ -x "$tsc" ]; then
    echo "no TypeScript compiler at $tsc: run npm ci in $root (or set TSC)" >&2
    exit 1
fi
web=$root/crates/megafuse/web
"$tsc" -p "$web" --noEmit

flag=
[ "$profile" = release ] && flag=--release
cargo build --manifest-path "$root/Cargo.toml" -p megafuse --target wasm32-unknown-unknown $flag

mkdir -p "$out"
rm -rf "$out/snippets"
"$bindgen" --target web --out-dir "$out" --out-name megafuse \
    "$root/target/wasm32-unknown-unknown/$profile/megafuse.wasm"

# The page's script against the module's real exports: index.ts with the
# declarations wasm-bindgen wrote in place of megafuse.d.ts (which says
# what they should be), so that the two can't drift apart.
# (skipLibCheck: their own body is wasm-bindgen's business.)
check=$root/target/web-check
rm -rf "$check"
mkdir -p "$check"
mv "$out/megafuse.d.ts" "$check/megafuse.d.ts"
rm -f "$out/megafuse_bg.wasm.d.ts"
cp "$web/index.ts" "$check/index.ts"
printf '{ "extends": "%s/tsconfig.json",\n  "compilerOptions": { "rootDir": ".", "noEmit": true, "skipLibCheck": true },\n  "files": ["megafuse.d.ts", "index.ts"] }\n' \
    "$web" > "$check/tsconfig.json"
"$tsc" -p "$check"

"$tsc" -p "$web" --outDir "$out"
cp "$web/index.html" "$out/index.html"
echo "built $out: serve it over HTTP (python3 -m http.server -d $out 8000)"
