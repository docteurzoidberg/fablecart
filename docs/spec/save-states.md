**English** · [Français](save-states.fr.md)

# Save states

A state freezes the whole console, to go back in time and replay. Not to be confused with the player save
([memory.md](memory.md)).

Code: `software/core/src/state.rs`.

| Item | Value | State |
|---|---|---|
| Content | WebAssembly memory and variables of the game and of each library, images, loaded picture files, planes, palette, player save, language, buttons and what the players hold, frame number, work owed and turns left to wait, randomness | ✓ |
| Sound | loaded sounds and songs, samples, voices, position of the music, echo | ✓ |
| Exactness | replaying the same buttons gives the same pictures and the same sound again | ✓ |
| Exchange | a state goes from the browser to the console without a window, and back | ✓ |
| For the player | four places and one written when they leave, in the [window](window.md#menu-during-a-game); a page does not keep any | ✓ |
| Validity | the exact cartridge that created it: changing the game invalidates its states | ✓ |
| Size | 0.5 to 1.2 MB for our published games, 240 KB for a small one in Rust; empty pages are not written | ✓ |
| Time on a PC | saving 0.6 to 7 ms, restoring 0.7 to 5 ms | ✓ |

## File format

Little-endian integers. Signature `FCS5`, hash of the cartridge, then the console and the number of modules. For each module,
libraries first: its variables (64 bits each) and its memory. Console and memories are cut into pages of 4 KB, and only the pages
that are not empty are written, with their number. A damaged file, or one from another cartridge, is refused.

## Contract functions

None: the game does not know that it is being frozen.
