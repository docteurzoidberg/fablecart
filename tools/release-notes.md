Early version: the console still changes, and a game made today may need to be built again with a later one.

The whole console, in one file per system. TypeScript needs nothing more, Rust needs its compiler.

| Your computer | File |
|---|---|
| Linux, PC or ARM 64 bits | `linux-x86_64`, `linux-aarch64` |
| Windows 10 and 11 | `windows-x86_64` |
| Mac from macOS 13, Apple or Intel processor | `macos-aarch64`, `macos-x86_64` |

[How to install it](https://github.com/docteurzoidberg/fablecart/blob/main/docs/guide/install.md): two lines in a terminal, for you alone, without administrator rights. `fablecart uninstall` removes it.

These files were compiled by GitHub from this repository. With its command-line tool, you can check it:

```bash
gh attestation verify FILE --repo docteurzoidberg/fablecart
```
