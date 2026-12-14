#!/bin/sh
# Build the dependency-free WASM bridge and place it next to the static page.
# Requires: Rust stable with the wasm32-unknown-unknown target.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
cargo build --manifest-path "$here/../bridge/Cargo.toml" --release --target wasm32-unknown-unknown
cp "$here/../bridge/target/wasm32-unknown-unknown/release/from_zero_bridge.wasm" "$here/from_zero_bridge.wasm"
shasum -a 256 "$here/from_zero_bridge.wasm"
