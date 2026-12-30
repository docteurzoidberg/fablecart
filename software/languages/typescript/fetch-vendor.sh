#!/bin/sh
# Downloads the build tools into vendor/ (ignored by git). Linux x86-64 only.
set -e
cd "$(dirname "$0")" && mkdir -p vendor && cd vendor
QUICKJS=v0.19.0
WASI_SDK=35
TYPESCRIPT=7.1.2
if [ ! -d quickjs ]; then
  curl -fsSL -o quickjs.zip "https://github.com/quickjs-ng/quickjs/releases/download/$QUICKJS/quickjs-amalgam.zip"
  mkdir quickjs && python3 -I -m zipfile -e quickjs.zip quickjs && rm quickjs.zip
fi
if [ ! -d wasi-sdk ]; then
  curl -fsSL -o wasi.tgz "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-$WASI_SDK/wasi-sdk-$WASI_SDK.0-x86_64-linux.tar.gz"
  mkdir wasi-sdk && tar -xzf wasi.tgz -C wasi-sdk --strip-components=1 && rm wasi.tgz
fi
if [ ! -d typescript ]; then
  curl -fsSL -o ts.tgz "https://registry.npmjs.org/@typescript/typescript-linux-x64/-/typescript-linux-x64-$TYPESCRIPT.tgz"
  mkdir typescript && tar -xzf ts.tgz -C typescript --strip-components=1 && rm ts.tgz
fi
