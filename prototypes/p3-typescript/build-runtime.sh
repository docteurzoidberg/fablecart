#!/bin/sh
# Builds runtime.wasm: done once by the console authors, never by players.
set -e
cd "$(dirname "$0")" && mkdir -p build
SDK=vendor/wasi-sdk
$SDK/bin/clang --target=wasm32-wasip1 -Os -std=gnu11 -DNDEBUG -D_GNU_SOURCE -D_WASI_EMULATED_SIGNAL \
  -Wno-implicit-function-declaration -Wno-int-to-pointer-cast -Ivendor/quickjs -nostartfiles \
  runtime/runtime.c runtime/wasi.c vendor/quickjs/quickjs-amalgam.c -lm \
  -Wl,--no-entry -Wl,--strip-all -Wl,--gc-sections -Wl,-z,stack-size=1048576 -Wl,--max-memory=16777216 \
  -o build/runtime.wasm
ls -l build/runtime.wasm
