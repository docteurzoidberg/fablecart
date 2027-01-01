**English** · [Français](README.fr.md)

# The code of the console

| Folder | Role |
|---|---|
| `core/` | the core: pictures, sound, buttons, limits, save states. The same code in the browser and on a computer |
| `web/` | runs a cartridge in the browser: `fablecart play`, the demos online |
| `native/` | runs a cartridge on a computer |
| `net/` | what the console asks on the network: its new versions, and the games of the site |
| `window/` | plays in a window: screen, sound and menus in one program, the code of the game in another one without any right |
| `cart/` | puts a cartridge together: checks and erases the types, reads the pictures, adds the libraries, hides the source |
| `command/` | the `fablecart` command, and `templates/`: the guide for agents and the starting games |
| `languages/rust/` | the functions of the console for a game in Rust |
| `languages/typescript/` | the same for a game in TypeScript, in `sdk/`, and the engine that runs it, in `engine/` |
| `libraries/voxel/` | landscapes and objects made of cubes: the computation in `src/`, written once, then one folder per language |
| `tests/` | the tests of the whole console, and their small games in `carts/` |

## Compile

Tried on Linux x86-64, WSL included, and on a Mac with an Apple processor. On Windows, use WSL. You need Rust, clang and CMake, and on Linux the packages of `tools/linux-packages.txt` (their names on Debian and Ubuntu). The tools for TypeScript are downloaded separately, about 600 MB:

```bash
rustup target add wasm32-unknown-unknown
software/languages/typescript/fetch-vendor.sh
software/build.sh
```

To compile it and install it for you, like the version to download, one command does everything and names what is missing: `tools/build_here.sh`.

Otherwise the command is then `software/target/release/fablecart`:

```bash
FABLECART=$PWD/software/target/release/fablecart
$FABLECART new ~/my-game --language typescript
cd ~/my-game && $FABLECART run --press "30 a; 60-100 right" --shots 45,80
```

What the scripts make goes to `software/build/` and `software/target/`, ignored by git. They load `wasm-env.sh`, which removes the folders and the user name of the
computer from the compiled code. Compiling by hand with `cargo` leaves them in: do not share the result.

`build.sh` only makes the engine of TypeScript when it is absent or older than its sources in `languages/typescript/engine/`; `languages/typescript/build-engine.sh` always makes it.

## Check

Everything, with Node 22, Python 3 and a Chrome or Chromium:

```bash
tools/check.sh
```

One part alone, after `software/build.sh` and `software/tests/build.sh`:

```bash
CHROME=/path/to/chrome node software/tests/sound.mjs
```

| Test | What it proves |
|---|---|
| `compare.mjs` | a game in Rust is the same in the browser and without a window, frame by frame, and goes back in time |
| `typescript.mjs` | the same in TypeScript, and mistakes name their line |
| `libraries.mjs` | one library file serves both languages, with the same pictures |
| `published.mjs` | the eleven games of the site, kept as their players have them, still give the same pictures, sounds and costs. One game alone: `published.mjs swarm` |
| `sound.mjs` | the sound, its report, and live listening in the browser |
| `formats.mjs` | pictures described by files, gamepads, mouse and saves |
| `live.mjs` | real games in the page, with a pretended gamepad and with the mouse |
| `page.mjs` | the pause of the player, and the page inside the one of a site, under strict security rules |
| `site.mjs` | the account of the player and `fablecart publish`, against a pretended site; what a computer without Rust is told |
| `command.mjs` | a new game in each language, and what the command answers to every mistake |
| `window.mjs` | the window, without a screen: its menus, and a game recorded there that plays the same again. `cargo test -p window --features trials` adds the walls around a game, and its breakdowns |
| `pace.mjs` | how many frames to compute for each picture of the screen |

## Look and listen

A local page plays the small games of the tests, on `http://localhost:8640/?cart=shooter`, or `planes`, `voxel-ts`, `room`, `duel`:

```bash
node software/tests/server.mjs
```

Without a window, `fablecart run FILE.wasm` keeps the last picture, the sound, and what an ear would have noticed:

```bash
cd software
CART=build/carts/room.wasm
target/release/fablecart run $CART --inputs tests/inputs/sounds.inputs --png shot.png --wav room.wav --sound-report report.txt
```

It also goes back to a moment and plays again, or saves it in a file that the browser can load:

```bash
target/release/fablecart run $CART --inputs tests/inputs/sounds.inputs --rewind-to 300
target/release/fablecart run $CART --inputs tests/inputs/sounds.inputs --save-at 300 --save room.state
target/release/fablecart run $CART --inputs tests/inputs/sounds.inputs --load room.state
```

All its options are in [agent-tools.md](../docs/spec/agent-tools.md).
