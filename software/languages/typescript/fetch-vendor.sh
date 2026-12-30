#!/bin/sh
# Downloads the build tools into vendor/ (ignored by git), and checks their fingerprints. Linux and Mac.
set -e
cd "$(dirname "$0")" && mkdir -p vendor && cd vendor
QUICKJS=v0.19.0
WASI_SDK=35
TYPESCRIPT=7.1.2
case "$(uname -s) $(uname -m)" in
  "Linux x86_64")
    wasi=x86_64-linux wasi_sum=92848e3c1e3ba924d88489232ab916af7e7ff143ae9dd5f0e437ee0ba4e88d72
    ts=linux-x64 ts_sum=aebf2043dea481bfe914e5c5243c3cd988ab3b390a412340de0f96583938e866 ;;
  "Linux aarch64")
    wasi=arm64-linux wasi_sum=9f80f1cf1a9fcbcd205a9ac1f0a73b3e979b1f21a91838969429a4fd6401c76d
    ts=linux-arm64 ts_sum=4a04ab4ee5df406b2de7fa09e8c32bdb6992d759cb7d646e176e19bbd8f2d7ea ;;
  "Darwin arm64")
    wasi=arm64-macos wasi_sum=257b6c4cf1fa06006418c59e7c53a5ccf7d7020a8f18698ddef5550c17db3109
    ts=darwin-arm64 ts_sum=2b7fe05be9042551561fe37c9e5e9056d2dd44682593e236246a99c45698e673 ;;
  "Darwin x86_64")
    wasi=x86_64-macos wasi_sum=6499bc021cfe4d9130505ea54e3fa2334c994db8839051fb400eefbbe55f3b52
    ts=darwin-x64 ts_sum=d1765962e9176fda231636bcf6e7b42ac0db538dcf52f01c93786a6cd27a1c60 ;;
  *) echo "no build tools for $(uname -s) on $(uname -m)" >&2; exit 1 ;;
esac
# A Mac has shasum, and its own sha256sum, with other options.
fingerprint() { if command -v shasum > /dev/null; then shasum -a 256 "$1"; else sha256sum "$1"; fi | cut -d" " -f1; }
# fetch FILE FINGERPRINT ADDRESS
fetch() {
  curl -fsSL --retry 2 -o "$1" "$3"
  [ "$(fingerprint "$1")" = "$2" ] || { rm "$1"; echo "$3 is not the file that was expected" >&2; exit 1; }
}
if [ ! -d quickjs ]; then
  fetch quickjs.zip 755a7a2f1c432402e31d7b7e903be09ce30d73a3be6ed4c9f219e1c0621946c7 \
    "https://github.com/quickjs-ng/quickjs/releases/download/$QUICKJS/quickjs-amalgam.zip"
  mkdir quickjs && python3 -I -m zipfile -e quickjs.zip quickjs && rm quickjs.zip
fi
if [ ! -d wasi-sdk ]; then
  fetch wasi.tgz $wasi_sum \
    "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-$WASI_SDK/wasi-sdk-$WASI_SDK.0-$wasi.tar.gz"
  mkdir wasi-sdk && tar -xzf wasi.tgz -C wasi-sdk --strip-components=1 && rm wasi.tgz
fi
if [ ! -d typescript ]; then
  fetch ts.tgz $ts_sum \
    "https://registry.npmjs.org/@typescript/typescript-$ts/-/typescript-$ts-$TYPESCRIPT.tgz"
  mkdir typescript && tar -xzf ts.tgz -C typescript --strip-components=1 && rm ts.tgz
fi
