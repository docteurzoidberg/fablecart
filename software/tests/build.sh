#!/bin/sh
# Builds the small games of the tests in build/carts. Needs what ../build.sh makes.
# Those that are wrong on purpose and stop the builder are built by the tests themselves.
set -e
cd "$(dirname "$0")/.."
. ./wasm-env.sh
RELEASE=target/wasm32-unknown-unknown/release
CARTS=build/carts
mkdir -p $CARTS
cargo build --release -p shooter -p hang -p heavy -p future -p voxel-rust -p pictures-rust --target wasm32-unknown-unknown
cp $RELEASE/shooter.wasm $RELEASE/hang.wasm $RELEASE/heavy.wasm $RELEASE/future.wasm $CARTS/
for game in hard-state impossible greedy deep; do
  clang --target=wasm32 -O2 -nostdlib -Wl,--no-entry -o $CARTS/$game.wasm tests/carts/$game/main.c
done
# The same game in both languages, with one library file.
target/release/cart pack $RELEASE/voxel_rust.wasm -o $CARTS/voxel-rust.wasm --libraries build/libraries
cp $RELEASE/voxel_rust.wasm $CARTS/unpacked.wasm
for game in voxel-ts objects room; do tests/cart.sh tests/carts/$game $CARTS/$game.wasm; done
tests/cart.sh ../demos/voxel-flight/game $CARTS/textures.wasm
# The formats, the gamepads and the mouse. "hidden" is the published form of the same game: no source, no comments, compressed pictures.
target/release/cart pack $RELEASE/pictures_rust.wasm -o $CARTS/pictures-rust.wasm --files tests/carts/pictures/game
tests/cart.sh tests/carts/pictures/game $CARTS/pictures-ts.wasm
for game in duel look names; do tests/cart.sh tests/carts/$game/game $CARTS/$game.wasm; done
target/release/cart publish $CARTS/pictures-ts.wasm -o $CARTS/pictures-ts-hidden.wasm --compiler build/engine/compiler.wasm
