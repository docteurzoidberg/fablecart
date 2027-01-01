**English** · [Français](pictures.fr.md)

# Picture files

Sheets, animations, fonts, palettes, color lists, maps and models made of cubes, described by the files of the game: `load_sprites` loads them, then the
game uses names. No cutting code.

Code: `software/core/src/sprites_text.rs` and `pictures.rs`; demo in two languages from the same files: `software/tests/carts/pictures`.

## The format

A file whose name ends with `sprites.txt`, one line per thing. A game can have several, for example one per level. `#` at the
beginning of a word starts a comment.

```text
palette day    000000 1a1c2c f4f4f4 38b764
palette day    navy=65:16203a  red=80:shades(e83c3c)  88=shades(ffe048)
palette night  from=day tint=60688a 3=1f6f50
colors  red    0 1 2 12
colors  hurt   all=2

sheet hero       file=assets/sheets/hero.txt   size=16x16
anim  hero.walk  frames=0-3  speed=8
image hero.jump  frame=4
sheet hud        file=assets/sheets/hud.png
image hud.heart  at=0,0  size=7x6
font  title      file=assets/sheets/title.png  size=8x8  chars="ABC!"

sheet world      file=assets/sheets/world.txt  size=16x16
tiles world      "#"=3 "="=4 "o"=world.gem "S"=.
map   level1     file=assets/maps/level1.txt   sheet=world

materials ship   r=red y=88
model     drone  file=assets/models/drone.txt  size=9x5  materials=ship
model     gift   file=assets/models/gift.txt   size=7x7  materials=ship  view=front  depth=3
texture   red    top=blocks.brick  side=blocks.wall
```

| Line | Effect | State |
|---|---|---|
| `palette` | colors of the entries 0, 1, 2… in RRGGBB, or `NUMBER=COLOR`; `from=` starts from another palette; several lines with the same name follow each other | ✓ |
| `palette`, named colors | `navy=65:16203a`: the name stands for entry 65 in `colors`, `materials` and the code, and is the same entry in every palette | ✓ |
| `palette`, computed colors | `80=shades(e83c3c)`: 8 shades, from dark to light; `tint=60688a` multiplies the colors that come from `from=` | ✓ |
| `colors` | list of palette entries: a pixel of value n shows the n-th number; `all=` gives the same one to every pixel; what is missing is unchanged, and color 0 stays transparent | ✓ |
| `sheet` | a file cut into images of the same size, numbered from 0, left to right then top to bottom | ✓ |
| `sheet` without `size=` | images of any size: each `image` line gives `at=` and `size=` in a PNG file; in a text file, an empty line or a comment separates them | ✓ |
| `anim` | named `SHEET.NAME`, anywhere in the file of its sheet; images to show, images per second (10 by default, 60 at most), repeated unless `loop=no` | ✓ |
| `image` | a name for one image, `SHEET.NAME`, for sprites and tiles | ✓ |
| `font` | images of characters, in the order of `chars=`, all of the same width | ✓ |
| `tiles` | image of each character, by its number or its name, shared by the maps of a sheet; `.` for an empty cell; several lines with the same name follow each other | ✓ |
| `map` | a text file, one character per tile, no comments; tiles of 8×8 or 16×16 | ✓ |
| `materials` | for each letter of the models, the first of its 8 colors, from dark to light | ✓ |
| `model` | an object made of cubes: a text file with one drawing per layer, seen from above, from top to bottom, the front in the first row; with `view=front depth=N`, a single drawing of the front, N cubes thick | ✓ |
| `texture` | named after a color: two images that cover the ground cubes of its 8 colors in the `voxel` library; without `side=`, the top is everywhere | ✓ |

- **Text pictures**: `.` is transparent, `0`-`9` then `a`-`z` are the colors 0 to 35. Images follow each other, side by side or from top
  to bottom (✓).
- **PNG pictures**: converted when the game is built. A color takes the number that it has in the palettes, otherwise a free
  entry, the same in every palette. Beyond 256 colors, the build stops and names the files (✓).
