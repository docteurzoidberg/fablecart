#!/bin/sh
# Gathers in build/fablecart-window what another computer needs: the program, the three games, a recording of each one and the measures.
# Run "cargo build --release" or build-arm.sh before, and ../p10-speed/pack.sh for the games.
set -e
cd "$(dirname "$0")"
OUT=build/fablecart-window
rm -rf "$OUT"
mkdir -p "$OUT/games"
for game in voxel-strike small-time lantern-keep; do
  cp "../p10-speed/build/fablecart-bench/games/$game.wasm" "../p10-speed/build/fablecart-bench/games/$game.inputs" "$OUT/games/"
done
cp measure.py "$OUT/"
[ ! -f target/release/fablecart-window ] || cp target/release/fablecart-window "$OUT/fablecart-window-x86_64"
[ ! -f build/fablecart-window-aarch64 ] || cp build/fablecart-window-aarch64 "$OUT/"
