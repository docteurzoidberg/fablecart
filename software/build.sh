#!/bin/sh
# Builds the console: the core for the page, the libraries, the engine of TypeScript when it is absent or older than its sources, and the programs.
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
ENGINE=languages/typescript
for module in runtime compiler; do
  if [ ! -f build/engine/$module.wasm ] || [ -n "$(find $ENGINE/engine $ENGINE/build-engine.sh -type f -newer build/engine/$module.wasm)" ]; then
    $ENGINE/build-engine.sh
    break
  fi
done
cargo build --release -p cart -p fablecart
cargo build --release -p window
