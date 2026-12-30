#!/bin/sh
# Builds the trial for any Linux on ARM 64 bits with glibc 2.31 or later and SDL2: Raspberry Pi OS, Debian 11, Ubuntu 20.04...
# Needs cargo-zigbuild and zig, which bring the libraries of the other computer, and: rustup target add aarch64-unknown-linux-gnu
# With Nix: nix shell nixpkgs#cargo-zigbuild nixpkgs#zig -c ./build-arm.sh
set -e
cd "$(dirname "$0")"
TARGET=aarch64-unknown-linux-gnu
RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=$(cd .. && pwd)=console" \
  cargo zigbuild --release --target $TARGET.2.31
mkdir -p build
cp target/$TARGET/release/fablecart-window build/fablecart-window-aarch64
