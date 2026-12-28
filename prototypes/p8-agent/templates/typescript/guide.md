## This game is in TypeScript

- `game/main.ts` exports `init()`, called once, and `update()`, called 60 times per second. Add other `.ts` files next to it and import them
  with their extension: `import { x } from "./world.ts"`.
- `sdk/cart-sdk.d.ts` describes every function of the console: read it first. `import { sprite } from "cart-sdk"`.
- Sounds are in `game/sounds.txt`. WAV files next to it are packed too.
- Only the language itself: no DOM, no timers, no npm. `enum`, `namespace` and constructor parameters with `private` are refused; types
  are checked with `strict`.
- `sdk/voxel.d.ts` is an optional library for landscapes seen from above ground, and for objects made of cubes that stand in them (ships,
  trees, explosions): `import { draw, drawModel } from "voxel"` is enough to have it.

