#!/bin/sh
# Builds everything, runs unit tests, then compares the browser with the native host.
# CHROME must point to a Chrome or Chromium executable.
set -e
cd "$(dirname "$0")/.."
. ../wasm-env.sh
cargo test -q -p console-core -p headless
cargo build --release -p console-core -p shooter -p hang -p heavy -p future --target wasm32-unknown-unknown
clang --target=wasm32 -O2 -nostdlib -Wl,--no-entry -o target/wasm32-unknown-unknown/release/hard-state.wasm carts/hard-state/main.c
cargo build --release -p headless
node tests/pace.mjs
node tests/compare.mjs
