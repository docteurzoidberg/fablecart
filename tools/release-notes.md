Early version: the console still changes, and a game made today may need to be built again with a later one.

**New in 0.3.0**

- **What a game can count on is written**: see [version 0 of the contract](https://github.com/docteurzoidberg/fablecart/blob/main/docs/spec/contract.md). From the first real version, a game keeps for ever what the console that made it gave. We
  already play the published games again before each version, and stop if one pixel, one sound or one cost has changed.
- **Each play is different.** The random numbers of the console no longer start from the same place; a recorded game keeps its own, and trials stay the same.
- A value that does not exist, such as a color 300, does nothing, and the author is told. It used to stand for another value.
- Files, saves and planes now count their real work; a sprite that is zoomed without being turned costs less.
- A game cannot fill the memory of the computer any more, neither with small files that describe millions of pictures nor with endless messages. A function that calls itself without end stops at the same place
  everywhere: in TypeScript, about 770 calls.
- The agent of a game finds every detail of the console in `sdk/docs/`.

**A game already published plays as before.** To work on it with this console, `fablecart renew`, then its tests. In Rust, `sprite_ex` becomes `sprite_with`; `sprite` is written the same, but a game built by an older
console that calls one of them must be built again.

On Mac and on Windows with an ARM processor, the window was only tried without a screen: [tell us](https://github.com/docteurzoidberg/fablecart/issues) what you see and hear.

The whole console, in one file per system. TypeScript needs nothing more, Rust needs its compiler.

| Your computer | File |
|---|---|
| Linux, PC or ARM 64 bits | `linux-x86_64`, `linux-aarch64` |
| Windows 10 and 11, PC or ARM 64 bits | `windows-x86_64`, `windows-aarch64` |
| Mac from macOS 13, Apple or Intel processor | `macos-aarch64`, `macos-x86_64` |

[How to install it](https://github.com/docteurzoidberg/fablecart/blob/main/docs/guide/install.md): two lines in a terminal, for you alone, without administrator rights. `fablecart uninstall` removes it.

These files were compiled by GitHub from this repository. With its command-line tool, you can check it:

```bash
gh attestation verify FILE --repo docteurzoidberg/fablecart
```
