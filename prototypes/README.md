**English** · [Français](README.fr.md)

# Prototypes

Throwaway trial code of the study phase (`plans/plan-prototypes.md`): one folder per step. It is there to measure and to decide,
and is never reused as is in `software/`.

## Prerequisites

Only tried on Linux x86-64 (WSL). You need Rust with the target `wasm32-unknown-unknown`, Node 22, clang, Python 3 and a Chrome or
Chromium. The TypeScript tools are downloaded separately, about 600 MB:

```bash
rustup target add wasm32-unknown-unknown
prototypes/p3-typescript/fetch-vendor.sh
prototypes/p3-typescript/build-runtime.sh
tools/check.sh
```

The scripts load `wasm-env.sh`, which removes the folders and the user name of the computer from the compiled code. Compiling by
hand with `cargo` leaves them in: do not share the result.

## p1-empty-cart

Empty Rust cartridge, to check the compilation chain. Prerequisite:

```bash
rustup target add wasm32-unknown-unknown
```

Compilation, from the root of the repository:

```bash
cargo build --release --target wasm32-unknown-unknown --manifest-path prototypes/p1-empty-cart/Cargo.toml
```

Result: `prototypes/p1-empty-cart/target/wasm32-unknown-unknown/release/empty_cart.wasm`.

## p2-abi

Minimal contract between a game and the console, run in the browser (Web Worker) and without a window (wasmtime).

| Folder | Role |
|---|---|
| `core/` | core of the console, the same code in both hosts |
| `native/` | host without a window: scripted inputs, hashes, PNG pictures |
| `web/` | web player |
| `cart-sdk/` | functions of the console for Rust games |
| `carts/` | `shooter` (the game), `hang` (endless loop), `future` (unknown contract version), `hard-state` (state that is hard to save) |
| `tests/` | scripted inputs, local server, comparison of both hosts |

Full check, with Node 22, clang and a Chrome or Chromium:

```bash
CHROME=/path/to/chrome ./prototypes/p2-abi/tests/check.sh
```

Play, after this check, on `http://localhost:8640/?cart=shooter`:

```bash
node prototypes/p2-abi/tests/server.mjs
```

Run without a window, with a picture of the last frame:

```bash
cd prototypes/p2-abi && ./target/release/headless target/wasm32-unknown-unknown/release/shooter.wasm --inputs tests/shooter.inputs --png shot.png
```

### Save states (step P4)

The core checks each cartridge before running it (`core/src/loader.rs`) and writes the states (`core/src/state.rs`). Go back to frame
300 and replay, or save to a file that the other host can load:

```bash
cd prototypes/p2-abi
CART=target/wasm32-unknown-unknown/release/shooter.wasm
./target/release/headless $CART --inputs tests/shooter.inputs --rewind-to 300
./target/release/headless $CART --inputs tests/shooter.inputs --save-at 300 --save shooter.state
./target/release/headless $CART --inputs tests/shooter.inputs --load shooter.state
```

## p3-typescript

Games in TypeScript: types checked by TypeScript 7 (native program), erased without moving the code, then run by QuickJS embedded in
the cartridge. Relies on the hosts of `p2-abi`.

| Folder | Role |
|---|---|
| `runtime/` | QuickJS and the functions of the console, compiled once by the authors of the console |
| `cli/` | `cart build` command: checks, erases the types, assembles the cartridge |
| `sdk/` | TypeScript declarations of the functions of the console |
| `game/` | `shooter` (the game of P2), `stress` (1,000 simulated objects, 512 sprites shown) and `planes` (demo of the planes, P5) |
| `tests/` | games that are wrong on purpose, and comparison of both hosts |

Compilation tools (Linux x86-64, about 600 MB in `vendor/`, ignored by git), then full check:

```bash
./prototypes/p3-typescript/fetch-vendor.sh
CHROME=/path/to/chrome ./prototypes/p3-typescript/tests/check.sh
```

Play on `http://localhost:8640/?cart=/p3/shooter-ts.wasm` or `/?cart=/p3/planes.wasm`, measure on `http://localhost:8640/bench.html`:

```bash
node prototypes/p2-abi/tests/server.mjs
```

## p6-voxel

