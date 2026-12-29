**English** · [Français](pictures.fr.md)

# Picture files

Sheets, animations, fonts, palettes, color lists and maps, described by the files of the game: `load_sprites` loads them, then the
game uses names. No cutting code. Code: `prototypes/p2-abi/core/src/sprites_text.rs` and `pictures.rs`; demo in two languages from
the same files: `prototypes/p8-agent/pictures`.

## The format

A file whose name ends with `sprites.txt`, one line per thing. A game can have several, for example one per level. `#` at the
beginning of a word starts a comment.

```text
palette day    000000 1a1c2c f4f4f4 38b764
palette night  from=day 3=1f6f50
colors  red    0 1 2 12
colors  hurt   all=2

sheet hero       file=assets/sheets/hero.txt   size=16x16
anim  hero.walk  frames=0-3  speed=8
image hero.jump  frame=4
font  title      file=assets/sheets/title.png  size=8x8  chars="ABC!"

sheet world      file=assets/sheets/world.txt  size=16x16
tiles world      "#"=3 "="=4 "o"=7 "S"=.
map   level1     file=assets/maps/level1.txt   sheet=world
```

| Line | Effect | State |
|---|---|---|
| `palette` | colors of the entries 0, 1, 2… in RRGGBB, or `NUMBER=COLOR`; `from=` starts from another palette; several lines with the same name follow each other | ✓ |
| `colors` | list of palette entries: a pixel of value n shows the n-th number; `all=` gives the same one to every pixel; what is missing is unchanged, and color 0 stays transparent | ✓ |
| `sheet` | a file cut into images of the same size, numbered from 0, left to right then top to bottom | ✓ |
| `anim` | named `SHEET.NAME`, anywhere in the file of its sheet; images to show, images per second (10 by default, 60 at most), repeated unless `loop=no` | ✓ |
| `image` | a name for one image, `SHEET.NAME`, for sprites and tiles | ✓ |
| `font` | images of characters, in the order of `chars=`, all of the same width | ✓ |
| `tiles` | image of each character, shared by the maps of a sheet; `.` for an empty cell; several lines with the same name follow each other | ✓ |
| `map` | a text file, one character per tile, no comments; tiles of 8×8 or 16×16 | ✓ |

- **Text pictures**: `.` is transparent, `0`-`9` then `a`-`z` are the colors 0 to 35. Images follow each other, side by side or from top
  to bottom (✓).
- **PNG pictures**: converted when the game is built. A color takes the number that it has in the palettes, otherwise a free
  entry, the same in every palette. Beyond 256 colors, the build stops and names the files (✓).
- Paths start from the folder of the game. `assets/sheets/` for the drawings and `assets/maps/` for the levels are habits, not rules.
- Every sprite file is checked when the game is built, loaded or not, with the file and the line of each mistake. A name can only
  be used once per kind in a game. A PNG that no line names gives a warning (✓).

## In the game

| Item | Value | State |
|---|---|---|
| Images of a sheet | among the 1024 images of the console, the last free numbers; an empty image takes none | ✓ |
| Characters of a font | in the video memory, but not among the images nor the sprites | ✓ |
| Animation | computed from the number of the frame and from the one when it started: nothing hidden | ✓ |
| Origin of a sprite | corner, middle of a side, center, or any point of the image: it stays in place when the image turns, grows or flips | ✓ |
| Change of palette | all the 256 entries are replaced; those that the palette does not give return to their starting color | ✓ |
| Color list | for one sprite, or for a whole plane | ✓ |
| Places drawn in a map | the game asks for the cells of a character: start of the player, enemies, objects | ✓ |
| Variable width fonts | left to the game, one letter at a time | ○ |

## Contract functions

| Function | Role |
|---|---|
| `load_sprites(name, len)`, `unload_sprites(name, len)` | loads a sprite file, or frees it; -1 when it is wrong, with a message in `last_error` |
| `sheet_image(name, len, index)` | number of an image of a sheet, or of an `anim` or `image` line; -1 when it is empty, -2 when it does not exist |
| `animation_image(name, len, since)` | image to show for an animation started at frame `since`, or first image of a sheet; same answers |
| `color_list(name, len)`, `font(name, len)` | number of a color list or of a font, for the functions below; -1 when it does not exist |
| `use_palette(name, len)` | replaces the palette |
| `show_map(plane, name, len)` | makes the plane a tile map; returns its columns in the low 16 bits, its rows above |
| `map_cells(name, name_len, letter, ptr, len)` | writes the column and the row, one byte each, of the cells that have this character; returns their number, or -1 |
| `plane_colors(plane, colors)` | shows a plane with a color list, -1 for its own colors |
| `sprite_full(image, x, y, flags, priority, angle, zoom, origin, origin_x, origin_y, colors)` | sprite with an origin (0 none, 1 to 9 in reading order from the top left corner, 10 for a point) and a color list, or -1 |
| `text_font(ptr, len, x, y, color, font)` | text with a font of the game; color -1 keeps the colors of the characters |
