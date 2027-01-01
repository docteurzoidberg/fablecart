**English** · [Français](README.fr.md)

# Reference sheets of the console

One sheet per important part. The hardware is virtual: everything is computed by the core of the console (study, D6). The
sheets say what the console is; the study keeps the reasons of the choices, and the journal keeps the measurements.

| Sheet | Content |
|---|---|
| [contract.md](contract.md) | Version 0 of the contract: what a published game keeps, what can be added or corrected, what is not promised |
| [video.md](video.md) | Graphics chip: screen, palette, images, planes, sprites |
| [pictures.md](pictures.md) | Picture files: sheets, animations, fonts, palettes, color lists, maps, models made of cubes |
| [sound.md](sound.md) | Sound chip: voices, samples, music, output |
| [cpu.md](cpu.md) | Processor: execution, pace, accepted instructions, determinism |
| [memory.md](memory.md) | RAM: memories of the game, the video and the sound, player save |
| [cartridge.md](cartridge.md) | ROM: format of the cartridge, embedded files, checks when loading |
| [input.md](input.md) | Input: buttons, gamepads, mouse, keyboard |
| [save-states.md](save-states.md) | Save states: go back in time and replay |
| [languages.md](languages.md) | Languages of the games and shared libraries |
| [agent-tools.md](agent-tools.md) | Tools for agents: run, see, rewind |

## State of each line

| Mark | Meaning |
|---|---|
| ✓ | built and tested |
| ◐ | decided, not built or not enforced yet |
| ○ | proposed, to be confirmed by the user or by a trial |

A value can still change until the first public version. After it, [contract.md](contract.md) says what is kept.

## Kept up to date

A change of the core, of the contract or of a limit is only finished when the sheet is corrected in the same commit, in English
and in French. The check compares the sheets with the code (functions of the contract, constants, options of the console
without a window) and the two languages with each other:

```bash
python3 tools/check_spec.py
```
