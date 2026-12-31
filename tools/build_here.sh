#!/bin/sh
# Compiles the console from its sources for this computer, and installs it for you alone: for whoever prefers not to run a program compiled elsewhere.
#   tools/build_here.sh [options of fablecart setup]
# Linux and Mac; on Windows, in WSL. Downloads about 200 MB of tools, checks their fingerprints, and keeps everything in this folder.
set -e
cd "$(dirname "$0")/.."
missing=
absent=
need() { missing="$missing
  - $1"; }
case "$(uname -s) $(uname -m)" in
  "Linux x86_64" | "Linux aarch64" | "Darwin arm64" | "Darwin x86_64") ;;
  *) need "Linux or Mac, with a processor of 64 bits: this is $(uname -s) on $(uname -m)" ;;
esac
for tool in curl tar git; do command -v $tool > /dev/null || need "$tool"; done
command -v cc > /dev/null || need "a C compiler, named cc (package gcc or build-essential on Linux, xcode-select --install on a Mac)"
python3 -c 'import tomllib' 2> /dev/null || need "Python 3.11 or later, named python3"
command -v cmake > /dev/null || need "CMake (package cmake), for the window"
if [ "$(uname)" = Linux ]; then
  # What SDL needs to find the screen and the sound. It leaves the others out when they are missing.
  for library in x11 xext xcursor xi xrandr xfixes wayland-client xkbcommon alsa libpulse libudev; do
    pkg-config --exists $library 2> /dev/null || absent="$absent $library"
  done
  [ -z "$absent" ] || need "headers for the window:$absent (on Debian and Ubuntu: sudo apt install $(tr '\n' ' ' < tools/linux-packages.txt))"
fi
if ! command -v cargo > /dev/null; then
  need "Rust: https://rustup.rs, then rustup target add wasm32-unknown-unknown"
elif [ ! -d "$(rustc --print target-libdir --target wasm32-unknown-unknown)" ]; then
  need "WebAssembly for Rust: rustup target add wasm32-unknown-unknown"
fi
[ -z "$missing" ] || { echo "Needed to compile the console, and not found:$missing" >&2; exit 1; }
software/languages/typescript/fetch-vendor.sh >&2
software/build.sh >&2
folder=$(python3 tools/build_archive.py --here)
exec "$folder/fablecart" setup "$@"
