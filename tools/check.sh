#!/bin/bash
# Checks the whole console: sheets, core, both hosts, Rust and TypeScript cartridges.
# Prints failures and a summary; the full output goes to the log file.
set -uo pipefail
cd "$(dirname "$0")/.."
log="${TMPDIR:-/tmp}/console-check-$$.log"
if [ -z "${CHROME:-}" ]; then
  CHROME="$(find "$HOME/.cache/ms-playwright" -type f \( -name chrome-headless-shell -o -name chrome \) 2>/dev/null | sort -V | tail -1)"
  [ -n "$CHROME" ] || CHROME="$(command -v chromium google-chrome chrome | head -1)"
fi
[ -n "$CHROME" ] || { echo "no Chrome or Chromium found: set CHROME" >&2; exit 2; }
export CHROME

status=0
run() {
  echo "== $1" | tee -a "$log"
  shift
  "$@" >>"$log" 2>&1 || { status=1; echo "FAILED: $*"; }
}
run "reference sheets" python3 tools/check_spec.py
run "console" software/build.sh
run "unit tests" cargo test -q --manifest-path software/Cargo.toml -p console-core -p native -p net -p cart -p fablecart
run "small games of the tests" software/tests/build.sh
run "pace" node software/tests/pace.mjs
run "both hosts, Rust cartridges" node software/tests/compare.mjs
run "TypeScript cartridges" node software/tests/typescript.mjs
run "libraries" node software/tests/libraries.mjs
run "games already published" node software/tests/published.mjs
run "sound" node software/tests/sound.mjs
run "pictures, gamepads and saves" node software/tests/formats.mjs
run "real games in the page" node software/tests/live.mjs
if [ "$(uname)" = Linux ]; then
  run "window" node software/tests/window.mjs
  # From its folder: the options of the libraries of the window are there.
  run "walls around a game" sh -c "cd software && cargo test -q --release -p window --features trials --target-dir target/trials"
fi
run "pause, and page inside a site" node software/tests/page.mjs
run "account, publishing, and Rust missing" node software/tests/site.mjs
run "agent command" node software/tests/command.mjs
run "guide" python3 tools/check_guide.py
run "mistakes in the guide" python3 tools/check_guide.py --self-test
run "repository of the players" python3 tools/build_studio.py
run "complete games" games/build.sh --test
run "complete games in the browser" node games/check.mjs
run "demos" demos/build.sh --test
run "demos in the browser" node demos/check.mjs
grep -E '^(FAIL|error|warning)|panicked' "$log" | cut -c1-200
echo "$(grep -c '^PASS' "$log") passed, $(grep -c '^FAIL' "$log") failed, full output: $log"
exit $status
