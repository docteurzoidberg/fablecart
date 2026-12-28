#!/bin/sh
# Builds everything, runs unit tests, then compares the browser with the native host.
# CHROME must point to a Chrome or Chromium executable.
set -e
cd "$(dirname "$0")/.."
cargo test -q -p console-core
cargo build --release -p console-core -p shooter -p hang -p future --target wasm32-unknown-unknown
cargo build --release -p headless
node tests/compare.mjs
