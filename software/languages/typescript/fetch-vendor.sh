#!/bin/sh
# Downloads the build tools into vendor/ (ignored by git), and checks their fingerprints. Linux x86-64 only.
set -e
cd "$(dirname "$0")" && mkdir -p vendor && cd vendor
QUICKJS=v0.19.0
WASI_SDK=35
TYPESCRIPT=7.1.2
# fetch FILE FINGERPRINT ADDRESS
fetch() {
  curl -fsSL --retry 2 -o "$1" "$3"
  echo "$2  $1" | sha256sum -c --quiet || { rm "$1"; echo "$3 is not the file that was expected" >&2; exit 1; }
}
if [ ! -d quickjs ]; then
  fetch quickjs.zip 755a7a2f1c432402e31d7b7e903be09ce30d73a3be6ed4c9f219e1c0621946c7 \
    "https://github.com/quickjs-ng/quickjs/releases/download/$QUICKJS/quickjs-amalgam.zip"
  mkdir quickjs && python3 -I -m zipfile -e quickjs.zip quickjs && rm quickjs.zip
fi
if [ ! -d wasi-sdk ]; then
  fetch wasi.tgz 92848e3c1e3ba924d88489232ab916af7e7ff143ae9dd5f0e437ee0ba4e88d72 \
    "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-$WASI_SDK/wasi-sdk-$WASI_SDK.0-x86_64-linux.tar.gz"
  mkdir wasi-sdk && tar -xzf wasi.tgz -C wasi-sdk --strip-components=1 && rm wasi.tgz
fi
if [ ! -d typescript ]; then
  fetch ts.tgz aebf2043dea481bfe914e5c5243c3cd988ab3b390a412340de0f96583938e866 \
    "https://registry.npmjs.org/@typescript/typescript-linux-x64/-/typescript-linux-x64-$TYPESCRIPT.tgz"
  mkdir typescript && tar -xzf ts.tgz -C typescript --strip-components=1 && rm ts.tgz
fi
