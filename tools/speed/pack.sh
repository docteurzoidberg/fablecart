#!/bin/sh
# Gathers everything the measures need in build/fablecart-bench: the folder can be copied to another computer, where only
# Python 3 is needed, and a browser. Run build.sh, tools/check.sh and tools/build_archive.py before.
set -e
cd "$(dirname "$0")"
OUT=build/fablecart-bench
rm -rf "$OUT/web" "$OUT/games"
mkdir -p "$OUT/web/carts" "$OUT/games"
cp speed.py trials.txt trials-ts.txt build/full.txt build/full-ts.txt build/curve*.txt build/jump.txt build/standard.txt build/loads.json "$OUT/"
cp build/speed*.wasm "$OUT/games/"
for game in voxel-strike small-time lantern-keep; do
  cp "../../games/$game/dist/$game.wasm" "$OUT/games/"
done
cp ../../games/voxel-strike/tests/win-and-restart.inputs "$OUT/games/voxel-strike.inputs"
cp ../../games/small-time/tests/win-and-restart.inputs "$OUT/games/small-time.inputs"
cp ../../games/lantern-keep/tests/friend_victory.inputs "$OUT/games/lantern-keep.inputs"
cp ../../software/web/*.js ../../software/web/index.html "$OUT/web/"
cp ../../software/build/console_core.wasm "$OUT/web/carts/"
# The programs of the archives: the window needs the one of the game beside it.
for processor in x86_64 aarch64; do
  command="../../software/target/$processor-unknown-linux-musl/release" window="../../software/target/$processor-unknown-linux-gnu/release"
  [ -f "$command/fablecart" ] && [ -f "$window/fablecart-window" ] || continue
  mkdir -p "$OUT/$processor"
  cp "$command/fablecart" "$window/fablecart-window" "$window/fablecart-game" "$OUT/$processor/"
done
