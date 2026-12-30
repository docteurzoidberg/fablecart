#!/bin/sh
# Full check of P7. Needs the tools of p3-typescript, already checked, and CHROME.
set -e
cd "$(dirname "$0")/.."
. ../../software/wasm-env.sh
../../software/build.sh
(cd ../p3-typescript/cli && cargo build --release)
./build.sh
node tests/check.mjs
