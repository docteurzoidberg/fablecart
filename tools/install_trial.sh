#!/bin/sh
# Installs a decompressed archive, changes its version, and removes it, in a home folder made for this trial.
#   install_trial.sh FOLDER_OF_THE_ARCHIVE EMPTY_FOLDER
# Needs python3, to play the part of the site of the releases. Prints PASS or FAIL lines.
ARCHIVE=$1
WORK=$2
status=0
check() {
  title=$1
  shift
  if "$@" > "$WORK/last.txt" 2>&1; then echo "PASS  install: $title"; else echo "FAIL  install: $title"; tail -20 "$WORK/last.txt"; status=1; fi
}
# says TEXT COMMAND...: whether the answer has this text, for a success or a failure.
says() {
  text=$1
  shift
  "$@" > "$WORK/answer.txt" 2>&1
  cat "$WORK/answer.txt"
  grep -qF -- "$text" "$WORK/answer.txt"
}
export HOME="$WORK/home" SHELL=/bin/bash
mkdir -p "$HOME"
echo "# mine" > "$HOME/.bashrc"
ROOT="$HOME/.local/share/fablecart"
INSTALLED="$ROOT/current/fablecart"
OWN=$("$ARCHIVE/fablecart" --version | cut -d' ' -f2)
SYSTEM="linux-$(uname -m)"

# Two other versions: the same console, that tells another number.
release() {
  folder="$WORK/release/$1/fablecart"
  mkdir -p "$folder" "$WORK/site/download/v$1"
  cp -R "$ARCHIVE/." "$folder/"
  mv "$folder/fablecart" "$folder/real"
  printf '#!/bin/sh\n[ "$1" = --version ] && echo "fablecart %s" && exit\nexec "$(dirname "$(readlink -f "$0")")/real" "$@"\n' "$1" > "$folder/fablecart"
  chmod +x "$folder/fablecart"
  file="fablecart-$1-$SYSTEM.tar.gz"
  tar -czf "$WORK/site/download/v$1/$file" -C "$WORK/release/$1" fablecart
  (cd "$WORK/site/download/v$1" && sha256sum "$file" > SHA256SUMS)
}
release 9.0.0
release 9.1.0
mkdir -p "$WORK/site/latest/download"
cp "$WORK/site/download/v9.0.0/SHA256SUMS" "$WORK/site/latest/download/"
python3 -m http.server -b 127.0.0.1 -d "$WORK/site" 8691 > /dev/null 2>&1 &
server=$!
sleep 1
export FABLECART_RELEASES=http://127.0.0.1:8691

check "nothing to update before it is installed" says "not installed" "$ARCHIVE/fablecart" update
check "setup" says "\"version\": \"$OWN\"" "$ARCHIVE/fablecart" setup
check "setup changes nothing else without asking" sh -c "! test -e '$HOME/.local/bin' && test \"\$(cat '$HOME/.bashrc')\" = '# mine'"
check "setup says what to ask" grep -q "ask the user, then ~/.local/share/fablecart/current/fablecart setup --command" "$WORK/answer.txt"
check "the installed console works" test "$("$INSTALLED" --version)" = "fablecart $OWN"
check "the command" says '~/.local/bin is not in the PATH' "$INSTALLED" setup --command
check "the command works" test "$("$HOME/.local/bin/fablecart" --version)" = "fablecart $OWN"
check "the PATH of the shell" says "open a new terminal" "$INSTALLED" setup --path
check "the PATH is added once" sh -c "'$INSTALLED' setup --path && test \$(grep -c 'local/bin' '$HOME/.bashrc') = 1"

mkdir -p "$WORK/studio/games" "$ROOT/data"
echo progress > "$ROOT/data/save"
cd "$WORK/studio" || exit 1
check "a game" "$INSTALLED" new games/first --language typescript
check "its guide does not name the version" grep -q '~/.local/share/fablecart/current/fablecart' games/first/AGENTS.md
echo old > games/first/sdk/cart-sdk.d.ts
check "update" says '"version": "9.0.0"' "$INSTALLED" update
check "the games were tried again" sh -c "grep -q 'games/first' '$WORK/answer.txt' && ! grep -q '\"ok\": false' '$WORK/answer.txt' && ! grep -qx old games/first/sdk/cart-sdk.d.ts"
check "the command follows" test "$("$HOME/.local/bin/fablecart" --version)" = "fablecart 9.0.0"
check "no newer version" says "nothing to do" "$INSTALLED" update
check "a chosen version" says '"version": "9.1.0"' "$INSTALLED" update 9.1.0
echo broken >> "$WORK/site/download/v9.0.0/fablecart-9.0.0-$SYSTEM.tar.gz"
check "the version in use stays" says "choose another version first" "$INSTALLED" uninstall 9.1.0
check "back" says '"version": "9.1.0"' "$INSTALLED" use 9.1.0
check "back to the first" says "\"version\": \"$OWN\"" "$INSTALLED" use "$OWN"
check "an unknown version" says "choose one of the installed versions" "$INSTALLED" use 5.0.0
check "one version less" says '"removed"' "$INSTALLED" uninstall 9.0.0
check "a damaged download is refused" says "is damaged" "$INSTALLED" update 9.0.0
check "and nothing changed" test "$("$INSTALLED" --version)" = "fablecart $OWN"
check "and nothing is left of it" test ! -e "$ROOT/.new"
check "a file as the source" says '"version": "9.1.0"' "$INSTALLED" update "$WORK/site/download/v9.1.0/fablecart-9.1.0-$SYSTEM.tar.gz"
check "the list of versions" says '"in_use": true' "$INSTALLED" uninstall
"$INSTALLED" use "$OWN" > /dev/null

# A cartridge made by the version 9.1.0, with a function that this console does not have.
python3 - games/first/out/game.wasm "$WORK/later.wasm" "$OWN" <<'PYTHON'
import sys
data, own = open(sys.argv[1], "rb").read(), sys.argv[3].encode()
assert data.count(b"*console" + own) == 1 and len(own) == 5
open(sys.argv[2], "wb").write(data.replace(b"*console" + own, b"*console9.1.0").replace(b"console_v0", b"console_v9"))
PYTHON
check "a cartridge finds its version" says "versions/9.1.0/fablecart play" "$INSTALLED" play "$WORK/later.wasm"

check "everything is removed" says "still has what the games kept" "$INSTALLED" uninstall --all
check "except the progress of the player" sh -c "test \"\$(ls -A '$ROOT')\" = data && test -s '$ROOT/data/save'"
check "the command and the PATH are gone" sh -c "! test -L '$HOME/.local/bin/fablecart' && test \"\$(cat '$HOME/.bashrc')\" = '# mine'"
check "setup again" "$ARCHIVE/fablecart" setup
check "everything is removed, progress included" sh -c "'$INSTALLED' uninstall --all --data && ! test -e '$ROOT'"
kill $server
exit $status