Shared library: a landscape to fly over, smooth or made of cubes, and objects made of cubes, in a WebAssembly module copied into the cartridge. The same file
serves the same game written in Rust and in TypeScript, which give the same pictures.

| Folder | Role |
|---|---|
| `library/` | the `voxel` library, `voxel.d.ts` that describes it, and `voxel.js` with its functions for scripts |
| `game/`, `game-rust/` | the same game in TypeScript and in Rust |
| `objects/` | trial scene of the objects: they turn, hide behind the hills and burst; models described in `sprites.txt` |
| `tests/` | comparison of both games and both hosts |

Compilation alone (needs the tools of `p3-typescript`), then full check:

```bash
./prototypes/p6-voxel/build.sh
CHROME=/path/to/chrome ./prototypes/p6-voxel/tests/check.sh
```

Play, with the same server, on `http://localhost:8640/?cart=/p6/voxel-ts.wasm` or `/?cart=/p6/voxel-rust.wasm`.

## p7-sound

Sound: 16 voices, samples, echo and music written as text. The computation is in the core of `p2-abi`; this folder holds what is
needed to hear it and try it. Both shooters also have their music and their effects.

| Folder | Role |
|---|---|
| `game/` | trial room: 12 sounds, 2 songs, a flash with each sound to judge the delay |
| `make_samples.py` | computes the three WAV samples of `game/` |
| `tests/` | games that are wrong on purpose, comparison of both hosts, live listening in Chromium |

```bash
./prototypes/p7-sound/build.sh
CHROME=/path/to/chrome ./prototypes/p7-sound/tests/check.sh
```

Listen, with the same server, on `http://localhost:8640/?cart=/p7/room.wasm`. Without ears:

```bash
./prototypes/p2-abi/target/release/headless prototypes/p7-sound/build/room.wasm --inputs prototypes/p2-abi/tests/sounds.inputs --sound-report report.txt --wav room.wav
```

## p8-agent

The `fablecart` command, the only tool of an agent that writes a game, and what `fablecart new` puts in a new folder.

| Folder | Role |
|---|---|
| `tool/` | the command: `new`, `build`, `run`, `play`; it relies on the compiled tools of the other prototypes |
| `templates/` | guide for agents (common and per language) and starting games |
| `pictures/` | everything that `sprites.txt` describes, in TypeScript and Rust from the same files |
| `duel/` | two players, on the keyboard and gamepads, and a save |
| `look/` | first person: the game holds the mouse, and gives it back for its menu |
| `tests/` | a new game in each language, mistakes included, the two demos in both hosts, and real games in the page, with a pretended gamepad and with the mouse |

```bash
cd prototypes/p8-agent/tool && cargo build --release
FABLECART=$PWD/target/release/fablecart
$FABLECART new ~/my-game --language typescript
cd ~/my-game && $FABLECART run --press "30 a; 60-100 right" --shots 45,80
```

Full check:

```bash
./prototypes/p8-agent/tests/check.sh
```

The complete games are in `games/`, at the root of the repository, and the demos in `demos/`. This compiles them and plays their
recorded tests:

```bash
./games/build.sh --test
./demos/build.sh --test
```

## p10-speed

Measures the speed of the console on a computer: small trials, each one with a single kind of work (`trials.txt`, and `trials-ts.txt` in
TypeScript), three complete games replayed, and the scenes of `demos/benchmark`, the standard game, at several loads.

| File | Role |
|---|---|
| `src/`, `ts/`, `trials.txt`, `trials-ts.txt` | the cartridges of the trials, and how many times each one does its work |
| `full.py` | the same trials with nearly as much work as a frame may hold, at more and more load, or after a rest |
| `standard.py` | fills the scenes of `demos/benchmark` up to a chosen load. Run it again when a cost or the limit changes |
| `speed.py` | plays everything, without a window, in a browser or in the native window, and writes a table and a results file |
| `build.sh`, `build-arm.sh` | the cartridges, then the tool without a window for Linux on ARM 64 bits |
| `pack.sh` | gathers what the measures need in one folder, to copy to another computer: only Python 3 is needed there |

`build-arm.sh` needs clang and `rustup target add aarch64-unknown-linux-musl`. After `tools/check.sh`:

```bash
cd prototypes/p10-speed && ./build.sh && ./build-arm.sh && ./pack.sh
cd build/fablecart-bench
python3 speed.py native
python3 speed.py standard
python3 speed.py standard native
python3 speed.py browser chromium
python3 speed.py window chromium
```

