**English** · [Français](cartridge.fr.md)

# Cartridge

A game is **a single `.wasm` file**: the program and its files.

| Item | Value | State |
|---|---|---|
| Format | standard WebAssembly module | ✓ |
| Embedded files | one custom section per file, named `res:PATH` | ✓ |
| Files added by `fablecart build` | the `.ts` scripts, and every `.txt` and `.wav` of the folder of the game | ✓ |
| Pictures | the files that `sprites.txt` names, in every language; PNG files already converted, see [pictures.md](pictures.md) | ✓ |
| Size | 8 MB at most (8,388,608 bytes) for the file to publish: `fablecart build` refuses more | ✓ |
| Must export | `init`, `update` and `memory` | ✓ |
| Can import | the functions of the module `console_v0` and those of its libraries | ✓ |
| Shared libraries | one custom section per library, named `lib:NAME`, see [languages.md](languages.md) | ✓ |
| Card of the game | `cart.txt`, see below | ✓ |
| Version | the one of the console that made it, `res:*console`: told when another version cannot play the cartridge | ✓ |

A cartridge tells nothing about the computer that compiled it: the `fablecart` command removes the paths of the sources (✓).

Order of magnitude: a TypeScript game weighs about 1.1 MB, almost all of it being the QuickJS engine, compiled for speed rather than for size (decision of 2026-12-30:
330 KB more, 15 percent less work in each frame).

## The card of the game

`game/cart.txt`, one `key=value` per line:

| Key | Value | State |
|---|---|---|
| `id` | random, given by `fablecart new`, or by `fablecart build` when it is missing; the save of the player belongs to it | ✓ |
| `title`, `author` | shown by the page | ✓ |
| `description.fr`, `description.en`… | one short sentence for each language, 160 characters at most: what the player does; for sites, shared links and menus. A reader gets their language, or the first line written: the one of the author. No language is the usual one. `description` alone, without a language, is still read | ✓ |
| `languages` | those of the texts of the game, such as `fr,en`; the first one for a player who reads none of them. Title and cover are the same in all of them. See [languages.md](languages.md) | ✓ |
| `players` | 1 to 4, for the gamepads | ✓ |
| `fps` | frames per second: `60`, the usual value, or `30`, with twice the work in each one, see [cpu.md](cpu.md) | ✓ |
| `mouse` | `yes` when the game reads the mouse, `no` otherwise and when it is missing | ✓ |
| `debug` | `yes` while the author looks for a mistake: the messages of `log` are written. `no` otherwise and when it is missing: nothing of them leaves the console | ✓ |
| `icon` | an image of the game, `SHEET`, `SHEET:NUMBER` or `SHEET.NAME`, or a PNG file of 256×256 at most | ✓ |
| `cover` | a PNG file of 320×240, for the page of the game; made on request, never by itself | ✓ |
| `source` | `hidden`, the usual value, or `open`: see below | ✓ |
| `category` | `game`, the usual value, or `demo` for what shows an ability of the console; to sort the games of a site. Another value is refused by `fablecart build`, and counts as `game` for a player | ✓ |

`fablecart build` refuses an unknown key. A console that plays a cartridge ignores it: a later version may have written it.

The number of the version tells whether a cartridge made by a later console may work. The last number, as in 0.2.1, changes nothing for the games, neither a function of `console_v0`, nor a format, nor what they show; something new or corrected changes the middle one: 0.2.0 added the names of the buttons and the languages, 0.3.0 removed two old functions and counts the work of files and saves. See [contract.md](contract.md). One more key in `cart.txt` is not that: older consoles ignore it.

Both pictures are written again when they are packed: what a drawing program says about its author does not get out.

## The file to publish

`fablecart build` makes `dist/TITLE.wasm`: it is the only file to send. Trials use another one, `out/game.wasm`, whose errors name their line.

| `source` | A TypeScript game holds | State |
|---|---|---|
| `hidden` | scripts compiled for its engine (QuickJS bytecode), without comments or line numbers | ✓ |
| `open` | its TypeScript, readable by anyone | ✓ |

In every published game, in both languages (✓):

- the comments of `sprites.txt`, of the drawings, of `sounds.txt` and of `cart.txt` are removed;
- `sprites.txt`, drawings, maps, models and converted PNG files are compressed (deflate, 64 MB at most once open): not readable at first sight. Sounds and `cart.txt` stay
  plain text, and `cart.txt` can be read by a site without the console.

All this makes a copy difficult, not impossible. A Rust game is always compiled.

Nothing in a cartridge proves that its author is who they say: that is the role of the site, where everyone publishes with their account.

## Checks when loading

The console checks each cartridge, and each of its libraries, before running them, and refuses, with a message, a module that (✓):

- asks for more than 16 MB of memory, libraries included;
- uses a refused WebAssembly feature (see [cpu.md](cpu.md));
- imports something else than functions, or a function that neither the console nor one of its libraries gives, or one of the console with other numbers;
- changes a table, drops a segment, or has a variable of a type that a state cannot keep;
- exports a reserved name, starting with `__state_global_`.

## Contract functions

| Function | Role |
|---|---|
| `resource_size(name, name_len)` | size of an embedded file, or -1 if it does not exist |
| `resource_read(name, name_len, ptr, len)` | copies its beginning into the memory of the game; returns the number of bytes, or -1 |
