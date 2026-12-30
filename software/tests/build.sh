#!/bin/sh
# Builds the small games of the tests in build/carts. Needs what ../build.sh makes.
set -e
cd "$(dirname "$0")/.."
. ./wasm-env.sh
RELEASE=target/wasm32-unknown-unknown/release
CARTS=build/carts
mkdir -p $CARTS
cargo build --release -p shooter -p hang -p heavy -p future --target wasm32-unknown-unknown
cp $RELEASE/shooter.wasm $RELEASE/hang.wasm $RELEASE/heavy.wasm $RELEASE/future.wasm $CARTS/
clang --target=wasm32 -O2 -nostdlib -Wl,--no-entry -o $CARTS/hard-state.wasm tests/carts/hard-state/main.c
