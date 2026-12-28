#!/bin/sh
# cart.sh GAME_DIR OUT.wasm [--libraries DIR]: builds a TypeScript cartridge with the local tools.
HERE="$(dirname "$0")"
GAME="$1" OUT="$2"
shift 2
exec "$HERE/cli/target/release/cart" build "$GAME" -o "$OUT" --runtime "$HERE/build/runtime.wasm" --sdk "$HERE/sdk" --tsc "$HERE/vendor/typescript/lib/tsc" "$@"
