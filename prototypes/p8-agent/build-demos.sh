#!/bin/sh
# Builds the demos of the formats, of the gamepads and of the mouse: pictures (TypeScript and Rust, from the same files), duel and look.
# A name with -hidden is the published form of the same game: no source, no comments, compressed pictures. Needs software/build.sh.
set -e
cd "$(dirname "$0")"
. ../../software/wasm-env.sh
SOFTWARE=../../software
CART="$SOFTWARE/target/release/cart"
mkdir -p build
(cd pictures/rust && cargo build --release --quiet --target wasm32-unknown-unknown)
"$CART" pack pictures/rust/target/wasm32-unknown-unknown/release/pictures_rust.wasm -o build/pictures-rust.wasm --files pictures/game
"$SOFTWARE/tests/cart.sh" pictures/game build/pictures-ts.wasm
"$SOFTWARE/tests/cart.sh" duel/game build/duel.wasm
"$SOFTWARE/tests/cart.sh" look/game build/look.wasm
"$CART" publish build/pictures-ts.wasm -o build/pictures-ts-hidden.wasm --compiler "$SOFTWARE/build/engine/compiler.wasm"
