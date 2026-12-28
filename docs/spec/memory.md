**English** · [Français](memory.fr.md)

# Memories

| Memory | Size | Content | State |
|---|---|---|---|
| Game | 16 MB at most, in pages of 64 KB, libraries included | variables, stack and heap of the game, engine of the language | ✓ |
| Video | 4 MB | images, planes, palette | ◐ not enforced |
| Sound | 2 MB | samples | ✓ |
| Player save | 64 KB | progress, scores, kept between two games | ◐ nothing built |

- The memory of the game can grow up to 16 MB, never shrink. Beyond that, growing fails (✓).
- The game does not see the video and sound memories: it copies data into them with the functions of the contract, 128 KB at most
  per call, or 8 MB for a sound file (✓).
- Each library has its own memory, taken from these 16 MB. It does not exceed the maximum that the library declares, and the game
  receives the rest (✓).
- A TypeScript game has 12 MB out of the 16: the rest is used by the engine (✓).

Going back in time is something else: see [save-states.md](save-states.md).

## Contract functions

None. The player save will need two or three.
