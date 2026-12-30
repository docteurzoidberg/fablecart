#!/bin/sh
# Writes, tries and publishes a game with a decompressed archive and nothing else, on any Linux: no Rust, no Node, no network.
#   archive_trial.sh FOLDER_OF_THE_ARCHIVE EMPTY_FOLDER [GAME...]
# Each GAME is the folder of a game in TypeScript with its tests: they are run too. Prints PASS or FAIL lines, and the fingerprint of each cartridge.
FABLECART=$1/fablecart
WORK=$2
shift 2
status=0
check() {
  title=$1
  shift
  if "$@" > "$WORK/last.txt" 2>&1; then echo "PASS  archive: $title"; else echo "FAIL  archive: $title"; tail -20 "$WORK/last.txt"; status=1; fi
}
for tool in rustc cargo node tsc; do command -v $tool > /dev/null && echo "note: $tool is on this computer, this trial does not prove that it is useless"; done

check "tells its version" "$FABLECART" --version
check "a new game" "$FABLECART" new "$WORK/first" --language typescript
cd "$WORK/first" || exit 1
check "it runs, with a picture" "$FABLECART" run --frames 120 --press "30 a; 60-100 right" --shots 45
check "the picture is there" test -s out/shots/frame-00045.png
check "it can be published" "$FABLECART" build
sed -i 's/watch("x", x)/watch("x", y0)/' game/src/main.ts
check "a mistake names its line" sh -c "'$FABLECART' run | grep -q 'game/src/main.ts:[0-9]*:[0-9]*: error'"
for game in "$@"; do
  name=$(basename "$game")
  cp -r "$game" "$WORK/$name"
  cd "$WORK/$name" || exit 1
  mkdir -p sdk && cp "$(dirname "$FABLECART")/sdk/typescript/cart-sdk.d.ts" "$(dirname "$FABLECART")/libraries/voxel.d.ts" sdk/
  check "$name: its tests" "$FABLECART" test
  check "$name: published" "$FABLECART" build
done
"$FABLECART" play "$(ls "$WORK"/first/dist/*.wasm)" --port 8690 > "$WORK/play.txt" 2>&1 &
server=$!
sleep 1
for file in "" main.js carts/console_core.wasm game.wasm; do
  check "the page gives /$file" sh -c "$(command -v curl > /dev/null && echo 'curl -fsS' || echo 'wget -qO-') http://127.0.0.1:8690/$file | wc -c | grep -vqx 0"
done
kill $server
cd "$WORK" && sha256sum first/dist/*.wasm */dist/*.wasm | sort -u -k2
exit $status
