#!/bin/sh
# Builds everything, runs unit tests, then compares the browser with the player without a window.
# CHROME must point to a Chrome or Chromium executable.
set -e
cd "$(dirname "$0")/.."
. ./wasm-env.sh
cargo test -q -p console-core -p headless
./build.sh
tests/build.sh
node tests/pace.mjs
node tests/compare.mjs
