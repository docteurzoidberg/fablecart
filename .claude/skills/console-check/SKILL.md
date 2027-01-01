---
name: console-check
description: Check the Fablecart fantasy console and see what it shows — every check in one command, pictures of a game without a window, browser and native compared, trial in Firefox, time per frame. Load it before saying that a change of the core, the hosts, the SDK, the TypeScript engine or a cartridge is finished, when a check fails or two hosts give different pictures, and to show a game.
---

# Check the console

## Check everything

```bash
tools/check.sh
```

It finds Chromium by itself (otherwise, `CHROME=/path`), compares the sheets with the code, compiles, then plays every cartridge
in both hosts. It needs `software/languages/typescript/vendor/`; if it is missing, `fetch-vendor.sh` downloads it (600 MB: ask
first). It takes about 25 minutes on two cores: run it in the background, and alone (`CLAUDE.local.md` may say how on this computer).

`check.sh` compiles the engine of TypeScript again when its sources are newer, since 2027-01-01: an old engine had made the check of the libraries fail with "Could not find export".

While agents use the `fablecart` command, do not compile in `software/`: copy the repository elsewhere and check the copy.

## See a game

```bash
tools/try_game.sh software/tests/carts/planes "$SCRATCH" software/tests/inputs/planes.inputs 110 290 450
```

Then read the PNG files. Hashes prove that two hosts agree, not that the picture is good: look at one picture at least of
every screen that changed. A Rust cartridge runs directly with `fablecart run FILE.wasm` (options in `docs/spec/agent-tools.md`).

## Hear a game

`fablecart run CARTRIDGE.wasm --inputs FILE --sound-report report.txt --wav sound.wav`. Hashes include the sound: a difference without a
difference on the screen comes from it. Live, `&listen=SECONDS` in the address of the page measures the delay and the gaps. Only
the user can tell if it sounds good: give them the address.

## The page stays still

A game that stops without any message, not even the one of the watchdog, means that the page itself waits. Met on 2026-12-30: reading
`AudioContext.outputLatency` blocked Firefox on Linux for ever, about once in six openings. Never read it during a game. It needs a visible window with
sound: tests without a window or with `&frames=` never open the sound. `python3 speed.py openings firefox` (`tools/speed`) opens a game
twelve times. To find such a cause, leave the page blocked and read the stack of its process with `gdb -p PID -batch -ex bt`.

A picture of the page taken by Playwright in Firefox without a window sometimes lasts 10 seconds, and the game stands still meanwhile, black if it had just started: 8 times in 240, never in 120 without a
picture (measured by the session of the site, 2026-12-31). It is the tool, not the console.

A new browser profile downloads and stores many things during its first minutes: it slows a measure down. `speed.py` turns that off, and plays once before counting.

## Two hosts disagree

1. Write the hashes with `--hashes`, and find the first frame that differs.
2. Look first for: a mathematical function of the system instead of `libm`, a state of the game or the console missing from
   `Console::to_bytes`, a function connected in only one of the hosts.

## Share a cartridge

A complete game goes to `games/`, a demo of one ability to `demos/`, with the structure of the project of a player, without its `sdk/`:
`games/build.sh` makes it again, and `games/build.sh --test` plays its `tests/TESTS.md`. A site may serve the page that plays a game from a subfolder: only relative addresses in `software/web/`. The Rust
compiler writes the paths of the sources in the `.wasm`: compile with the scripts, which load `software/wasm-env.sh`, never
with `cargo` alone for a file to share. Publishing our games on the site: skill `console-release`.

Two traps met online on 2026-12-29, invisible on this computer:

- An ad blocker refuses files by their name: `fullscreen.js` kept every game on "loading". Avoid names that look like advertising (`ads`, `popup`, `banner.js`,
  `tracker`, `fullscreen`), and try the page in the browser of the user, with its extensions, before saying that it works.
- Browsers keep files for ten minutes and mix two versions: a site must keep the files of each version in their own folder.

## Show it to the user

```bash
node software/tests/server.mjs
```

Run it in the background; it serves the files of the disk, so reloading the page is enough after compiling. Addresses:
`http://localhost:8640/?cart=shooter`, `http://localhost:8640/?cart=planes`, `http://localhost:8640/?cart=voxel-ts`,
`http://localhost:8640/?cart=room`. A new route in `server.mjs` requires a restart. To measure in their browser, add
`&frames=600&inputs=planes.inputs`: the page then shows the time per frame.

Start every test browser with `--mute-audio`: even headless, it plays on the speakers of the user.
A test that starts the `fablecart` command gives it its own `HOME` and `SDL_VIDEO_DRIVER=dummy SDL_AUDIO_DRIVER=dummy`, and a limit of time: on 2026-12-31, a mistake in `command.mjs` opened a real window on the
screen of the user for ten minutes, and wrote in their list of games.
A headless browser with `--virtual-time-budget` makes the page announce a timeout that does not exist: take pictures in real time.

## "the cartridge did not return" in the test of the points

`a_loop_that_never_ends_is_stopped_by_its_work` needs ten seconds of work of the console in less than ten real seconds. On a computer busy with something else it fails
(met on 2026-12-30, load of 10). Run `cargo test -p native --test points` in `software/` again when the computer is quiet, before looking for a mistake.

## A game already published plays differently

`software/tests/published.mjs` plays the files of `software/tests/published/`, exactly as they are on the site, and compares them with `fingerprints.json`: pictures and sounds, then costs, one fingerprint for
250 frames. The mistake is in the console: correct it there. Never build these games again, and never remove a fingerprint to make the check pass: after the contract is frozen (step G3 of the plan), this is the
promise made to the players. To see the first frame that differs, play the same buttons with the last published console and with yours: `--picture-hashes` leaves the sound out of it.

The same game made again with a newer console is one more file, `NAME-VERSION.wasm`, with one play only: the old one stays. A new game: copy its published `.wasm` there, and the buttons of its tests as `NAME@TRIAL.inputs`, then `published.mjs --add`, which writes the missing fingerprints alone.

## Write a test in JavaScript

`finish` ends the program in a `finally`: without `catch (error) { broken(error); }` before it, a test that breaks is a success. Six were in this case until 2027-01-01.

## A mistake written on purpose is not seen

`cargo` compiles a source again when its date is later than the last build. In WSL the clock sometimes goes back by more than a second (`journalctl | grep "Time jumped"`): a file that has just changed then
looks old. Met on 2027-01-01 in `command.mjs`, which now dates its files one minute ahead. Do the same in a test that changes a source in Rust and builds at once.

## The archives and the installation

`tools/trial.py` tries them on Linux, Windows and Mac: skill `console-release`.
