#!/bin/sh
# Builds the cartridge of the trials. Needs the tools of p3-typescript and the library of p6-voxel.
set -e
cd "$(dirname "$0")"
. ../wasm-env.sh
cargo build --release --target wasm32-unknown-unknown
mkdir -p build
../p3-typescript/cli/target/release/cart pack target/wasm32-unknown-unknown/release/speed.wasm -o build/speed.wasm --libraries ../p6-voxel/build/libraries
