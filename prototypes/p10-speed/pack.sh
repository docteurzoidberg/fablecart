#!/bin/sh
# Gathers everything the measures need in build/fablecart-bench: the folder can be copied to another computer, where only
# Python 3 is needed, and a browser. Run build.sh, build-arm.sh and tools/check.sh before.
set -e
cd "$(dirname "$0")"
OUT=build/fablecart-bench
rm -rf "$OUT/web" "$OUT/games"
mkdir -p "$OUT/web/carts" "$OUT/games"
cp speed.py trials.txt "$OUT/"
cp build/speed.wasm "$OUT/games/"
for game in voxel-strike small-time lantern-keep; do
  cp "../../games/$game/dist/$game.wasm" "$OUT/games/"
done
cp ../../games/voxel-strike/tests/win-and-restart.inputs "$OUT/games/voxel-strike.inputs"
cp ../../games/small-time/tests/win-and-restart.inputs "$OUT/games/small-time.inputs"
cp ../../games/lantern-keep/tests/friend_victory.inputs "$OUT/games/lantern-keep.inputs"
cp ../p2-abi/web/*.js ../p2-abi/web/index.html "$OUT/web/"
cp ../p2-abi/target/wasm32-unknown-unknown/release/console_core.wasm "$OUT/web/carts/"
cp ../p2-abi/target/release/headless "$OUT/headless-x86_64"
[ ! -f build/headless-arm64 ] || cp build/headless-arm64 "$OUT/headless-aarch64"
