#!/bin/sh
# Builds the complete games with the current functions of the console: GAME/dist/GAME.wasm. With --test, also runs their tests.
# FOLDER=PATH builds the games of another folder: demos/build.sh does it.
# Each folder is the project of a player, without what "console new" makes: sdk/ and the command ./console are put back here.
set -e
PROTOTYPES=$(cd "$(dirname "$0")/../prototypes" && pwd)
cd "${FOLDER:-$(dirname "$0")}"
CONSOLE="$PROTOTYPES/p8-agent/tool/target/release/console"
status=0
for game in */; do
  game=${game%/}
  if [ -f "$game/Cargo.toml" ]; then
    mkdir -p "$game/sdk/src"
    cp "$PROTOTYPES/p8-agent/templates/rust/files/sdk/Cargo.toml" "$game/sdk/"
    cp "$PROTOTYPES/p2-abi/cart-sdk/src/lib.rs" "$game/sdk/src/"
  else
    mkdir -p "$game/sdk"
    cp "$PROTOTYPES/p3-typescript/sdk/cart-sdk.d.ts" "$game/sdk/"
  fi
  printf '#!/bin/sh\ncd "$(dirname "$0")" && exec "%s" "$@"\n' "$CONSOLE" > "$game/console"
  chmod +x "$game/console"
  "$game/console" build
  if [ "$1" = --test ]; then
    report=$("$game/console" test) && result=PASS || { result=FAIL; status=1; }
    echo "$result  $game: tests of tests/TESTS.md"
    [ $result = PASS ] || echo "$report"
  fi
done
exit $status
