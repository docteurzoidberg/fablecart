#!/bin/bash
# try_game.sh GAME_DIR OUT_DIR INPUTS FRAME...
# Builds a TypeScript game, plays it without a window, and writes one PNG per FRAME.
set -euo pipefail
[ $# -ge 4 ] || { sed -n 2,3p "$0" >&2; exit 2; }
prototypes="$(cd "$(dirname "$0")/../prototypes" && pwd)"
game="$1" out="$2" inputs="$3"
shift 3
mkdir -p "$out"
name="$(basename "$game")"
"$prototypes/p3-typescript/cart.sh" "$game" "$out/$name.wasm" --libraries "$prototypes/p6-voxel/build/libraries"
for frame in "$@"; do
  "$prototypes/p2-abi/target/release/headless" "$out/$name.wasm" --inputs "$inputs" --frames "$frame" --png "$out/$name-$frame.png"
  echo "$out/$name-$frame.png"
done
