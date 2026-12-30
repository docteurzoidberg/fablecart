# To be sourced from a folder of the repository before any cargo build.
# Compiled code names its source files in error messages: without this, a game that is
# shared would tell the folders and the user name of whoever built it.
REPOSITORY=$(pwd)
while [ ! -f "$REPOSITORY/software/wasm-env.sh" ]; do REPOSITORY=$(dirname "$REPOSITORY"); done
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=$(rustc --print sysroot)=rust --remap-path-prefix=$REPOSITORY=console"
export CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS
