**English** · [Français](install.fr.md)

# Install the console

The console makes games, and plays the ones that people send you. To play online, a browser is enough.

It exists for Linux, Windows 10 and 11, and Mac from macOS 13. No administrator rights are needed.

## With your agent

The simplest way, if you have an agent that can run commands on your computer, such as Claude Code.

<picture>
<source media="(max-width: 600px)" srcset="../images/install-phone.svg">
<img src="../images/install.svg" alt="You copy the folder, your agent installs the console, you describe your game, you play." width="100%">
</picture>

1. Copy the [folder of the players](https://github.com/docteurzoidberg/fablecart-studio). It has a guide for your agent, examples, and `games/`, where your games will go:

```bash
git clone https://github.com/docteurzoidberg/fablecart-studio
```

2. Open your agent in this folder, and say:

```text
Install Fablecart.
```

It asks you two or three questions, and it is done once for all your games. You can now [describe your game](describe-your-game.md).

## By hand

1. Open the [download page](https://github.com/docteurzoidberg/fablecart/releases/latest) and take the `.tar.gz` file of your computer:

| Your computer | The end of the name of the file |
|---|---|
| Linux, on a PC | `linux-x86_64.tar.gz` |
| Linux, on an ARM 64 bits | `linux-aarch64.tar.gz` |
| Windows, on a PC | `windows-x86_64.tar.gz` |
| Windows, on an ARM processor | `windows-aarch64.tar.gz` |
| Recent Mac, with an Apple processor | `macos-aarch64.tar.gz` |
| Older Mac, with an Intel processor | `macos-x86_64.tar.gz` |

2. Open a terminal in the folder where it arrived (on Windows: PowerShell), then type the two lines of your system.

Linux:

```bash
tar -xzf fablecart-*-linux-$(uname -m).tar.gz
fablecart/fablecart setup
```

Windows:

```powershell
tar -xzf (Get-Item fablecart-*-windows-*.tar.gz)
fablecart\fablecart.exe setup
```

Mac:

```bash
tar -xf fablecart-*-macos-*.tar*
fablecart/fablecart setup
```

3. Answer the question. `setup` offers to make the command `fablecart` available: if you accept, you can type it from anywhere, in a new terminal.

Nothing changes outside of the folder of the console without your answer. The decompressed folder and the file that you downloaded can be deleted.

The console is kept here. If you refused the command, type this full path:

| System | Path |
|---|---|
| Linux | `~/.local/share/fablecart/current/fablecart` |
| Windows | `~/AppData/Local/Fablecart/current/fablecart.exe` |
| Mac | `~/'Library/Application Support/Fablecart/current/fablecart'` |

## Update it

Say "Update Fablecart" to your agent, or type:

```bash
fablecart update
```

The old version stays installed, in case an old game needs it. The answer gives the command to go back. Run from the folder of one of your games, it also checks that the game still works.

## Remove it

Say "Remove Fablecart" to your agent, or type:

```bash
fablecart uninstall
```

It shows the installed versions and asks you which ones to remove. Answer `all` to remove everything.

## If it does not work

| What you see | What to try |
|---|---|
| "command not found", or "is not recognized" | open a new terminal, or type the full path given above |
| "already exists and is not ours" | another program is already named `fablecart` on your computer: keep it, and type the full path |
| "cannot download" | check your connection, then try again: nothing was changed |
| "this console was made for the processor…" | the other file for Windows is made for your computer: take the one that the message names, and install it again. Your saves stay |
| "is damaged" | the download arrived damaged: try again, nothing was changed |
| Windows or Mac says that the program is unknown, or that its developer is not verified | it is true: the console has no paid signature. Decompress it with the lines above, in a terminal, and not with a double click |
