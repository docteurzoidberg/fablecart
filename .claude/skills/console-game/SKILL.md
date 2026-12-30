---
name: console-game
description: Write, try or fix a game or a demo for the Fablecart fantasy console, in TypeScript (or Rust) — structure, loop of writing, checking, playing without a window, looking and replaying, and known traps. Load it as soon as the user asks for a game, a demo, a level, a graphic effect or a trial that runs on the console, even if no language is named.
---

# Write a game for the console

The documentation of the players' agents is `prototypes/p8-agent/templates/common/AGENTS.md`, with one guide per language beside
it. **When a game runs into something missing or surprising, correct that guide first**, or better, have the console report the
mistake.

For a game outside of the repository: `prototypes/p8-agent/tool/target/release/fablecart new FOLDER --language typescript` (or
`rust`), then follow its `AGENTS.md`. What follows is about the demos kept in `prototypes/`. Three complete games
to look at: `games/lantern-keep`, `games/small-time` (TypeScript), `games/voxel-strike` (Rust, with models made of cubes).
One demo per ability in `demos/`: `rock-shooter` (the simplest code), `airship` (planes), `living-colors` (palettes), `swarm` (sprites),
`sound-room` (sounds), `voxel-flight` (landscape), `benchmark` (every function, then the speed). `demos/build.sh --test` compiles them and plays their tests.

## Before writing

Read `prototypes/p3-typescript/sdk/cart-sdk.d.ts`: every function is there, in one page. Details and limits are in
`docs/spec/video.md`. Examples: `game/shooter` (small complete game), `game/planes` (planes, rotation, floor, tiles).

## Structure

A game made with the command has `game/cart.txt`, `sprites.txt`, `sounds.txt`, `assets/sheets/`, `assets/maps/` and `src/main.ts` (or `lib.rs`). Small demos of the console
have their `main.ts` directly in their folder: both work with `cart.sh`. A folder in `prototypes/p3-typescript/game/`, with a `main.ts` that exports `init` and `update`:

```ts
import { WINDOW, button, clear, drawTo, loadImage, sprite, text } from "cart-sdk";

let x = 150;

export function init(): void {
  loadImage(0, [".33.", "3333", "3333", ".33."]);
}

export function update(): void {
  if (button("right")) x += 2;
  clear(1);
  sprite(0, x, 118, { zoom: 2 });
  drawTo(WINDOW);
  clear(0);
  text("HELLO", 4, 4, 255);
}
```

`update` runs 60 times per second: it moves the game forward, then draws. Local imports carry their extension (`"./art.ts"`).

## Pictures

`sprites.txt` in the folder of the game, loaded by `loadSprites`: sheets, animations, fonts, palettes, color lists, maps and models made of cubes. The format is in
`docs/spec/pictures.md`; models: `prototypes/p8-agent/pictures` (everything, in both languages) and `prototypes/p8-agent/duel` (two players and a
save). `loadImage` stays for images computed by the game. Do not cut sheets or play animations by hand.

## Libraries

`import { draw } from "voxel"` is enough: the tool adds the library to the cartridge. It is described in
`prototypes/p6-voxel/library/voxel.d.ts`, `prototypes/p6-voxel/objects` shows models of `sprites.txt`, `demos/voxel-flight` textures on the ground, and `prototypes/p6-voxel/game` shows the usual layout: still sky on plane 0, landscape on
plane 1, sprites placed by `project`. Compile with `prototypes/p6-voxel/build.sh`, which passes `--libraries`;
`tools/try_game.sh` passes it too.

## Sounds and music

A `sounds.txt` file in the folder of the game, loaded by `loadSounds("sounds.txt")` in `init`, then `playMusic("theme")` and
`playSound("coin")`. The format is described in `cart-sdk.d.ts`; models: `prototypes/p3-typescript/game/shooter/sounds.txt` and
`prototypes/p7-sound/game/sounds.txt`. An agent cannot hear: play with `headless … --sound-report FILE`, then read the `WARNING`
lines and check that every expected sound appears at the right frame.

- A music volume between 25 and 70 leaves room for the effects. Aim at a peak level of 40 to 80%.
- A sound with `length=hold` lasts until `stopSound`: keep its number.
- `playSound` at every frame for an engine or the wind uses up the voices: one sound, then `tuneSound`.
- A song that loops has tracks whose length divides the longest one. The `|` bars have every measure checked.

## Working loop

1. Write scripted inputs that go through the game (`20-60 right+a`, one rule per line, frame numbers).
2. `tools/try_game.sh FOLDER OUTPUT INPUTS FRAME…` checks the types, plays, and captures the requested frames.
3. **Look at the PNG files**: that is where colors, overlaps and cut texts show.
4. For a bug, `log(...)` writes to the output, and the same game replays identically.
5. A game that is kept is added to `tests/check.mjs` (hashes and save states).

## Traps

- **Color 0 is transparent**, in images and in planes. For an opaque black, take another entry of the palette and set it to
  black.
- **A sprite lasts one frame**, a plane keeps its content. So `clear(0)` on `WINDOW` before writing the score again, but no need
  to redraw a still sky.
- At the start, only plane 0 and `WINDOW` are pictures: `clear`, `rect` and `text` do nothing on the others.
- `planeTiles`, `planeBitmap` and `planeOff` also reset the scrolling and the rotation of the plane.
- A map repeats forever, but `getTile` returns -1 outside: bring the position back into the map yourself.
- The font has capitals, small letters and western European accents, 4 pixels per character: 80 per line. Accents go 2 pixels
  above `y`, so text at `y = 0` loses them.
- Rotation and floor: the angle of a plane is the angle of the camera. A sprite lying on the map therefore takes the opposite.
- Sprites on a floor: `seenFrom` in `game/planes/world.ts` and the formula of `docs/spec/video.md`.
- No DOM, `fetch`, timer or npm package. `enum` and `namespace` are refused.
- Compute images in `init`, not at every `update`. `load` in the report of `fablecart run` tells how heavy each frame is for a
  small computer, and what costs the most: stay under 100 percent. To find which function is heavy, do it twice in a copy of the game: the difference is its
  cost. Turning it off changes the game, and the numbers with it. After such a change, compare `headless … --hashes` before and after: a lighter game must
  play the same (`games/small-time` and `games/voxel-strike`, 2026-12-30).
