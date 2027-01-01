---
name: console-contract
description: Add, change or remove a function of the contract between the games and the Fablecart fantasy console (module console_v0), a limit or a state of the console — list of the files to touch in both hosts, the Rust SDK and the TypeScript engine, rules for determinism and save states. Load it before changing the core (software/core), the native and web hosts, the Rust SDK (software/languages/rust) or runtime.c, therefore for any new capability (sound, planes, sprites, gamepads, player saves, libraries).
---

# Change the contract of the console

A new function is something that games can use: the next version is then 0.x.0, and not 0.1.x (skill `console-release`). Tell the user before starting.

**What is frozen** is in `docs/spec/contract.md`: from the first public version, a game keeps for ever what the console that made it gave: functions, pictures, sounds, costs, limits. Read it before
anything that a game can see. A wanted difference is a new function, or a correction that only the games made from the new series receive (`MADE_WITH` in `card.rs`; the first one has to build this choice), with the agreement of the user; `software/tests/published.mjs` fails on any other. Its list of functions is compared with the code by `tools/check_spec.py`: add yours in both languages.

A function lives in eight places. Forgetting one gives a console that works in one host and not in the other.

| Order | File | To do |
|---|---|---|
| 1 | `software/core/src/lib.rs` (or `planes.rs`…) | the behavior, with its test |
| 2 | `software/core/src/web.rs` | export to the page; numbers only: one line of the macro |
| 3 | `software/web/console.js` | numbers only: a name in `DIRECT`; block of memory: a function with `push` |
| 4 | `software/native/src/machine.rs` | `func_wrap`; a block of memory goes through `block` |
| 5 | `software/languages/rust/src/lib.rs` | declaration, and a Rust wrapper if it takes a pointer |
| 6 | `software/languages/typescript/engine/runtime.c` | `ABI(…)`, `JS(…)`, then the `SDK` table |
| 7 | `software/languages/typescript/sdk/cart-sdk.d.ts` | declaration and comment: this is the documentation that the agent reads |
| 8 | `software/core/src/contract.rs` | name and types: a cartridge that imports anything else is refused before it starts. `cargo test -p native --test points` and `tools/check_spec.py` compare this list with the host |

The comments of `software/languages/rust/src/lib.rs` are the documentation of the agent in Rust: same care. If the function changes the way of
working, correct `software/command/templates/common/AGENTS.md` too. A call without a visible effect is reported by
`Console::warn`, once: nothing helps an agent more.

Then the sheet of `docs/spec/`, in both languages and in the same commit: `tools/check_spec.py` refuses a function that is
missing, in excess, or with another number of arguments. The agent of a player reads this sheet too, in `sdk/docs/`: write it for them, and keep the places of our code in the "Code: " paragraphs. A new constant is added to its `CONSTANTS` list.

In the page, the functions that take a block are in `abiFor`: each module reads and writes its own memory. The same function
therefore serves the game and its libraries.

The files of a game (`sprites.txt`, `cart.txt`, scripted inputs) are read by the core only: the builder and the `fablecart` command call the same
parser, so that a mistake has one message. After a change of the core, compile **both** hosts again, or an old one runs without telling.

A function that takes longer than a few nanoseconds counts its work in the core: `self.count(Kind::…, points)`, with its cost in
`software/core/src/work.rs`. The cost only depends on what the game asks for (pixels drawn, bytes read), never on a time. Give it a trial in
`tools/speed` to measure it on a small computer.

## The hosts and the turns

A host calls the game for one frame, then passes `waiting()` turns with `wait` (sound only) before the next one: a loop that forgets them plays a
heavy game too fast. A picture is only built by `draw_picture`: call it before reading the screen, the hash or a state. A new key of `cart.txt` that the
core reads must be set in both `insert_cartridge` and `Console::from_bytes`. Checks: the cartridge `software/tests/carts/heavy`, played by `software/tests/compare.mjs`.

## Write a library

Model: `software/libraries/voxel`. Functions with numbers only, exported in camelCase as in the `.d.ts`. Data goes through the
images of the console (`read_image`, `draw_pixels`). No allocation, not even `format!`: its memory only grows if it
declares a maximum, and the game stops without a clear message. Tables start
at zero, otherwise they make the file bigger. Prove that it serves two languages by comparing their hashes, as `software/tests/libraries.mjs`
does.

A function that takes a name or options for scripts goes in `NAME.js`, beside `NAME.d.ts`, over the one that takes numbers; for Rust, in
`software/libraries/voxel/rust/voxel.rs`, which `fablecart new` copies.

## Rules

- **Same result everywhere.** No mathematical function of the system: `libm` for sine and cosine. No time, and no randomness
  other than `random`. Compute with integers when possible.
- **Every state lives in `Console::to_bytes` and `from_bytes`.** Otherwise, going back changes the game. `from_bytes` reads a
  file that may be damaged: it returns `None`, and never panics.
- **An absurd argument does nothing** (core, which must never panic) **or gives a clear error** (SDK). Try `i32::MIN`,
  `i32::MAX`, NaN and infinity. The agent that writes a game corrects itself thanks to the message: name the wrong argument and
  the accepted values.
- **A few bytes must never make millions.** What a file describes is counted in `Source` (`sprites_text.rs`) before it takes any memory, what a game writes in `write_log`. The core has 256 MB in a page
  (`software/core/build.rs`), and no limit in a program: a new thing that a game can keep needs its own. Trial: the cartridge `software/tests/carts/greedy`.
- **The depth of calls** must stop a TypeScript game by its engine (`STACK_LIMIT` in `runtime.c`), at the same call in every host: below what Chromium and the native host accept. Measured on
  2027-01-01: 777 calls in the three, where 512 KB gave 500 to 1557.
- **A counter that never stops ends up overflowing** (a sound held for an hour): take the remainder before multiplying, and
  bound what `read` accepts. Reset what is finished, otherwise reading a state back refuses it.
- **A function that can fail for several reasons** returns -1 and leaves its message in `last_error`: the SDK throws it with the
  line of the game.
- **An angle is in degrees, clockwise.** For a plane it is the angle of the camera, for a sprite the angle of the image.
- What the players can see (name, limit, behavior) is the choice of the user: propose, with a recommendation.

## Finish

`software/languages/typescript/build-engine.sh` (it makes the engine of the games and the compiler that hides their source: always both), then the checks of the skill `console-check`. Have a game played by `software/tests/typescript.mjs` or `compare.mjs` use the function: this is
what proves that both hosts agree and that states are complete. Call it too in a page of `demos/benchmark/game/src/pages.ts`, which holds every function: `demos/check.mjs`
fails otherwise.

After a change of a cost or of the limit of a frame, `tools/speed/build.sh` fills the scenes of the benchmark again.
