**English** · [Français](cpu.fr.md)

# Processor

The "processor" is a WebAssembly machine: the same cartridge runs in the browser and without a window, with the same result. An
assembler specific to the console will be studied later (decision of 2026-12-28).

## Execution

| Item | Value | State |
|---|---|---|
| Machine language | WebAssembly 2.0, 32 and 64-bit integers and floats, 128-bit SIMD | ✓ |
| Accepted additions | tail calls, extended constants, exceptions | ✓ |
| Refused | threads, relaxed SIMD, GC, memory64, several memories | ✓ |
| Entry points | `init` once, then `update` at every frame | ✓ |
| Pace | 60 calls of `update` per second, that is 16.7 ms per frame, console included | ✓ |
| Frequency, cycles | none: the speed is that of the player's device. The work of each frame is counted in points, without limiting anything yet | ◐ |
| Recommended budget per frame | to be set after the measurements on a Raspberry Pi CM4 and a phone (P10) | ○ |
| Freeze | a call that lasts more than 2 seconds stops the cartridge | ✓ |

Consequence of having no frequency: a game that is too heavy slows down on a small device, and stays identical frame by frame.

## Points

The console counts the work of the game and its libraries. The total only depends on the game and the buttons: it is the same in the
browser and without a window, on every machine (✓). It will be used to tell an agent that its game is too heavy, then to give every
player the same speed (○).

| Item | Value | State |
|---|---|---|
| Method | when a cartridge is loaded, the console adds the count to its code, once per run of instructions without a jump | ✓ |
| Cost of an instruction | 1 point; 0 for constants, local variables and blocks | ◐ |
| Heavier ones | division and square root 8, call 4, call through a table 8, growing the memory 1000 | ◐ |
| Copying or filling memory | 8 points, then 1 for 16 bytes | ◐ |
| Work done by the console (drawing, sound) | not counted | ○ |
| Exceptions | the functions that an exception leaves lose their points, in the same way everywhere | ✓ |

These costs are provisional: measurements on a Raspberry Pi CM4 will set them. The count is not in save states.

## Determinism

Same buttons, same pictures, everywhere. The game has no access to the time or the network; randomness comes from the console and
always starts from the same value (✓). Exception to watch: the bits of a NaN can differ from one machine to another.

## Contract functions

They are imported from the module `console_v0`: the version is in the name, and an unknown version is refused.

| Function | Role |
|---|---|
| `frame()` | number of the frame, from 0 |
| `random()` | 32 random bits, always the same sequence |
| `log(ptr, len)` | writes a message for the developer, only with `debug=yes` in [cart.txt](cartridge.md) |
| `fail(ptr, len)` | stops the cartridge with an error message |
