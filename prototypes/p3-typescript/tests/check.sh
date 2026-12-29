#!/bin/sh
# Full check of P3. Needs vendor/ (fetch-vendor.sh), Node 22 and CHROME.
set -e
cd "$(dirname "$0")/.."
. ../wasm-env.sh
[ -f build/runtime.wasm ] && [ -f build/compiler.wasm ] || ./build-runtime.sh
(cd cli && cargo test -q --release && cargo build --release)
(cd ../p2-abi && cargo build --release -p console-core -p shooter --target wasm32-unknown-unknown && cargo build --release -p headless)
node tests/check.mjs
