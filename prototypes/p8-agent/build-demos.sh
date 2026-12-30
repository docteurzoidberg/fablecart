#!/bin/sh
# Builds the demos of the formats, of the gamepads and of the mouse: pictures (TypeScript and Rust, from the same files), duel and look.
# A name with -hidden is the published form of the same game: no source, no comments, compressed pictures. Needs the tools of p3-typescript and the library
# of p6-voxel.
set -e
cd "$(dirname "$0")"
. ../../software/wasm-env.sh
TOOLS=../p3-typescript
CART="$TOOLS/cli/target/release/cart"
mkdir -p build
(cd pictures/rust && cargo build --release --quiet --target wasm32-unknown-unknown)
"$CART" pack pictures/rust/target/wasm32-unknown-unknown/release/pictures_rust.wasm -o build/pictures-rust.wasm --files pictures/game
"$TOOLS/cart.sh" pictures/game build/pictures-ts.wasm
"$TOOLS/cart.sh" duel/game build/duel.wasm
"$TOOLS/cart.sh" look/game build/look.wasm --libraries ../p6-voxel/build/libraries
"$CART" publish build/pictures-ts.wasm -o build/pictures-ts-hidden.wasm --compiler "$TOOLS/build/compiler.wasm"
