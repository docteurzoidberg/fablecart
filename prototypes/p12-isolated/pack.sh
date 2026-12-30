#!/bin/sh
# Gathers in build/fablecart-isolated what another computer needs to compare this trial with ../p11-window: both programs, the three games,
# a recording of each one and the measures. Run build-arm.sh before, or "cargo build --release", and ../p11-window/pack.sh.
set -e
cd "$(dirname "$0")"
OUT=build/fablecart-isolated
rm -rf "$OUT"
mkdir -p build
cp -r ../p11-window/build/fablecart-window "$OUT"
cp ../p11-window/measure.py "$OUT/"
[ ! -f target/release/fablecart-isolated ] || cp target/release/fablecart-isolated "$OUT/fablecart-isolated-x86_64"
[ ! -f build/fablecart-isolated-aarch64 ] || cp build/fablecart-isolated-aarch64 "$OUT/"
