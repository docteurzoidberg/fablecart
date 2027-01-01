Early version: the console still changes, and a game made today may need to be built again with a later one.

**New in 0.2.0**

- **The console has its own window.** `fablecart play` opens the game there, without a browser; alone, it opens a menu with your games and those of the site. `--browser` keeps the page.
- During a game, a menu saves and loads states, restarts, and changes the options: full screen, volume, controls, language.
- In the window, each game runs in a program of its own, which has no right on your computer.
- Games can be in several languages, and name the buttons as they are on the keyboard or the gamepad of the player. An older console refuses a game made with this one that uses these functions.
- Windows on an ARM processor has its own file.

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