`native` and `browser` compute the frames as fast as possible and show none of them. `window` plays the three games at normal speed, picture and
sound included, and counts the pictures really shown: keep the window in front. `full`, `curve`, `jump` and `standard` do the same with
the trials and the standard game; with `native` instead of a browser, they use the program of `p11-window`. `standard` alone computes without a window, to compare
two computers. `openings` opens a game many times and says whether it ever stays still.

On a small computer, keep the screen awake and the power plugged in: many slow down their processor otherwise.

## p11-window

Plays a cartridge in a window or on the whole screen, without a browser. A trial for the future programs for Linux, Windows and Mac: no isolation, no mouse,
no menu, and it will be thrown away. It is an ordinary Linux program, x86 or ARM 64 bits, that looks for SDL2 when it starts.

| File | Role |
|---|---|
| `src/sdl.rs` | the few functions of SDL2: window, picture, sound, keyboard, gamepads |
| `src/pace.rs` | how many frames to compute for each picture, whatever the rate of the screen |
| `src/speaker.rs` | keeps a short sound queue, at most 0.5% faster or slower |
| `pads.txt` | the buttons of the gamepads that SDL does not know |
| `build-arm.sh`, `pack.sh`, `measure.py` | the ARM program, the folder to copy to another computer, and the measures there |

```bash
cd prototypes/p11-window && cargo build --release
target/release/fablecart-window ../../games/lantern-keep/dist/lantern-keep.wasm --saves ~/.local/share/fablecart
```

F11 leaves the whole screen, Escape stops the game, as well as START and SELECT held for a second. `--window` begins in a window.

## p12-isolated

The same window, with the game in another process that has no right at all: no file, no connection, no other program. The window checks everything that this
process answers, and stays open when it crashes, hangs or lies. SDL3 is built into the program. For Linux only, x86 or ARM 64 bits; it will be thrown away too.

| File | Role |
|---|---|
| `src/sandbox.rs` | takes the rights away, with two walls of Linux: Landlock and a list of allowed system calls |
| `src/probe.rs` | what code that escaped from the game would try, without and with the walls |
| `src/game.rs`, `src/link.rs` | the process of the game, and the window that asks it for each frame |
| `src/wire.rs`, `src/shared.rs` | the messages between both, and the shared memory for the picture and the sound |
| `src/sdl.rs`, `sdl-options.cmake` | the functions of SDL3, and the parts of it that are left out |
| `compare_pictures.py` | the picture must be the one of the host without a window |
| `build-arm.sh`, `pack.sh` | the ARM program, and the folder to compare it with `p11-window` on another computer |

It needs cmake, and the development packages of X11, Wayland and ALSA. The first build of SDL3 takes several minutes.

```bash
cd prototypes/p12-isolated && cargo build --release && cargo test --release && ./compare_pictures.py
target/release/fablecart-isolated --probe
target/release/fablecart-isolated ../../games/lantern-keep/dist/lantern-keep.wasm --trial crash
```

The other trials are `hang`, `garbage`, `endless` and `half`. The keys are those of `p11-window`.

## p13-boot

Mockups of the animation of the start of the console, with their sounds, in a cartridge to try them quickly. The chosen one, `1 CHECK`, will be written again in the
core, and this folder will then go away.

```bash
cd prototypes/p13-boot && FOLDER="$PWD" ../../games/build.sh
cd ../p2-abi && EXTRA="$PWD/../p13-boot/boot-lab/dist" node tests/server.mjs
```

Then open `http://localhost:8640/?cart=/extra/boot-lab.wasm`.

## p14-menus

Mockups of the menus of the console in a cartridge: start menu, game list, menu during a game, saved states, options and messages, with three layouts and one style
(skill `console-style`). Nothing in them opens a real game. The chosen layout will be written again in the core, and this folder will then go away.

```bash
cd prototypes/p14-menus && python3 make_pictures.py && FOLDER="$PWD" ../../games/build.sh
cd ../p2-abi && EXTRA="$PWD/../p14-menus/menu-lab/dist" node tests/server.mjs
```

Then open `http://localhost:8640/?cart=/extra/menu-lab.wasm`. E and R change the layout.
