#!/bin/sh
# Reproduce every check reported for the browser slice and keep raw logs.
# Usage (inside a named slot): lockrun.sh "<name> web-slice validation" web/test/validate_all.sh [logdir]
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:-$root/reports/web-slice-validation}
mkdir -p "$out"
cd "$root"
{
  echo "commit $(git rev-parse HEAD)"; date -u +%FT%TZ; uname -a; hostname
  rustc --version; cargo --version; node --version
} > "$out/environment.txt" 2>&1
cargo test -- --nocapture > "$out/cargo_test.log" 2>&1
(cd bridge && cargo test) > "$out/bridge_test.log" 2>&1
./web/build.sh > "$out/wasm_build.log" 2>&1
(cd bridge && cargo run --release --example native_save -- 42 1000 100 3650 "$out/native_42_1000_100_3650.fzsave") > "$out/native_save.log" 2>&1
node web/test/engine_smoke.mjs "$out/native_42_1000_100_3650.fzsave" 42 1000 100 3650 > "$out/engine_smoke.log" 2>&1
node web/test/worker_protocol.mjs > "$out/worker_protocol.log" 2>&1
shasum -a 256 web/from_zero_bridge.wasm "$out"/*.fzsave > "$out/sha256.txt"
echo "all checks passed; logs in $out"
