**English** · [Français](video.fr.md)

# Graphics chip

Code: `software/core/src/lib.rs` and `planes.rs`.

## Screen and colors

| Item | Value | State |
|---|---|---|
| Resolution | 320×240, 60 frames per second, or 30 at the choice of the author | ✓ |
| Screen close to 60 pictures per second (within 0.5%) | one frame for each picture of the screen, sound included: 59.9 gives a game 0.17% slower, without a jump | ✓ |
| Pixel | 8 bits: a color number | ✓ |
| Palette | 256 colors among 16.7 million, a single one for the whole screen, changeable at any time | ✓ |
| Starting palette | RGB 3-3-2 | ✓ |
| Color 0 | transparent everywhere; behind everything, entry 0 of the palette is the background | ✓ |
| Palette change in the middle of a frame | not planned | ○ |

## Images

| Item | Value | State |
|---|---|---|
| Number | 1024 images, shared by sprites and tiles | ✓ |
| Size | from 1×1 to 256×256 | ✓ |
| Total video memory | 4 MB for all the images, fonts and models: beyond, loading is refused | ✓ |

## Planes

```text
 front       4 WINDOW: fixed, never scrolls (score, dialogs)
             3  \
             2   |  each one: off, picture or tile map
             1   |  scrolling, scrolling per line, rotation and zoom, floor
             0  /
 background  entry 0 of the palette
```

| Item | Value | State |
|---|---|---|
| Number | 4 scrolling planes and 1 fixed plane | ✓ |
| At the start | 0 and WINDOW as pictures, the others off | ✓ |
| Picture plane | 320×240, keeps its content from one frame to the next, repeats forever | ✓ |
| Tile plane | from 1 to 256 columns and rows, tiles of 8 or 16 pixels, repeats forever | ✓ |
| Tile | an image, can be flipped horizontally and vertically | ✓ |
| Scrolling | horizontal and vertical, by the pixel | ✓ |
| Scrolling per line | a horizontal offset for each of the 240 lines, added to the scrolling, kept until the next change; without effect while the plane has a rotation or is a floor | ✓ |
| Rotation and zoom | any scrolling plane, zoom from 1/64 to 64 | ✓ |
| Floor in perspective | any scrolling plane, with position, direction, height of the camera (1 to 1024 pixels of the map) and horizon line | ✓ |

Angles: in degrees, clockwise. For a plane, the angle is that of the **camera** (90: the right of the map is at the top). For a
sprite, the image itself turns.

Floor: a point located `d` pixels ahead of the camera is on the line `horizon + height × 160 / d`, at the scale `160 / d`. The game
places its sprites itself with this formula.

## Sprites

| Item | Value | State |
|---|---|---|
| Number | 512 per frame, the next ones are ignored; no limit per line | ✓ |
| Duration | one frame: the game asks for them again at every `update` | ✓ |
| Priority | the number of the plane just behind the sprite, 3 by default | ✓ |
| Order | with the same priority, the last one requested is in front | ✓ |
| Effects | flips, rotation and zoom (64 at most) around the center or another point, other colors | ✓ |
| Collisions | not provided by the chip, left to the game | ○ |

## Drawing

`clear`, `rect` and `text` write in a picture plane, chosen by `draw_to`; each `update` starts on plane 0. On a tile plane, or one
that is off, they do nothing, and the console says so once in the log. Font of 3×5 pixels, one
cell of 4 pixels per character: capitals, small letters, accents of western Europe, digits and usual punctuation (✓). The text is
in UTF-8. Accents take the 2 lines above `y`, tails the line below the letter. A character that is missing from the font shows a full
block, and the console says so in the log. A game can bring its own fonts: see [pictures.md](pictures.md).

## Values that do not exist

A color outside of 0 to 255, a plane outside of 0 to 4, a line outside of the screen, an unknown flip, origin, image, list of colors or button: the call does nothing, and a warning
names the function and the value, in the report of `fablecart run` and in the page of the author (✓). It never stands for another value. Two cases are not mistakes: what is drawn outside of the
screen, or read and written outside of a map, is ignored without a word; and a measure that is too large, such as a zoom, a height or a volume, takes the nearest value allowed.

## Contract functions

| Function | Role |
|---|---|
| `set_color(index, rgb)` | changes a color |
| `load_image(image, w, h, ptr, len)` | loads an image, one byte per pixel; returns 0 if it is refused |
| `image_size(image)` | width in the low 16 bits, height above; 0 if the image does not exist |
| `read_image(image, ptr, len)` | copies the pixels of an image into the memory of the module; returns their number, or -1 |
| `draw_pixels(x, y, w, h, ptr, len)` | copies a block of 320×240 at most into the chosen plane, color 0 included; returns 0 if it is refused |
| `plane_off(plane)`, `plane_bitmap(plane)` | turns a plane off, or makes it a picture |
| `plane_tiles(plane, columns, rows, size)` | makes it a tile map; returns 0 if it is refused |
| `set_map(plane, ptr, len)` | fills the map, 16 bits per cell, -1 for an empty cell |
| `set_tile(plane, column, row, image, flags)`, `tile(plane, column, row)` | writes or reads a cell |
| `scroll(plane, x, y)`, `scroll_line(plane, line, offset)` | shows the plane from its pixel (x, y), and cancels `transform` and `floor`; or shifts a single line |
| `transform(plane, x, y, angle, zoom)` | rotation and zoom, the point (x, y) at the center of the screen |
| `floor(plane, x, y, angle, height, horizon)` | floor in perspective |
| `draw_to(plane)`, `clear(color)`, `rect(x, y, w, h, color)`, `text(ptr, len, x, y, color)` | drawing |

Sprites are shown by `sprite_full`, in [pictures.md](pictures.md). The three functions on pixels (`image_size`, `read_image`, `draw_pixels`) are mostly for libraries. They exist in Rust; in
TypeScript they are not offered, being too slow pixel by pixel (○).
