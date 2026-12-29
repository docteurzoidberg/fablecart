#!/bin/sh
# Builds the games written by agents, with the current functions of the console: GAME/dist/GAME.wasm.
set -e
cd "$(dirname "$0")"
for game in */; do
  mkdir -p "$game/sdk/src"
  if [ -f "$game/Cargo.toml" ]; then
    cp ../templates/rust/files/sdk/Cargo.toml "$game/sdk/"
    cp ../../p2-abi/cart-sdk/src/lib.rs "$game/sdk/src/"
  else
    rmdir "$game/sdk/src"
    cp ../../p3-typescript/sdk/cart-sdk.d.ts "$game/sdk/"
  fi
  (cd "$game" && ../../tool/target/release/console build)
done