- Paths start from the folder of the game. `assets/sheets/` for the drawings, `assets/maps/` for the levels and `assets/models/` for the models are habits, not rules.
- Every sprite file is checked when the game is built, loaded or not, with the file and the line of each mistake. A name can only
  be used once per kind in a game. A PNG that no line names gives a warning, and so do two materials that share
  colors (✓).
- **Models**: 128 cubes per side and 65,536 in all, at most. One pose each: animated models are to be studied (✓).
- **Textures**: 15 at the same time, of 4×4, 8×8 or 16×16 pixels per side of a cube. A side twice as high has a second drawing, for the cubes below the
  first one. They are drawn as seen from above, with the 3 lightest colors of any material: the library darkens the sides. Without any texture, a
  landscape is the same as before (✓).
- **Limits** (✓): 1 MB of text for all the sprite files of a game. One of them opens 16 MB at most: the files that it names, in pixels, the images of its `image` lines and
  the cubes of its models. The files loaded together describe 524,288 things at most: one for each image of a sheet, empty ones included, each frame of an animation, character of a font
  and character of a map, and 16 for each line. A map has 256 columns and rows at most. Images, fonts and models also share the [4 MB of video memory](video.md).
- The published file has no comments in these files, and compresses them, see [cartridge.md](cartridge.md).

## In the game

| Item | Value | State |
|---|---|---|
| Images of a sheet | among the 1024 images of the console, the last free numbers; an empty image takes none | ✓ |
| Characters of a font | in the video memory, but not among the images nor the sprites | ✓ |
| Animation | computed from the number of the frame and from the one when it started: nothing hidden | ✓ |
| Origin of a sprite | corner, middle of a side, center, or any point of the image: it stays in place when the image turns, grows or flips; the center of an odd size is the pixel in the middle, so that images of any size placed at the same point move together | ✓ |
| Change of palette | all the 256 entries are replaced; those that the palette does not give return to their starting color | ✓ |
| Mix of two palettes | any step between them, for a fade or a sunset | ✓ |
| Color list | for one sprite, for a text, or for a whole plane | ✓ |
| Size of an image | given by its name | ✓ |
| Text | with the usual font or one of the game, enlarged 1 to 16 times, in other colors | ✓ |
| Models | shown by the `voxel` library, see [languages.md](languages.md); their cubes can be read by the game | ✓ |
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
| `mix_palettes(from, from_len, to, to_len, part)` | replaces it by a mix of two others: 0 is the first one, 1 the second one |
| `color(name, len)` | entry of a named color, or -1 |
| `model(name, len)`, `materials(name, len)` | number of a model or of a `materials` line, or -1 |
| `model_size(model)` | its cubes: from left to right in the low 8 bits, from the front to the back in the next 8, from top to bottom above; 0 when it does not exist |
| `read_model(model, materials, ptr, len)` | copies its cubes, one byte each: layers from the top, rows from the front; each one is the first color of its material, 0 when it is empty; with -1, its own materials; returns their number, or -1 |
| `show_map(plane, name, len)` | makes the plane a tile map; returns its columns in the low 16 bits, its rows above |
| `map_cells(name, name_len, letter, ptr, len)` | writes the column and the row, one byte each, of the cells that have this character; returns their number, or -1 |
| `plane_colors(plane, colors)` | shows a plane with a color list, -1 for its own colors |
| `sprite_full(image, x, y, flags, priority, angle, zoom, origin, origin_x, origin_y, colors)` | shows an image; `flags`: 1 flips it horizontally, 2 vertically, 3 both; an origin (0 none, 1 to 9 in reading order from the top left corner, 10 for a point) and a color list, or -1 |
| `texture(index, part)` | the textures loaded, one after the other, for the libraries: first of the 8 colors that one covers (part 0), number of the image of its top (1), of its sides (2); -1 after the last one |
| `text_full(ptr, len, x, y, color, font, zoom, colors)` | text with a font of the game, or the usual one with -1, enlarged 1 to 16 times; color -1 keeps the colors of the characters, replaced by a color list or not (-1) |
