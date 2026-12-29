#!/bin/sh
# Builds the demos, one per ability of the console, exactly like the games: DEMO/dist/DEMO.wasm. With --test, also runs their tests.
here=$(cd "$(dirname "$0")" && pwd)
FOLDER="$here" exec "$here/../games/build.sh" "$@"
