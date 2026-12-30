#!/bin/sh
# Builds the trial for Linux on ARM 64 bits with glibc 2.31 or later. SDL3 is inside; it looks for the libraries of the screen and of the
# sound when it starts. Needs Nix, which only downloads files here (nothing is installed), cmake, wayland-scanner, and:
# rustup target add aarch64-unknown-linux-gnu
set -e
cd "$(dirname "$0")"
TARGET=aarch64-unknown-linux-gnu
ROOT="$PWD/build/arm-root"
nix_do() { nix --extra-experimental-features "nix-command flakes" "$@"; }

# Headers and libraries of the other computer, in one folder. SDL only reads the headers and the names of the libraries.
if [ ! -f "$ROOT/ready" ]; then
  rm -rf "$ROOT"
  mkdir -p "$ROOT/include" "$ROOT/lib/pkgconfig"
  for name in libx11 libxext libxcursor libxi libxrandr libxfixes libxrender libxscrnsaver libxtst xorgproto libxcb libxau libxdmcp \
    libxkbcommon wayland alsa-lib libpulseaudio libglvnd libgbm libdrm udev dbus libdecor pipewire libffi; do
    for output in dev out lib; do
      path=$(nix_do build --max-jobs 0 --no-link --print-out-paths "nixpkgs#legacyPackages.aarch64-linux.$name.$output" 2>/dev/null) || continue
      [ ! -d "$path/include" ] || cp -rsn --no-preserve=mode "$path/include/." "$ROOT/include/"
      # Some packages keep a part of their headers beside their libraries.
      for folder in "$path"/lib/*/include; do
        [ ! -d "$folder" ] || { mkdir -p "$ROOT/lib/$(basename "$(dirname "$folder")")" && ln -sfn "$folder" "$ROOT/lib/$(basename "$(dirname "$folder")")/include"; }
      done
      for library in "$path"/lib/*.so*; do [ ! -e "$library" ] || ln -sf "$library" "$ROOT/lib/"; done
      for file in "$path"/lib/pkgconfig/*.pc "$path"/share/pkgconfig/*.pc; do
        [ ! -f "$file" ] || sed -E "s|/nix/store/[^/ ]+|$ROOT|g" "$file" > "$ROOT/lib/pkgconfig/$(basename "$file")"
      done
    done
  done
  touch "$ROOT/ready"
fi

export PKG_CONFIG_LIBDIR="$ROOT/lib/pkgconfig" PKG_CONFIG_ALLOW_CROSS=1 CMAKE_PREFIX_PATH="$ROOT"
export RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=$(cd .. && pwd)=console"
nix_do shell nixpkgs#cargo-zigbuild nixpkgs#zig -c cargo zigbuild --release --target $TARGET.2.31
# SDL leaves out what it does not find, without failing: X11 and ALSA must be there.
for library in libX11.so libwayland-client.so libasound.so libpulse.so libEGL.so; do
  grep -qa "$library" target/$TARGET/release/fablecart-isolated || { echo "SDL was built without $library" >&2; exit 1; }
done
cp target/$TARGET/release/fablecart-isolated build/fablecart-isolated-aarch64
