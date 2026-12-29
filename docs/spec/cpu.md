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
| Frequency, cycles | none: the speed is that of the player's device | ◐ |
| Recommended budget per frame | to be set after the measurements on a Raspberry Pi CM4 and a phone (P10) | ○ |
| Freeze | a call that lasts more than 2 seconds stops the cartridge | ✓ |

Consequence of having no frequency: a game that is too heavy slows down on a small device, and stays identical frame by frame.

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
