**English** · [Français](README.fr.md)

# Prototypes

Throwaway trial code of the study phase (`plans/plan-prototypes.md`): one folder per step. It is there to measure and to decide. What the console uses now lives in
[`software/`](../software/README.md); what is left here goes away with the complete program for Linux (step D3 of `plans/plan-desktop-app.md`).

Compile the console first: every folder relies on it.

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
EXTRA="$PWD/boot-lab/dist" node ../../software/tests/server.mjs
```

Then open `http://localhost:8640/?cart=/extra/boot-lab.wasm`.

## p14-menus

Mockups of the menus of the console in a cartridge: start menu, game list, menu during a game, saved states, options and messages, with three layouts and one style
(skill `console-style`). Nothing in them opens a real game. The chosen layout will be written again in the core, and this folder will then go away.

```bash
cd prototypes/p14-menus && python3 make_pictures.py && FOLDER="$PWD" ../../games/build.sh
EXTRA="$PWD/menu-lab/dist" node ../../software/tests/server.mjs
```

Then open `http://localhost:8640/?cart=/extra/menu-lab.wasm`. E and R change the layout.
