#!/bin/sh
# Builds the sound room. Needs the tools of p3-typescript.
set -e
cd "$(dirname "$0")"
mkdir -p build
../p3-typescript/cart.sh game build/room.wasm
