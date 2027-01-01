**English** · [Français](contract.fr.md)

# Version 0 of the contract

What a game can count on. **A game keeps for ever what the console that made it gave: the same pictures and the same sounds, for the same work, on every later console.** The other sheets say what each part does; this one
says what will never change for a published game, what a later console can add or correct, and what is not promised.

It takes effect with the first public version of Fablecart. Until then, everything can still change.

## What a published game keeps

| Part | What is kept | Details |
|---|---|---|
| Functions | the 66 functions of `console_v0` listed below: names, numbers that they take, results, effects | every sheet |
| Wrong values | what does nothing goes on doing nothing, and never takes another meaning | [video.md](video.md) |
| Pictures | 320×240, 256 colors, starting palette, usual font, planes, sprites: every pixel, also when something is turned or zoomed | [video.md](video.md) |
| Sounds | 16 voices, waves, echo, music: every sample | [sound.md](sound.md) |
| Pace | 60 or 30 frames per second, `init` once, then `update` in every frame | [cpu.md](cpu.md) |
| Costs | the points of each instruction and of each function, the load of 100 percent, the frames that wait | [cpu.md](cpu.md) |
| Limits seen by a game | memories, images, sprites, voices, samples, save: neither smaller nor larger, for a game can be built on a refusal | [memory.md](memory.md) |
| Random numbers | the same sequence from the same start | [cpu.md](cpu.md) |
| Buttons and mouse | their numbers, and when they are read | [input.md](input.md) |
| Files | the cartridge, its card, `sprites.txt` and `sounds.txt`: each line that is accepted keeps its meaning | [cartridge.md](cartridge.md), [pictures.md](pictures.md) |
| Program | the WebAssembly that is accepted, the shared libraries packed with a game | [cpu.md](cpu.md), [languages.md](languages.md) |
| Save of the player | still there, with the same bytes, after an update of the console | [memory.md](memory.md) |

A removed name, `sprite` or `sprite_ex`, is never used again.

## What a later console can add or correct

- New functions in `console_v0`, new lines or options in the files of a game, new keys in its card, new instructions.
- An addition changes the middle number of the version, unless it is a key of the card that older consoles ignore: a game made with 0.4 may need a console 0.4. An older console refuses it before it starts, and says what it lacks.
- An addition changes nothing for the games that do not use it.
- A mistake that a game can see can be corrected, and a limit made larger, for the games made with the new console. The console that made a game is written in its file (see [cartridge.md](cartridge.md)): an older game
  keeps the older behavior, wherever it is played. Its author gets the new one by building it again, then runs its tests.
- Both of these change the middle number too, never the last one: from 0.3.0 to 0.3.1, a game sees no difference.
- Such differences stay rare, for the console must keep them all. A great change goes in another module, `console_v1`: the console then has both, and the games of `console_v0` still play.

## What is not promised

| Part | What can change |
|---|---|
| Words for people | messages of errors, warnings, reports, names of the buttons, menus, pause |
| Commands | `fablecart`, its options, the format of its reports and of recorded games |
| Save states | a state can be refused by another version of the console; it is then kept, never erased. The save of the player is something else |
| Words of TypeScript and Rust | the files of `sdk/` are copied in each game: a game keeps its own until its author renews it |
| Engine of TypeScript, `voxel` library | packed in each cartridge: a published game keeps the one that it has |
| Real speed | a computer slower than the reference can skip pictures, or slow the game down |
| Limits that no game sees | size of the file to publish, memory of the console in a page, length of the messages of `log` and `watch` |

Two things are not the same everywhere, and a game must not depend on them: the bits of a number that is not a number (NaN), and the depth of the calls beyond what [cpu.md](cpu.md) gives.

## The only exception

A hole that threatens the computer of a player is closed at once for every game, even if one of them changes. The notes of the version say it.

## How it is checked

Every version plays again a collection of published games, in the browser and without a window. One pixel, one sample or one cost that differs stops the version (✓). To tell an older game from a newer one is not built: nothing needs it yet (◐).

Code: the collection is in `software/tests/published/`, the list of functions in `software/core/src/contract.rs`.

## The functions

As a cartridge imports them: numbers only. A text or a block of bytes is two numbers, its address in the memory of the game and its length. The name of each number and its role are in the sheet of its
part. A game in TypeScript or in Rust uses the simpler functions of `sdk/`.

```text
animation_image(i32, i32, i32) -> i32
button(i32) -> i32
button_name(i32, i32, i32) -> i32
button_pressed(i32) -> i32
capture_mouse(i32)
clear(i32)
color(i32, i32) -> i32
color_list(i32, i32) -> i32
cursor(i32, i32, i32, i32, i32) -> i32
draw_pixels(i32, i32, i32, i32, i32, i32) -> i32
draw_to(i32)
fail(i32, i32)
floor(i32, f32, f32, f32, f32, i32)
font(i32, i32) -> i32
frame() -> i32
image_size(i32) -> i32
language(i32, i32) -> i32
last_error(i32, i32) -> i32
library_call(i32, i32, i32) -> f64
library_function(i32, i32) -> i32
load(i32, i32) -> i32
load_image(i32, i32, i32, i32, i32) -> i32
load_sample(i32, i32, i32, i32) -> i32
load_sounds(i32, i32) -> i32
load_sprites(i32, i32) -> i32
load_wav(i32, i32, i32) -> i32
log(i32, i32)
map_cells(i32, i32, i32, i32, i32) -> i32
materials(i32, i32) -> i32
mix_palettes(i32, i32, i32, i32, f32) -> i32
model(i32, i32) -> i32
model_size(i32) -> i32
mouse(i32) -> i32
plane_bitmap(i32)
plane_colors(i32, i32)
plane_off(i32)
plane_tiles(i32, i32, i32, i32) -> i32
play_music(i32, i32, i32) -> i32
play_sound(i32, i32, f32, i32, i32) -> i32
random() -> i32
read_image(i32, i32, i32) -> i32
read_model(i32, i32, i32, i32) -> i32
rect(i32, i32, i32, i32, i32)
resource_read(i32, i32, i32, i32) -> i32
resource_size(i32, i32) -> i32
save(i32, i32) -> i32
scroll(i32, i32, i32)
scroll_line(i32, i32, i32)
set_color(i32, i32)
set_map(i32, i32, i32) -> i32
set_tile(i32, i32, i32, i32, i32)
sheet_image(i32, i32, i32) -> i32
show_cursor(i32)
show_map(i32, i32, i32) -> i32
sprite_full(i32, i32, i32, i32, i32, f32, f32, i32, i32, i32, i32)
stop_music()
stop_sound(i32)
text(i32, i32, i32, i32, i32)
text_full(i32, i32, i32, i32, i32, i32, i32, i32)
texture(i32, i32) -> i32
tile(i32, i32, i32) -> i32
transform(i32, f32, f32, f32, f32)
tune_sound(i32, f32, i32, i32)
unload_sprites(i32, i32) -> i32
use_palette(i32, i32) -> i32
watch(i32, i32, f64)
```
