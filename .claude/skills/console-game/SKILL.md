---
name: console-game
description: Write, try or fix a game or a demo inside the repository of the Fablecart fantasy console — which guide to read, where complete games, demos and small games of the tests go, how to try them and add them to the checks. Load it as soon as the user asks for a game, a demo, a level, a graphic effect or a trial that runs on the console, even if no language is named.
---

# Write a game in this repository

**First read the guide that the agents of the players receive, whole:** `software/command/templates/common/AGENTS.md`, then `guide.md` of the language, in
`software/command/templates/typescript/` or `software/command/templates/rust/`. It explains the machine, the files, the commands, the pictures, the sounds, the load and the traps. Nothing of
it is repeated here. Every function is in `software/languages/typescript/sdk/cart-sdk.d.ts`, or in `software/languages/rust/src/lib.rs`.

**When something is missing there, wrong or surprising, correct that guide**, not this skill. Better still, have the console report the mistake.

## Where it goes

| What | Where | Tried by |
|---|---|---|
| A game for the user, outside of the repository | `software/target/release/fablecart new FOLDER --language typescript` (or `rust`) | its own `AGENTS.md` |
| A complete game that is kept | `games/`, one folder as a player would have it | `games/build.sh --test` |
| A demo of one ability | `demos/`, same form | `demos/build.sh --test` |
| A small game that proves a function | `software/tests/carts/` | `tools/check.sh` |

`sdk/`, `out/` and `dist/` are made by the scripts, never committed. A new one is also added to `EXAMPLES` in `tools/build_studio.py`. Publishing it on the site: skill `console-release`.

## What to look at

- `games/lantern-keep`, `games/small-time` (TypeScript), `games/voxel-strike` (Rust, with models made of cubes).
- `demos/`: `rock-shooter` (the simplest code), `airship` (planes), `living-colors` (palettes), `swarm` (sprites), `sound-room` (sounds), `voxel-flight` (landscape),
  `benchmark` (every function, then the speed).
- `software/tests/carts/pictures`: every kind of line of `sprites.txt`, in both languages. `software/tests/carts/duel`: two players and a save.
- Sprites on a plane shown with `floor`: `seenFrom` in `demos/airship/game/src/ship.ts`, and the formula of `docs/spec/video.md`.

## A small game of the tests

A folder of `software/tests/carts/` with a `main.ts` that exports `init` and `update`, and its `sounds.txt` if it has sounds; or with a `game/` folder, like the one of a player, when it needs `cart.txt`
or `sprites.txt`.

1. Write its buttons in a file: `20-60 right+a`, one rule per line. Models: `software/tests/inputs/`.
2. `tools/try_game.sh FOLDER OUTPUT INPUTS FRAME…` checks the types, plays, and writes one PNG per frame. **Look at them.** With a `game/` folder, `FOLDER` is this one.
3. To keep it, add it to `software/tests/build.sh`, then to `software/tests/typescript.mjs`, or `compare.mjs` in Rust: same pictures and sound in both hosts, and complete states.

## Make a game lighter without changing it

The guide says where to look. To find which function is heavy, do its work twice in a copy of the game: the difference is its cost. Turning it off changes the game, and the numbers with it.
Then compare `fablecart run FILE.wasm … --hashes FILE` before and after: a lighter game must play the same.
