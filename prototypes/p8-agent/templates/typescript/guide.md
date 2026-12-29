## This game is in TypeScript

- `game/src/main.ts` exports `init()`, called once, and `update()`, called 60 times per second. Add other `.ts` files next to it and import them
  with their extension: `import { x } from "./world.ts"`.
- `sdk/cart-sdk.d.ts` describes every function of the console: read it first. `import { sprite } from "cart-sdk"`.
- Pictures: `loadSprites("sprites.txt")`, `usePalette("day")`, `showMap(1, "hall")`, then
  `sprite("hero.walk", x, y, { origin: "bottom", colors: "blue" })`. `getTile` gives the number of an image, to compare with
  `image("castle.stone")`. `for (const { column, row } of mapCells("hall", "L"))` finds what was drawn with an L.
- `button("a", 2)` is the button of player 2. `save({ best: 12 })` keeps any value that JSON can write, `load<{ best: number }>()` gives it back.
- Sounds: `loadSounds("sounds.txt")`. WAV files of `game/` are packed too.
- Only the language itself: no DOM, no timers, no npm. `enum`, `namespace` and constructor parameters with `private` are refused; types
  are checked with `strict`.
- `sdk/voxel.d.ts` is an optional library for landscapes seen from above ground, and for objects made of cubes that stand in them (ships,
  trees, explosions): `import { draw, drawModel } from "voxel"` is enough to have it.

