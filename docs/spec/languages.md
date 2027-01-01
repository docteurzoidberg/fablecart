**English** · [Français](languages.fr.md)

# Languages and libraries

## Languages of the games

| Language | Execution | State |
|---|---|---|
| TypeScript, JavaScript | types checked then erased, code run by QuickJS embedded in the cartridge | ✓ |
| Rust | compiled to WebAssembly | ✓ |
| C, C++ | compiled to WebAssembly | ◐ before 1.0.0 |
| Lua, Python | embedded interpreter: Lua, MicroPython | ◐ before 1.0.0 |
| Kotlin, Java | ruled out | decision of 2026-12-28 |

### What to install

TypeScript is the recommended language: nothing to install besides the console.

| Language | Needed to write a game | State |
|---|---|---|
| TypeScript, JavaScript | nothing: the engine is compiled beforehand, the type checker comes with the console; no Node | ✓ |
| Rust | `rustup` and the target `wasm32-unknown-unknown`; no `emsdk`, no C compiler. `fablecart new` and `build` say what is missing | ✓ |
| Rust, without installing it | a Docker image, as small as possible | ◐ later |
| C, C++ | `wasi-sdk` or `emsdk` | ◐ before 1.0.0 |
| Lua, Python | nothing: embedded interpreter | ◐ before 1.0.0 |

The console is downloaded ready to use for Linux and Windows on x86-64 and ARM 64 bits, and for Mac with an Apple or an Intel processor (✓, see [agent-tools.md](agent-tools.md)).

### TypeScript

| Item | Value | State |
|---|---|---|
| Files | `game/src/main.ts`, which exports `init` and `update`, and those it imports with their extension | ✓ |
| Functions | module `cart-sdk`, described in `cart-sdk.d.ts`, in the folder `sdk/` of the game | ✓ |
| Memory | 12 MB for the game; calls inside each other have a limit, see [cpu.md](cpu.md) | ✓ |
| Refused syntax | the one that produces code: `enum`, `namespace` | ✓ |
| Absent | DOM, `fetch`, timers, npm packages | ✓ |
| Clock and randomness of JavaScript | replaced by those of the console, so they can be replayed | ✓ |
| Errors | file, line and column of the `.ts`, when checking and when running | ✓ |

## Language of the player

A game can have its texts in several languages. The console chooses, the game asks for the answer: it never asks the player.

| Item | Value | State |
|---|---|---|
| Languages of a game | the line `languages=` of [cart.txt](cartridge.md); the texts themselves are in the code | ✓ |
| Languages of the player | those of the computer or of the browser, in their order, or the one chosen once for every game in OPTIONS of the window | ✓ |
| Choice | the first language of the player that the game has, `fr-CA` also finds `fr`; otherwise the first one of the game | ✓ |
| When | at the start of the game, for as long as it lasts; a state keeps the one it had | ✓ |
| Letters | those of western Europe | ✓ |
| Trials of the agents | the first language of the game, or `--language`, see [agent-tools.md](agent-tools.md) | ✓ |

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
| Functions for scripts | an optional `NAME.js` adds functions that take names or options, over those that take numbers | ✓ |
| Delivery | `NAME.wasm`, `NAME.d.ts` which is also its documentation, and `NAME.js` if it has one | ✓ |

| Library | Role | Size | State |
|---|---|---|---|
| `voxel` | landscape to fly over, from a 256×256 height map: smooth ground, or cubes of 2 to 16 cells (`blocks`), plain or with textures; no caves or overhangs. Objects made of cubes, turned in every direction, hidden by the ground and by each other: the `model` lines of the picture files (`drawModel`), what the game computes or breaks (`drawModelImage`), single cubes (`drawCube`) | 43 KB | ✓ trial |
| 3D | triangles | | ◐ |

The functions of `voxel` are described in `voxel.d.ts`, in the folder `sdk/` of the game.

Code: `software/libraries/voxel`.

## Contract functions

| Function | Role |
|---|---|
| `language(text, text_len)` | writes the language chosen by the console, one of `languages=`, and returns its length; 0 for a game without this line |

A script cannot import a library itself, because its engine is compiled beforehand. It calls it through these functions, which
the assembly tool hides behind the real names.

| Function | Role |
|---|---|
| `library_function(name, name_len)` | number of a function, `"voxel.draw"` for example, or -1 |
| `library_call(function, args, count)` | calls it with 64-bit numbers, and returns its result |
