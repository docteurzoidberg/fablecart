#!/bin/sh
# Builds the tool without window for a Linux on ARM 64 bits, such as a Raspberry Pi 4. The file needs nothing else there.
# Needs clang and: rustup target add aarch64-unknown-linux-musl
set -e
cd "$(dirname "$0")"
TARGET=aarch64-unknown-linux-musl
CC_aarch64_unknown_linux_musl=clang AR_aarch64_unknown_linux_musl=llvm-ar \
CFLAGS_aarch64_unknown_linux_musl="-ffreestanding -nostdlibinc -I$PWD/arm-include" \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
  cargo build --release -p fablecart --target $TARGET --manifest-path ../../software/Cargo.toml
mkdir -p build
cp ../../software/target/$TARGET/release/fablecart build/fablecart-arm64
