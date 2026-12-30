#!/bin/sh
# Builds the library, then the same game in Rust and in TypeScript with that one library file.
# Needs the tools of p3-typescript.
set -e
cd "$(dirname "$0")"
. ../../software/wasm-env.sh
TARGET=target/wasm32-unknown-unknown/release
TOOLS=../p3-typescript
mkdir -p build/libraries
# A library declares its memory: 128 KB of stack, then its tables. It never grows.
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="$CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS -C link-arg=-zstack-size=131072" cargo build --release -p voxel --target wasm32-unknown-unknown --target-dir target/library
cp target/library/wasm32-unknown-unknown/release/voxel.wasm library/voxel.d.ts library/voxel.js build/libraries/
cargo build --release -p voxel-rust --target wasm32-unknown-unknown
"$TOOLS/cli/target/release/cart" pack "$TARGET/voxel_rust.wasm" -o build/voxel-rust.wasm --libraries build/libraries
"$TOOLS/cli/target/release/cart" build game -o build/voxel-ts.wasm --runtime "$TOOLS/build/runtime.wasm" --sdk "$TOOLS/sdk" --tsc "$TOOLS/vendor/typescript/lib/tsc" --libraries build/libraries
"$TOOLS/cli/target/release/cart" build objects -o build/objects.wasm --runtime "$TOOLS/build/runtime.wasm" --sdk "$TOOLS/sdk" --tsc "$TOOLS/vendor/typescript/lib/tsc" --libraries build/libraries
"$TOOLS/cli/target/release/cart" build ../../demos/voxel-flight/game -o build/textures.wasm --runtime "$TOOLS/build/runtime.wasm" --sdk "$TOOLS/sdk" --tsc "$TOOLS/vendor/typescript/lib/tsc" --libraries build/libraries
