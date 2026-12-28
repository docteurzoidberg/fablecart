#!/bin/sh
# cart.sh GAME_DIR OUT.wasm: builds a TypeScript cartridge with the local tools.
HERE="$(dirname "$0")"
exec "$HERE/cli/target/release/cart" build "$1" -o "$2" --runtime "$HERE/build/runtime.wasm" --sdk "$HERE/sdk" --tsc "$HERE/vendor/typescript/lib/tsc"
