#!/bin/sh
# Builds the cartridges of the trials: the lists as written, then the same with nearly as much work as a frame may hold.
# Needs what software/build.sh makes.
set -e
cd "$(dirname "$0")"
. ../../software/wasm-env.sh
mkdir -p build/ts

# rust LIST FRAMES CARTRIDGE
rust() {
  TRIALS="$1" TRIAL_FRAMES="$2" cargo build --release --target wasm32-unknown-unknown
  ../../software/target/release/cart pack target/wasm32-unknown-unknown/release/speed.wasm -o "$3" --libraries ../../software/build/libraries
  ./add_file.py "$3"
}

# script LIST FRAMES CARTRIDGE
script() {
  cp ts/main.ts build/ts/
  {
    echo "export const trialFrames = $2;"
    echo "export const trials = ["
    sed -n 's/^\([a-z_0-9]*\) \([0-9]*\)$/  { name: "\1", times: \2 },/p' "$1"
    echo "];"
  } > build/ts/trials.ts
  ../../software/tests/cart.sh build/ts "$3"
}

# The compiler looks for the list from src/. Frames of each trial: as in speed.py.
rust ../trials.txt 120 build/speed.wasm
script trials-ts.txt 120 build/speed-ts.wasm
./full.py
for kind in full curve jump; do
  rust "../build/$kind.txt" 600 "build/speed-$kind.wasm"
done
for kind in full curve; do
  script "build/$kind-ts.txt" 600 "build/speed-ts-$kind.wasm"
done
# The standard game: the scenes of demos/benchmark.
./standard.py
./full.py check
