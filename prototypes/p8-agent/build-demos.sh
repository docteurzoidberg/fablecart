#!/bin/sh
# Builds the demos of the formats and of the gamepads: pictures (TypeScript and Rust, from the same files) and duel.
# A name with -hidden is the published form of the same game: no source, no comments, compressed pictures. Needs the tools of p3-typescript.
set -e
cd "$(dirname "$0")"
. ../wasm-env.sh
TOOLS=../p3-typescript
CART="$TOOLS/cli/target/release/cart"
mkdir -p build
(cd pictures/rust && cargo build --release --quiet --target wasm32-unknown-unknown)
"$CART" pack pictures/rust/target/wasm32-unknown-unknown/release/pictures_rust.wasm -o build/pictures-rust.wasm --files pictures/game
"$TOOLS/cart.sh" pictures/game build/pictures-ts.wasm
"$TOOLS/cart.sh" duel/game build/duel.wasm
"$CART" publish build/pictures-ts.wasm -o build/pictures-ts-hidden.wasm --compiler "$TOOLS/build/compiler.wasm"
