#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 2 ]]; then
    echo "Usage: $0 <input-component> <output-component>" >&2
    exit 2
fi

sdk=$(cd -- "$(dirname -- "$0")" && pwd)
target="${CARGO_TARGET_DIR:-$sdk/target}"
mkdir -p -- "$target" "$(dirname -- "$2")"
tmp=$(mktemp -d "$(dirname -- "$2")/.link.XXXXXXXX")
trap 'rm -rf -- "$tmp"' EXIT

# Snapshot the shared Cargo artifact under lock. Independent compositions
# can then run in parallel, each with its own search path and output.
(
    flock -x 9
    CARGO_BUILD_JOBS=2 cargo build --locked --release --target wasm32-unknown-unknown \
        --target-dir "$target" --manifest-path "$sdk/transport/Cargo.toml"
    wasm-tools component new "$target/wasm32-unknown-unknown/release/wassel_transport.wasm" \
        -o "$tmp/transport.wasm"
) 9>"$target/link.lock"

wasm-tools compose -q "$tmp/transport.wasm" -d "$1" -o "$tmp/component.wasm"
wasm-tools validate --features all "$tmp/component.wasm"
mv -f -- "$tmp/component.wasm" "$2"
