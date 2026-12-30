**English** · [Français](install.fr.md)

# Install the console

The console makes games, and plays the ones that people send you. To play online, a browser is enough.

For now, it exists for **Linux**, on a PC or on an ARM 64 bits computer. On Windows, it works in WSL. Windows and Mac will come later.

## Install it

1. Open the [download page](https://github.com/docteurzoidberg/fablecart/releases/latest) and take the `.tar.gz` file of your computer: `x86_64` for a PC, `aarch64` for an ARM.
2. In a terminal, go to the folder where it arrived, then:

```bash
tar -xzf fablecart-*-linux-$(uname -m).tar.gz
fablecart/fablecart setup
```

3. Answer the questions. `setup` offers to add the command `fablecart` to your terminals: if you accept, you can then type `fablecart` from anywhere.

No administrator rights are needed. Everything goes in `~/.local/share/fablecart`, and nothing else changes without your answer. The decompressed folder and the file that you downloaded can be deleted.

If you refused the command, type its full path: `~/.local/share/fablecart/current/fablecart`.

## Update it

```bash
fablecart update
```

The old version stays installed, in case an old game needs it. The answer gives the command to go back. Run from the folder of one of your games, it also checks that the game still works.

## Remove it

```bash
fablecart uninstall
```

It shows the installed versions and asks you which ones to remove. Answer `all` to remove everything.

## If it does not work

| What you see | What to try |
|---|---|
| "command not found" | open a new terminal, or type the full path given above |
| "already exists and is not ours" | another program is already named `fablecart` on your computer: keep it, and type the full path |
| "curl or wget is needed" | install `curl` with the tool of your system, then try again |
| "is damaged" | the download arrived damaged: try again, nothing was changed |
