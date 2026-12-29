**English** · [Français](languages.fr.md)

# Languages and libraries

## Languages of the games

| Language | Execution | State |
|---|---|---|
| TypeScript, JavaScript | types checked then erased, code run by QuickJS embedded in the cartridge | ✓ |
| Rust | compiled to WebAssembly | ✓ |
| C, C++ | compiled to WebAssembly | ◐ step P9 |
| Lua, Python | embedded interpreter: Lua, MicroPython | ◐ step P9 |
| Kotlin, Java | ruled out | decision of 2026-12-28 |

### TypeScript

| Item | Value | State |
|---|---|---|
| Files | `game/src/main.ts`, which exports `init` and `update`, and those it imports with their extension | ✓ |
| Functions | module `cart-sdk`, described in `prototypes/p3-typescript/sdk/cart-sdk.d.ts` | ✓ |
| Memory | 12 MB for the game, 512 KB of stack | ✓ |
| Refused syntax | the one that produces code: `enum`, `namespace` | ✓ |
| Absent | DOM, `fetch`, timers, npm packages | ✓ |
| Clock and randomness of JavaScript | replaced by those of the console, so they can be replayed | ✓ |
| Errors | file, line and column of the `.ts`, when checking and when running | ✓ |

## Shared libraries

A library is a WebAssembly module copied into the cartridge. The same file serves every language, and a new version changes no
old game.

| Item | Value | State |
|---|---|---|
| Memory | its own, separate from that of the game | ✓ |
| Functions | numbers only (32-bit integers, 32 and 64-bit floats), one result at most | ✓ |
| Data | exchanged through the images of the console, never by address | ✓ |
| Drawing | in the picture plane chosen by `draw_to` | ✓ |
| Access | the functions of the console, but not another library | ✓ |
| From Rust, C, C++ | imported directly, under its name | ✓ Rust |
| From TypeScript | `import { draw } from "voxel"`, types checked | ✓ |
| Copy into the cartridge | automatic, if the game imports it | ✓ |
| Delivery | `NAME.wasm`, and `NAME.d.ts` which is also its documentation | ✓ |

| Library | Role | Size | State |
|---|---|---|---|
| `voxel` | landscape to fly over, from a 256×256 height map: smooth ground, or cubes of 2 to 16 cells (`blocks`); no caves or overhangs. Objects made of cubes (`drawModel`, `drawCube`), turned in every direction, hidden by the ground and by each other | 41 KB | ✓ trial |
| 3D | triangles | | ◐ |

The functions of `voxel` are described in `prototypes/p6-voxel/library/voxel.d.ts`.

## Contract functions

A script cannot import a library itself, because its engine is compiled beforehand. It calls it through these functions, which
the assembly tool hides behind the real names.

| Function | Role |
|---|---|
| `library_function(name, name_len)` | number of a function, `"voxel.draw"` for example, or -1 |
| `library_call(function, args, count)` | calls it with 64-bit numbers, and returns its result |
