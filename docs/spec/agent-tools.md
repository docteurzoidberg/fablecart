**English** · [Français](agent-tools.fr.md)

# Tools for agents

The main feature of the console: a player describes a game, an agent writes it, tries it and fixes it.

## The `fablecart` command

A single command, in the folder of the game, with answers in JSON.

Code: `software/command`.

| Command | Effect | State |
|---|---|---|
| `fablecart new FOLDER --language typescript` (or `rust`) | creates a game that already runs, with its guide for agents (`AGENTS.md`) and the functions of the console | ✓ |
| `fablecart build` | checks, then makes `dist/TITLE.wasm`, the only file to publish; errors with file, line and column | ✓ |
| `fablecart run` | assembles, plays without a window, returns a report | ✓ |
| `fablecart test` | runs the tests of `tests/TESTS.md` and compares them with their expected results; lists those that no run can prove; the pictures and reports of each test are in its own folder of `out/tests/` | ✓ |
| `fablecart play` | assembles, opens the game in a window until the player closes it, and records what they play. With `--browser`, `--port N` or `--load`, and where there is no window: serves it to their browser; `--load` shows how heavy the game is under the picture | ✓ |
| `fablecart play`, without a game in the folder | shows the [menu of the console](window.md#menu-of-the-console): its start, then the games of the repository of the player, or else of the folder, the last one played first. Each cover is read in a process without rights. A game made for a later series (middle number) asks before it opens. ONLINE shows the games of the site with their covers, the newest first: A downloads one, compares its fingerprint, keeps it and plays it; it then stays in OPEN, without a connection. `--site ADDRESS` shows those of another site | ✓ |
| `fablecart play FILE.wasm` | plays a cartridge made by someone else, from any folder, without recording anything | ✓ |
| `fablecart login` | the player types the key of their account on the site, which is not shown; it is kept with the installed console, readable by them alone, and goes through no agent. `logout` forgets it. The site is `https://fablecart.tppt.eu`; `--site ADDRESS` chooses another one, in `https`, or in `http` on `localhost` for a trial, and `publish` then uses it | ✓ |
| `fablecart publish` | runs the tests, plays the last cartridge for ten seconds, asks the site for a trial, then sends the game. A new game waits for the player to agree to its address, which never changes: `--agreed ADDRESS` | ✓ |
| `fablecart --version` | tells the version of the console | ✓ |

**The archive.** `tools/build_archive.py` makes one file per kind of computer, for Linux on x86-64 and ARM 64 bits, Windows on x86-64 and ARM 64 bits, and Mac with an Apple or an Intel processor. All are compiled on Linux, except the window of the Mac. Decompressed anywhere, without administrator rights, it holds the
command, its tools, the compiler of TypeScript, the engine of the scripts, the libraries, the page that plays a game and the models of projects. On Linux the command and its tools are linked statically: they need no
library of the system, so any Linux runs them, NixOS included. The window is two more programs, `fablecart-window` and `fablecart-game`: on Linux they need glibc 2.31 (2020) or later and the libraries of the screen; where they do not start, `play` serves the page. On Windows, an archive made for another processor says which one to take. On Windows and Mac everything only uses what every computer has. They have no paid signature. `fablecart` finds the rest beside itself, and its folder can move. The guide of a new game (`AGENTS.md`) gives its full path to the agent, without
the name of the user: the folder of a game can be shared as it is. `tools/trial.py` tries an archive on a computer that has nothing else, on the three systems. Published with each version (✓).

Report of `fablecart run`: error with its line, warnings, messages, changes of the values followed by `watch`, requested pictures
and a sheet that gathers them with their number, save of the player, sounds played, most sprites in a frame, time per frame, load (average, heaviest frame, seconds lost, most
expensive kinds of work, see [cpu.md](cpu.md)). It is returned even if the
game crashes, and has the same keys when the game does not compile. It lists 200 messages; `out/reports/log.txt` has them all, up to 4 MB.

Warnings: image never loaded, [value that does not exist](video.md#values-that-do-not-exist), drawing on a plane that is not a picture, character missing from the font, more than 512 sprites,
sound cut, refused or saturated, picture frozen for more than 2 seconds, more than 1% of the time lost by a game that is too heavy (told again by `fablecart build`), messages left out of the report (✓). The first five come from the core and
are also written in the log of the browser, once each.

## Needs covered

| Need | Tool | State |
|---|---|---|
| Remember what to test | `tests/TESTS.md`, optional, written by the agent or the player: what each test checks, how to run it, the expected result | ✓ |
| Check without running | errors with file, line and column | ✓ TypeScript and Rust |
| Assemble | `fablecart run`, `test` and `play` do it each time; libraries added by themselves; `fablecart build` for the file to publish | ✓ |
| Play without a player | console without a window and scripted inputs | ✓ |
| See | PNG picture of a frame | ✓ |
| Hear | report of what was played and of the defects, WAV file | ✓ |
| Rewind | save, restore, replay | ✓ |
| Replay the game of the player | recorded by `fablecart play` in `out/played/N.inputs`, up to the frame where it stopped | ✓ |
| JSON answers | on every `fablecart` command | ✓ |
| Sheet of pictures | a single picture to look at for up to 24 captures | ✓ |
| Difference between two pictures, planes shown | | ○ |
| Read the variables of the game | `watch(name, number)` in the game | ✓ |
| Create images, animations, fonts, maps, sounds and music as text | [pictures.md](pictures.md), [sound.md](sound.md); PNG files accepted too | ✓ |
| Start a project, short documentation for LLMs | `fablecart new`, `AGENTS.md` | ✓, proven by three fresh agents, in Rust and in TypeScript |
| Show it to the player | its [window](window.md), or a page of their browser with `--browser` ✓; publishing on the [site](https://fablecart.tppt.eu) with `fablecart publish`, by invitation ✓ | ✓ |
| Skill for the players' agents | `fablecart-setup`, which installs and updates the console, in `fablecart-studio` | ✓ |
| MCP layer | | ◐ |

## Install, update, remove

Without administrator rights. `fablecart setup`, run from the decompressed archive, copies the console to `~/.local/share/fablecart` on Linux, `%LOCALAPPDATA%\Fablecart` on Windows, and
`~/Library/Application Support/Fablecart` on Mac:

| Item | Role | State |
|---|---|---|
| `versions/N/` | one whole console per version: all of them are kept, so that an old cartridge finds one that plays it | ✓ |
| `current` | leads to the version in use; the guides of the games name it | ✓ |
| `data/` | what the games keep for their player: no update touches it. Written by the window: saves, states, last games played, options | ✓ |
| `translated/` | programs of the games, already translated for this processor so that they open at once: the engine of TypeScript when the console is installed, the others at their first opening. 200 MB at most; made again when it is missing. Only for the same version | ✓ |
| `data/played.txt` | when each game was played last, for the order of the menu: one line for each, seconds then path | ✓ |
| `data/options.txt` | what the player chose in OPTIONS, `name=value`: full screen, volume, 60 or 30 pictures a second, what opens the menu during a game, language of the games, start animation. What is not understood keeps its usual value | ✓ |
| `data/online/SITE/` | the games downloaded from the menu, `ID.wasm`: only whole ones, with the fingerprint that the site gave | ✓ |
| `data/states/` | the states of each game, in a folder with its id: `auto.state`, written when the player leaves, and `1.state` to `4.state`. A small picture, then the usual file of a state | ✓ |

| Command | Effect | State |
|---|---|---|
| `fablecart setup` | installs; the answer says what is left to ask the user | ✓ |
| `fablecart setup --command`, `--path` | adds the link `~/.local/bin/fablecart`; adds this folder to the `PATH` of bash, zsh or fish. `--no-command` removes both. On Windows, `--command` adds `current` to the `PATH` of the account, and `--path` is not needed | ✓ |
| `fablecart update` | downloads the latest version, checks its fingerprint, then gives each game its new `sdk/` and runs its tests again. Also takes a version, or an archive already there | ✓ |
| `fablecart use VERSION` | goes back to an installed version, or forward again | ✓ |
| `fablecart uninstall` | lists the installed versions, with their date and their size; `VERSION…` removes some, `--all` removes them all with the command, and `--data` the progress of the player too | ✓ |
| `fablecart renew` | in the folder of a game: its `sdk/` and its tests again, called by `update` and `use` | ✓ |
| `fablecart prepare` | translates the engine of TypeScript, called by `setup`, `update` and `use`. Without the window, it does nothing | ✓ |

- Nothing outside of this folder changes without `--command` or `--path`: an agent asks the user first. In a terminal, `setup` and `uninstall` ask by themselves.
- A command `fablecart` that is not ours is never replaced.
- When a cartridge made by another version does not play, `fablecart play` names the installed version that may play it. It is never started without asking.
- Downloads come from the releases of the public repository, compiled by GitHub, with a proof of their origin that `gh attestation verify` checks (✓). `tools/trial.py` tries all of this in a folder of its own.
- To run nothing compiled elsewhere: `tools/build_here.sh` compiles the console from its sources and installs it at the same place (✓ Linux, WSL and Mac). Not on Windows itself.
- The players have a repository of their own, `fablecart-studio`: guide of their agent, skill `fablecart-setup`, examples, and a folder for their games. `tools/build_studio.py` makes it from `studio/`,
  `games/` and `demos/`, and `tools/trial.py --studio` follows its guide (✓, public since 2027-01-01).

## Options to play a cartridge as it is

For the tests of the console: the cartridge is played as it is, from any folder, and an error goes to the error output. An agent that makes a game does not need them.

`fablecart run CARTRIDGE.wasm`, then:

| Option | Effect |
|---|---|
| `--frames N` | stops at frame N, 600 by default |
| `--inputs FILE` | scripted inputs, see [input.md](input.md) |
| `--png FILE` | picture of the last frame |
| `--sound-report FILE` | what was played, saturation, voices cut, silences, see [sound.md](sound.md) |
| `--wav FILE` | the sound of the game |
| `--json FILE` | the full report of the game |
| `--log FILE` | every message of the game, with its frame |
| `--shots LIST`, `--shots-dir FOLDER` | pictures, for example `60,120,200-260/20`, and a sheet that gathers them |
| `--hashes FILE` | one hash per frame, sound included, to compare two runs |
| `--picture-hashes FILE` | the same for what the player sees only, to compare two versions of a game |
| `--save-at N`, `--save FILE` | writes a state at frame N |
| `--load FILE` | starts from a state |
| `--rewind-to N` | at the end, goes back to frame N, replays and compares |
| `--start-save FILE`, `--end-save FILE` | save of the player found by the game at the start, and written at the end |
| `--language NAME` | language of the player, among those of the game; the first of them when missing |
| `--history` | measures the cost of a history frame by frame |
| `--points FILE` | writes the work of each frame, in [points](cpu.md) |
| `--turns FILE` | writes how long each frame lasts, in turns of the console: more than one for a game that is [too heavy](cpu.md) |
| `--times FILE` | writes how long each frame took, in microseconds |
| `--uncounted` | does not count the work, to measure what counting costs |

The messages of the game go to the error output. The exit code is not zero if the game fails.

## Contract functions

| Function | Role |
|---|---|
| `watch(name, len, value)` | follows a number of the game for the report; no effect for the player |

See also `log` and `fail` in [cpu.md](cpu.md).
