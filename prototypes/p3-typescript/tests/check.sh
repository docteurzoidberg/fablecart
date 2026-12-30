#!/bin/sh
# Full check of P3. Needs vendor/ (fetch-vendor.sh), Node 22 and CHROME.
set -e
cd "$(dirname "$0")/.."
. ../../software/wasm-env.sh
[ -f build/runtime.wasm ] && [ -f build/compiler.wasm ] || ./build-runtime.sh
(cd cli && cargo test -q --release && cargo build --release)
../../software/build.sh
node tests/check.mjs
