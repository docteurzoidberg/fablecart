#!/bin/sh
# Builds the console: the core for the page, and the player without a window.
set -e
cd "$(dirname "$0")"
. ./wasm-env.sh
mkdir -p build
cargo build --release -p console-core --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/console_core.wasm build/
cargo build --release -p headless
