## This game is in TypeScript

- `game/src/main.ts` exports `init()`, called once, and `update()`, called 60 times per second (30 with `fps=30`). Add other `.ts` files next to it and import them
  with their extension: `import { x } from "./world.ts"`.
- `sdk/cart-sdk.d.ts` describes every function of the console: read it first, whole. `import { sprite } from "cart-sdk"`.
- Pictures: `loadSprites("sprites.txt")` first, in `init()` and not beside the constants, then `usePalette("day")`, `showMap(1, "hall")` and
  `sprite("hero.walk", x, y, { origin: "bottom", colors: "blue" })`. `getTile` gives the number of an image, to compare with
  `image("castle.stone")`. `for (const { column, row } of mapCells("hall", "L"))` finds what was drawn with an L.
- `text("PAUSE", 100, 90, -1, { font: "title", zoom: 2 })` writes with a font of the game, `color("navy")` is the number of a named color,
  `mixPalettes("day", "night", 0.5)` stops halfway.
- `button("a", 2)` is the button of player 2. `buttonName("a")` is what this player reads on it, `buttonName("a", 2)` for player 2, `buttonName("cross")` for
  the whole cross, and `language()` one of the `languages=` of `cart.txt`. `save({ best: 12 })` keeps any value that JSON can write, `load<{ best: number }>()` gives it back.
- `random(6)` is a random integer from 0 to 5. `Math.random()` takes its numbers from the same place.
- Sounds: `loadSounds("sounds.txt")`. WAV files of `game/` are packed too.
- Only the language itself: no DOM, no timers, no npm. `enum`, `namespace` and constructor parameters with `private` are refused; types
  are checked with `strict`.
- `sdk/voxel.d.ts` is an optional library for landscapes seen from above ground, and for objects made of cubes that stand in them (ships,
  trees, explosions): `import { draw, drawModel } from "voxel"` is enough to have it.
  `drawModel("ship", x, y, z, { size: 2, angle: 90 })` shows a `model` of `sprites.txt`.

