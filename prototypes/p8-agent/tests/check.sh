#!/bin/sh
# Full check of P8. Needs CHROME.
set -e
cd "$(dirname "$0")/.."
. ../../software/wasm-env.sh
../../software/build.sh
(cd tool && cargo test -q --release && cargo build --release)
./build-demos.sh
node tests/formats.mjs
node tests/live.mjs
node tests/check.mjs
