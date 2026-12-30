#!/bin/sh
# cart.sh GAME_DIR OUT.wasm: builds a TypeScript cartridge with the tools of this repository, libraries included.
SOFTWARE="$(cd "$(dirname "$0")/.." && pwd)"
TYPESCRIPT="$SOFTWARE/languages/typescript"
exec "$SOFTWARE/target/release/cart" build "$1" -o "$2" --runtime "$SOFTWARE/build/engine/runtime.wasm" --sdk "$TYPESCRIPT/sdk" \
  --tsc "$TYPESCRIPT/vendor/typescript/lib/tsc" --libraries "$SOFTWARE/build/libraries"
