Early version: the console still changes, and a game made today may need to be built again with a later one.

The whole console for Linux: `x86_64` for a PC, `aarch64` for ARM 64 bits. TypeScript needs nothing more, Rust needs its compiler.

```bash
tar -xzf fablecart-*-linux-$(uname -m).tar.gz
fablecart/fablecart setup
```

It installs the console for you alone, in `~/.local/share/fablecart`, without administrator rights. `fablecart uninstall` removes it.

These files were compiled by GitHub from this repository. With its command-line tool, you can check it:

```bash
gh attestation verify fablecart-*-linux-$(uname -m).tar.gz --repo docteurzoidberg/fablecart
```
