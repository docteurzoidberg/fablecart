**English** · [Français](memory.fr.md)

# Memories

| Memory | Size | Content | State |
|---|---|---|---|
| Game | 16 MB at most, in pages of 64 KB, libraries included | variables, stack and heap of the game, engine of the language | ✓ |
| Video | 4 MB | images, fonts and models | ✓ |
| Sound | 2 MB | samples | ✓ |
| Player save | 64 KB | progress, scores, kept between two games | ✓ |

- The memory of the game can grow up to 16 MB, never shrink. Beyond that, growing fails (✓).
- The game does not see the video and sound memories: it copies data into them with the functions of the contract, 128 KB at most
  per call, or 8 MB for a sound file (✓).
- Each library has its own memory, taken from these 16 MB. It does not exceed the maximum that the library declares, and the game
  receives the rest (✓).
- A TypeScript game has 12 MB out of the 16: the rest is used by the engine (✓).
- What [sprites.txt](pictures.md) describes has its own limits, and so does what a game writes with [log](cpu.md): a small file never fills the computer of the player (✓).

In a page, the console itself takes 256 MB at most, files of the game and states included: 20 MB at most for our games (✓).

Code: this maximum is in `software/core/build.rs`, with its measures.

## Player save

One block, which each `save` replaces. A TypeScript game gives a value, kept as JSON; a Rust game gives a text.

- In the browser, it stays on the device of the player, under the `id` of [cart.txt](cartridge.md): a new version of the game finds it
  again (✓).
- In the window, it is a file kept with the console, in `data/` (see [agent-tools.md](agent-tools.md)): it is not the one of the browser (✓).
- Without a window, a game starts with no save, or with a chosen file; a recording holds the save that the player had (✓).
- It is part of the save states (✓).

Going back in time is something else: see [save-states.md](save-states.md).

## Contract functions

| Function | Role |
|---|---|
| `save(ptr, len)` | keeps a block for the player; -1 when it is too long |
| `load(ptr, len)` | copies its beginning; returns its size, or -1 when there is none |
