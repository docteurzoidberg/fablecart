#!/bin/sh
# Full check of P7. Needs the tools of p3-typescript, already checked, and CHROME.
set -e
cd "$(dirname "$0")/.."
. ../wasm-env.sh
(cd ../p2-abi && cargo build --release -p console-core -p shooter --target wasm32-unknown-unknown && cargo build --release -p headless)
(cd ../p3-typescript/cli && cargo build --release)
./build.sh
node tests/check.mjs
