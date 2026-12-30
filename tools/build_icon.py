#!/usr/bin/env python3
"""Makes the icon of Fablecart in every format, in assets/icon, and puts it in the page that plays a game. Needs Pillow.

    python3 tools/build_icon.py

The two drawings below are the source: 16 pixels has its own, because the big one made smaller is blurred. Every other size repeats their pixels.
"""
import base64
import io
import re
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/icon"
PAGE = ROOT / "prototypes/p2-abi/web/index.html"

COLORS = {
    ".": (0, 0, 0, 0),
    "#": (0x1a, 0x1c, 0x2c, 255),
    "r": (0xef, 0x5a, 0x4c, 255),
    "l": (0xff, 0x9a, 0x86, 255),
    "d": (0xa8, 0x2c, 0x34, 255),
    "y": (0xff, 0xcd, 0x75, 255),
    "o": (0xf0, 0x8a, 0x3c, 255),
    "g": (0x38, 0xb7, 0x64, 255),
    "b": (0x41, 0xa6, 0xf6, 255),
}
SMALL = """
...##########...
...#llllllll#...
.###rrrrrrrr###.
.#l##########d#.
.#l##yyyyyy##d#.
.#l##yyyyyy##d#.
.#l##oo######d#.
.#l##ggggg###d#.
.#l##ggggg###d#.
.#l##bb######d#.
.#l##bb######d#.
.#l##bb######d#.
.#l##########d#.
.#lrrrrrrrrrrd#.
.#dddddddddddd#.
.##############.
"""
BIG = """
................................
.....######################.....
.....#llllllllllllllllllll#.....
...###rrrrrrrrrrrrrrrrrrrr###...
...#lrrrrrddddddddddddrrrrrd#...
...#lrrrrrrrrrrrrrrrrrrrrrrd#...
...#lrrrrrddddddddddddrrrrrd#...
...#lrrrrrrrrrrrrrrrrrrrrrrd#...
...#lrrrrrrrrrrrrrrrrrrrrrrd#...
...#lr####################rd#...
...#lr####################rd#...
...#lr#####yyyyyyyyyy#####rd#...
...#lr#####yyyyyyyyyy#####rd#...
...#lr#####yyyyyyyyyy#####rd#...
...#lr#####oooooooooo#####rd#...
...#lr#####oooo###########rd#...
...#lr#####oooo###########rd#...
...#lr#####gggggggg#######rd#...
...#lr#####gggggggg#######rd#...
...#lr#####gggggggg#######rd#...
...#lr#####gggg###########rd#...
...#lr#####gggg###########rd#...
...#lr#####bbbb###########rd#...
...#lr#####bbbb###########rd#...
...#lr#####bbbb###########rd#...
...#lr####################rd#...
...#lr####################rd#...
...#lr####################rd#...
...#lrrrrrrrrrrrrrrrrrrrrrrd#...
...#dddddddddddddddddddddddd#...
...##########################...
................................
"""


def draw(text: str) -> Image.Image:
    rows = text.split()
    assert all(len(row) == len(rows) for row in rows), "a drawing must be square"
    picture = Image.new("RGBA", (len(rows), len(rows)))
    picture.putdata([COLORS[pixel] for row in rows for pixel in row])
    return picture


def at(size: int) -> Image.Image:
    """The icon at a size, from the drawing whose pixels fit in it."""
    source = draw(BIG if size % 32 == 0 else SMALL)
    assert size % source.width == 0, f"{size} pixels would be blurred"
    return source.resize((size, size), Image.Resampling.NEAREST)


def windows(sizes: list[int]) -> bytes:
    """An .ico file: Windows, and the browsers."""
    file = io.BytesIO()
    pictures = [at(size) for size in sizes]
    pictures[-1].save(file, "ICO", sizes=[(size, size) for size in sizes], append_images=pictures[:-1])
    return file.getvalue()


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for size in (16, 32, 48, 64, 128, 256, 512):
        at(size).save(OUT / f"fablecart-{size}.png", optimize=True)
    (OUT / "fablecart.ico").write_bytes(windows([16, 32, 48, 64, 128, 256]))
    at(1024).save(OUT / "fablecart.icns", append_images=[at(size) for size in (32, 64, 128, 256, 512)])

    # Inside the page: every host serves it without one more file. A game with an icon of its own replaces it.
    address = "data:image/x-icon;base64," + base64.b64encode(windows([16, 32])).decode()
    page, count = re.subn(r'<link rel="icon" href="[^"]*" />', f'<link rel="icon" href="{address}" />', PAGE.read_text())
    assert count == 1, "index.html changed: correct build_icon.py"
    PAGE.write_text(page)
    print(f"assets/icon: {len(list(OUT.iterdir()))} files, {len(address)} characters in the page")


if __name__ == "__main__":
    main()
