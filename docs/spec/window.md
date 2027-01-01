**English** · [Français](window.fr.md)

# Window of the player

What `fablecart play` opens: the console as a player sees it, without a browser. A game does not know whether it runs here or in a page: it gives the same pictures and the same sounds.

Code: `software/window` for the window and the process of the game, `software/core/src/shell` for the menus, which the core draws and plays.

## Screen and sound

| Item | Value | State |
|---|---|---|
| Systems | Linux, Windows and Mac, on PC and ARM processors. Where no window can open, the game is served to the browser | ✓ |
| Picture | always at a whole zoom, in the middle, without blur; smaller only in a tiny window | ✓ |
| Whole screen | F11 at any time, or in OPTIONS | ✓ |
| Pace | the one of the [console](cpu.md), whatever the screen: 60, 59.9 or 144 pictures a second | ✓ |
| Sound | follows the clock of the sound card, by changing its speed by 0.5% at most | ✓ |
| Sleep of the screen | never during a game; allowed in a menu that nobody touched for five minutes | ✓ |

## Menu of the console

Without a game in the folder, `fablecart play` shows a short animation, then this menu. The cross moves, A accepts, B goes back, and the mouse does it too.

| Line | What it does | State |
|---|---|---|
| OPEN | the games of the folder, or of the whole repository of the player, and those taken from the site, with their covers; the last one played first; 200 at most | ✓ |
| ONLINE | the games of the site, the newest first. A downloads one, compares its fingerprint, then plays it. It stays in OPEN, without a connection | ✓ |
| OPTIONS | full screen, volume, pictures a second (`FPS`: with 30, the game keeps its speed), buttons (`CONTROLS`), language of the games, start animation (`BOOTSPLASH`) | ✓ |
| QUIT | closes the window | ✓ |

CONTROLS lists the key and the button of the gamepad for each button of the console, and chooses what opens the menu during a game: START and SELECT, or SELECT alone, held for a second, or only Escape.
Escape always works. The keys themselves cannot be changed.

## Menu during a game

It opens with Escape, with the buttons above, and when another window comes in front. The game stops behind it and does not know it: no time passes for it.

| Line | What it does | State |
|---|---|---|
| CONTINUE | goes back to the game; B does it too | ✓ |
| SAVE | writes a [state](save-states.md) in one of four places; asks before writing over another one | ✓ |
| LOAD | goes back to one of these four, or to AUTO, which the console writes when the player leaves the game. A state of another version of the game is shown, and refused | ✓ |
| RESTART | begins again, after a question | ✓ |
| OPTIONS | the same as above | ✓ |
| MAIN MENU, or QUIT | leaves the game: to the menu if it was started there, otherwise the window closes | ✓ |

When a game stops by a mistake, the window stays and shows the message: any button plays again, Escape leaves. Where all these files are: [agent-tools.md](agent-tools.md#install-update-remove).

## What protects the computer

A cartridge comes from anybody. Two things keep it away from the files of the player.

1. It is WebAssembly: it can only call the [functions of the console](contract.md), and none of them reaches a file or the network.
2. It runs in a process of its own, which gives its rights up before it reads the first byte of the cartridge. If WebAssembly itself had a hole, what comes out of it would find a closed room. Covers are read there too.

| System | What closes the process | State |
|---|---|---|
| Linux | Landlock for files and connections, and a short list of calls allowed by seccomp. Without Landlock, in an older Linux, the list alone refuses them | ✓ |
| Windows | an AppContainer without any right, which cannot start another program. It can read the files of Windows that every program can read | ✓ |
| Mac | the sandbox of the system, which refuses everything | ✓ |

- A process that cannot close itself in does not play the game.
- The window trusts nothing that comes from it: every answer has a maximum size, and one that stays silent for 12 seconds, or 90 when a game opens, is stopped.
- Checked with each version by programs that try to open a file, a connection or another program, on the three systems.

In a page, the browser does the same work with its own sandbox.

## Contract functions

None: a game cannot know that it is in a window.
