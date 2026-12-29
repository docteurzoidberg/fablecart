#!/bin/sh
# Full check of P8. Needs the tools of p3-typescript and the library of p6-voxel, already built, and CHROME.
set -e
cd "$(dirname "$0")/.."
. ../wasm-env.sh
(cd ../p2-abi && cargo build --release -p console-core --target wasm32-unknown-unknown && cargo test -q -p headless && cargo build --release -p headless)
(cd ../p3-typescript/cli && cargo build --release)
(cd tool && cargo test -q --release && cargo build --release)
./build-demos.sh
node tests/formats.mjs
node tests/live.mjs
games/build.sh
node tests/check.mjs
