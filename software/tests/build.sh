#!/bin/sh
# Builds the small games of the tests in build/carts. Needs what ../build.sh makes.
# Those that are wrong on purpose and stop the builder are built by the tests themselves.
set -e
cd "$(dirname "$0")/.."
. ./wasm-env.sh
RELEASE=target/wasm32-unknown-unknown/release
CARTS=build/carts
mkdir -p $CARTS
cargo build --release -p shooter -p hang -p heavy -p future -p voxel-rust --target wasm32-unknown-unknown
cp $RELEASE/shooter.wasm $RELEASE/hang.wasm $RELEASE/heavy.wasm $RELEASE/future.wasm $CARTS/
clang --target=wasm32 -O2 -nostdlib -Wl,--no-entry -o $CARTS/hard-state.wasm tests/carts/hard-state/main.c
# The same game in both languages, with one library file.
target/release/cart pack $RELEASE/voxel_rust.wasm -o $CARTS/voxel-rust.wasm --libraries build/libraries
cp $RELEASE/voxel_rust.wasm $CARTS/unpacked.wasm
for game in voxel-ts objects room; do tests/cart.sh tests/carts/$game $CARTS/$game.wasm; done
tests/cart.sh ../demos/voxel-flight/game $CARTS/textures.wasm
