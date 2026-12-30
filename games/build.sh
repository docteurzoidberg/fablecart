#!/bin/sh
# Builds the complete games with the current functions of the console: GAME/dist/GAME.wasm. With --test, also runs their tests.
# FOLDER=PATH builds the games of another folder: demos/build.sh does it.
# Each folder is the project of a player, without what "fablecart new" makes: sdk/ is put back here.
set -e
PROTOTYPES=$(cd "$(dirname "$0")/../prototypes" && pwd)
cd "${FOLDER:-$(dirname "$0")}"
FABLECART="$PROTOTYPES/p8-agent/tool/target/release/fablecart"
status=0
for game in */; do
  game=${game%/}
  if [ -f "$game/Cargo.toml" ]; then
    mkdir -p "$game/sdk/src"
    cp "$PROTOTYPES/p8-agent/templates/rust/files/sdk/Cargo.toml" "$game/sdk/"
    cp "$PROTOTYPES/../software/languages/rust/src/lib.rs" "$game/sdk/src/"
  else
    mkdir -p "$game/sdk"
    cp "$PROTOTYPES/../software/languages/typescript/sdk/cart-sdk.d.ts" "$game/sdk/"
  fi
  (cd "$game" && "$FABLECART" build)
  if [ "$1" = --test ]; then
    report=$(cd "$game" && "$FABLECART" test) && result=PASS || { result=FAIL; status=1; }
    echo "$result  $game: tests of tests/TESTS.md"
    [ $result = PASS ] || echo "$report"
  fi
done
exit $status
