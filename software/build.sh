#!/bin/sh
# Builds the console: the core for the page, the libraries, the engine of TypeScript when it is absent, and the programs.
set -e
cd "$(dirname "$0")"
. ./wasm-env.sh
WASM=wasm32-unknown-unknown
mkdir -p build/libraries
cargo build --release -p console-core --target $WASM
cp target/$WASM/release/console_core.wasm build/
# A library declares its memory: 128 KB of stack, then its tables. It never grows.
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="$CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS -C link-arg=-zstack-size=131072" \
  cargo build --release -p voxel --target $WASM --target-dir target/library
cp target/library/$WASM/release/voxel.wasm libraries/voxel/typescript/voxel.d.ts libraries/voxel/typescript/voxel.js build/libraries/
[ -f build/engine/runtime.wasm ] && [ -f build/engine/compiler.wasm ] || languages/typescript/build-engine.sh
cargo build --release -p cart -p fablecart
# The window only exists for Linux yet.
[ "$(uname)" != Linux ] || cargo build --release -p window
