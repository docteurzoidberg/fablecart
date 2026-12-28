**English** · [Français](cartridge.fr.md)

# Cartridge

A game is **a single `.wasm` file**: the program and its files (study, D2).

| Item | Value | State |
|---|---|---|
| Format | standard WebAssembly module | ✓ |
| Embedded files | one custom section per file, named `res:PATH` | ✓ |
| Files added by `cart build` | the `.ts` scripts, and every `.txt` and `.wav` of the folder of the game | ✓ |
| Size | 8 MB at most | ◐ not enforced |
| Must export | `init`, `update` and `memory` | ✓ |
| Can import | the functions of the module `console_v0` and those of its libraries | ✓ |
| Shared libraries | one custom section per library, named `lib:NAME`, see [languages.md](languages.md) | ✓ |
| Title, author, icon | in the cartridge | ○ |

A cartridge tells nothing about the computer that compiled it: the `console` command removes the paths of the sources (✓).

Order of magnitude: a TypeScript game weighs about 730 KB, almost all of it being the QuickJS engine.

## Checks when loading

The console checks each cartridge, and each of its libraries, before running them, and refuses, with a message, a module that (✓):

- asks for more than 16 MB of memory, libraries included;
- uses a refused WebAssembly feature (see [cpu.md](cpu.md));
- imports something else than functions, or a function unknown to the console;
- changes a table, drops a segment, or has a variable of a type that a state cannot keep;
- exports a reserved name, starting with `__state_global_`.

## Contract functions

| Function | Role |
|---|---|
| `resource_size(name, name_len)` | size of an embedded file, or -1 if it does not exist |
| `resource_read(name, name_len, ptr, len)` | copies its beginning into the memory of the game; returns the number of bytes, or -1 |
