#!/bin/sh
# Full check of P8. Needs the tools of p3-typescript and the library of p6-voxel, already built, and CHROME.
set -e
cd "$(dirname "$0")/.."
. ../../software/wasm-env.sh
../../software/build.sh
(cd ../p3-typescript/cli && cargo build --release)
(cd tool && cargo test -q --release && cargo build --release)
./build-demos.sh
node tests/formats.mjs
node tests/live.mjs
node tests/check.mjs
