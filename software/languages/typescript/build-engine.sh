#!/bin/sh
# Builds runtime.wasm, which runs the scripts, and compiler.wasm, which hides their source.
# Done once by the console authors, never by players.
set -e
cd "$(dirname "$0")"
OUT=../../build/engine
mkdir -p $OUT
SDK=vendor/wasi-sdk
for module in runtime compiler; do
  # -O2: a third larger than -Os, but a game in TypeScript costs 15 percent less in each frame.
  $SDK/bin/clang --target=wasm32-wasip1 -O2 -std=gnu11 -DNDEBUG -D_GNU_SOURCE -D_WASI_EMULATED_SIGNAL \
    -Wno-implicit-function-declaration -Wno-int-to-pointer-cast -Ivendor/quickjs -nostartfiles \
    engine/$module.c engine/wasi.c vendor/quickjs/quickjs-amalgam.c -lm \
    -Wl,--no-entry -Wl,--strip-all -Wl,--gc-sections -Wl,-z,stack-size=1048576 -Wl,--max-memory=16777216 \
    -o $OUT/$module.wasm
done
ls -l $OUT/*.wasm
