**English** · [Français](cpu.fr.md)

# Processor

The "processor" is a WebAssembly machine: the same cartridge runs in the browser, in a window and without one, with the same result. An
assembler specific to the console will be studied later (decision of 2026-12-28).

## Execution

| Item | Value | State |
|---|---|---|
| Machine language | WebAssembly 2.0, 32 and 64-bit integers and floats, 128-bit SIMD | ✓ |
| Accepted additions | tail calls, extended constants, exceptions | ✓ |
| Refused | threads, relaxed SIMD, GC, memory64, several memories | ✓ |
| Entry points | `init` once, then `update` at every frame | ✓ |
| Pace | 60 calls of `update` per second, that is 16.7 ms per frame, console included; 30 with `fps=30` in [cart.txt](cartridge.md), with twice the work in each | ✓ |
| Frequency, cycles | no clock: the work of each frame is counted in points, and the same total is allowed on every machine, see below | ✓ |
| Budget per frame | 20 million points, called a load of 100 percent, see below | ✓ |
| Freeze | a call whose work passes 2.4 billion points, two seconds of the console, stops the cartridge, at the same place everywhere; ten seconds for `init`, which often computes images. For what the count sees badly, 10 seconds of real time | ✓ |

A game that is too heavy slows down in the same way on a fast computer and on a small one, and stays identical frame by frame.

## Points

The console counts the work of the game, of its libraries, and its own work for them. The total only depends on the game and the buttons: it is the same in the
browser and without a window, on every machine (✓). It tells an agent that its game is too heavy (✓), and
gives every player the same speed (✓).

| Item | Value | State |
|---|---|---|
| Method | when a cartridge is loaded, the console adds the count to its code, once per run of instructions without a jump | ✓ |
| Unit | 1 point is about half a nanosecond on a Raspberry Pi CM4, without a window | ✓ |
| Cost of an instruction | 1 point; 0 for constants, local variables and blocks | ✓ |
| Heavier ones | reading memory and jumps 2, floats 4, call 10, division and global variable 12, call through a table 14, jump through a table 16, square root 26, call of the console 80, growing the memory 2000 | ✓ |
| Copying or filling memory | 8 points, then 1 for 2 bytes | ✓ |
| Drawing | by the pixels really drawn: straight sprite 1000 + 10 per pixel, zoomed but not turned 1000 + 12 per pixel of the box around it, turned 1000 + 42, plane of tiles 1.3 million, bitmap 0.3 million, plane with `transform` or `floor` 48 per pixel, `drawPixels` 2.5 per pixel, `read_image` 1.5 per pixel, loading an image 9 per pixel, rectangle 300 + 55 per line, then 3 for 8 pixels, text 640 per character, and about 165 for each of its dots | ✓ |
| Files, save, planes made ready | 1000, then 1 per byte: `resource_read` and `load` by the bytes read, `plane_tiles` 2 bytes per cell, `plane_bitmap` 76,800; `play_music` 3000 | ✓ |
| Sound | 62,000 for each voice that plays, 45,000 for the echo | ✓ |
| Load of 100 percent | 20 million points in a frame, 10 ms on the Raspberry Pi CM4 at its full speed. The rest of the 16.7 ms is for the picture, and for a processor that runs slower to save power | ✓ |
| Exceptions | the functions that an exception leaves lose their points, in the same way everywhere | ✓ |

These costs come from measurements on a Raspberry Pi CM4 (✓). On three complete games, the real time is up to 24% below the count, and on the five scenes of
the demo Benchmark, the standard game, a full load takes 10 to 12 ms. Known gaps: memory read in any order over more than 128 KB takes 3 to 9 times longer than
counted, and the count cannot see it; a small loop in TypeScript, small rectangles and straight sprites are counted up to twice too high. The count of the current frame is not in save states.

In a native window on the same computer, without any setting, nearly every scene shows all its pictures up to a load of 100 percent, and late pictures become usual from 115.
The cause is most often a processor that stays at its lowest speed for some seconds, a fault of Linux before 6.12.54 on this machine. Chromium is late earlier, from about 9 ms of work.
The PC used to write the console can do 9 times what the console allows: an author does not feel there that a game is too heavy, only the load tells it.

Code: the table of the costs is in `software/core/src/meter.rs` for the games, and in `software/core/src/work.rs` for the console.

## Above 100 percent

Decisions of 2026-12-30. The console counts in turns, 60 per second. A frame lasts one turn, or two at 30 frames per second.

| Item | Value | State |
|---|---|---|
| Carried over | the work above 100 percent is owed; lighter frames pay it back, but save nothing for later | ✓ |
| Waiting | each time that a whole turn is owed, the game waits for one more turn: the picture stays, `update` is not called | ✓ |
| Example | always at 105 percent: 57 frames per second; at 150: 40; a single frame at 180 among light ones: no wait | ✓ |
| Sound | music and sounds go on at their speed during the wait | ✓ |
| Buttons | what is pressed during the wait reaches the next frame | ✓ |
| Loading | the work of `init` is never owed: the first frame begins at once | ✓ |
| Save states | what is owed and the turns left are part of them | ✓ |
| Known by the game | no: neither its load nor its frames per second. The author reads them in the report | ✓ |
| Slower machine than the reference | keeps the speed, up to 4 turns at once, and does not draw the pictures that nobody sees; beyond, the game slows down there | ✓ |
| Fewer pictures, to save the battery | chosen by the player, in OPTIONS of the window (`FPS`, 60 or 30): the game keeps its speed. What it saves is not measured yet | ✓ |

Code: `software/core/src/pace.rs`.

In the recorded games, Small Time and Lantern Keep never wait. Voxel Strike waits 12 turns out of 16,700 frames in a game that is won, all of them while it loads, and 60 out of 10,500 in one that is lost, half of them in heavy moments.

## Calls inside each other

A function may call itself, but not without end: the console stops the game, and says so (✓).

| Game | How deep | State |
|---|---|---|
| TypeScript | about 770 calls of a small function, 240 through `map` or `sort`; fewer with many variables. It is the same everywhere, and the error gives the line | ✓ |
| Rust and others | 1000 calls work everywhere, with some tens of variables each. Beyond, it depends on the computer: a small function reached 6000 calls in Chromium, 33,000 without a window | ✓ |

To go through a large map or a long list, a loop with its own list of what is left has no such limit.

## Determinism

Same buttons, same pictures, everywhere. The game has no access to the time or the network; randomness comes from the console (✓).
Each game that somebody plays starts it from another value, which the recording keeps (`seed`); a game without a window always starts from the same one. Exception to watch: the bits of a NaN can differ from one machine to another.

## Contract functions

They are imported from the module `console_v0`: the version is in the name, and an unknown version is refused.

| Function | Role |
|---|---|
| `frame()` | number of the frame, from 0 |
| `random()` | 32 random bits, another sequence each time that somebody plays |
| `log(ptr, len)` | writes a message for the developer, only with `debug=yes` in [cart.txt](cartridge.md); 64 KB in one frame, the rest is lost |
| `fail(ptr, len)` | stops the cartridge with an error message |
