#!/usr/bin/env python3
"""Draws the sheets and the maps of game/assets.

    python3 make_art.py
"""
import struct
import zlib
from pathlib import Path

GAME = Path(__file__).parent / "game"
DAY = "6fb7e8 1a1c2c f4f4f4 38b764 257179 a7f070 8a5a3c 5a3a2c ffcd75 ef7d57 b13e53 3b5dc9 41a6f6 73eff7 94b0c2 566c86".split()
# The flower is in no palette, the light has a name in both.
LIGHT, FLOWER = "ffe9a0", "ff8ad0"


def write_images(name: str, images: list[tuple[str, list[str]]]) -> None:
    for title, rows in images:
        assert len(rows) in (8, 16) and all(len(r) == len(rows) for r in rows), title
    (GAME / name).write_text("\n".join(f"# {title}\n" + "\n".join(rows) + "\n" for title, rows in images))


HEAD = """
.....11111......
....1777771.....
...177777771....
...177788881....
...178818818....
...188888888....
....1888881.....
....1aaaaa1.....
...1aaaaaaa1....
""".split()
ARMS = ["...18aaaaa81....", "...18aaaaa81...."]
WALK = [
    ["....1bbbbb1.....", "....1bb1bb1.....", "....1bb1bb1.....", "....177177......", "....111111......"],
    ["....1bbbbb1.....", "...1bbb1bbb1....", "...1bb1.1bb1....", "..1771...1771...", "..111.....111..."],
    ["....1bbbbb1.....", "....1bb1bb1.....", ".....1bbb1......", ".....17771......", ".....11111......"],
    ["....1bbbbb1.....", "...1bbb1bb1.....", "..1bb1.1bb1.....", "..177..1771.....", "..111...111....."],
]
JUMP = [
    ["...8aaaaaaa8....", "..18aaaaaaa81...", "....1bbbbb1.....", "...1bbb1bb1.....", "...1771.1771....", "...111...111....", "................"],
    ["..8.aaaaaaa.8...", "..1.1aaaaa1.1...", "...1bbbbbbb1....", "..1bb1...1bb1...", "..177.....771...", "..11.......11...", "................"],
]
write_images("assets/sheets/hero.txt", [(f"walk {i}", HEAD + ARMS + legs) for i, legs in enumerate(WALK)] + [(f"jump {i}", HEAD + rows) for i, rows in enumerate(JUMP)])


def slime(width: int, top: int) -> list[str]:
    """A dome of this width, from line `top` to the last one."""
    rows = []
    for y in range(16):
        row = ""
        for x in range(16):
            across, up = abs(x - 7.5) / (width / 2), (15.5 - y) / (16 - top)
            inside = across**2 + max(up, 0) ** 2 <= 1
            edge = inside and ((abs(x - 7.5) + 1) / (width / 2)) ** 2 + (up + 1 / (16 - top)) ** 2 > 1
            row += "1" if edge or (inside and y == 15) else "a" if inside else "."
        rows.append(row)
    eyes = top + 5
    for x in (5, 9):
        rows[eyes] = rows[eyes][:x] + "21" + rows[eyes][x + 2 :]
        rows[eyes - 2] = rows[eyes - 2][:x] + "99" + rows[eyes - 2][x + 2 :]
    return rows


write_images("assets/sheets/slime.txt", [("tall", slime(12, 3)), ("middle", slime(14, 5)), ("flat", slime(16, 7))])


def tile(number: int, x: int, y: int) -> str | None:
    """Color of one pixel of the village."""
    noise = (x * 7 + y * 13 + x * y) % 11
    if number == 0:  # grass
        depth = 4 + (x * 5 % 7) // 2
        return DAY[5] if y == 0 else DAY[3] if y < depth else DAY[4] if y == depth else DAY[7 if noise == 0 else 6]
    if number == 1:  # earth
        return DAY[7 if noise < 2 else 6]
    if number == 2:  # trunk
        return DAY[7] if x in (5, 10) else DAY[6] if 5 < x < 10 else None
    if number == 3:  # leaves
        away = (x - 7.5) ** 2 + (y - 8) ** 2
        return None if away > 62 else DAY[4] if away > 48 or y > 11 else DAY[5] if x + y < 11 and noise < 5 else DAY[3]
    if number == 4:  # wall, with a window
        if 5 <= x <= 10 and 4 <= y <= 11:
            return DAY[7] if x in (5, 10) or y in (4, 11) else LIGHT
        return DAY[14] if y % 4 == 3 or (x + y // 4 * 4) % 8 == 0 else DAY[2]
    if number == 5:  # roof
        return DAY[1] if y == 15 else DAY[10] if (x + y // 4 * 4) % 8 and y % 4 != 3 else DAY[9]
    if number == 6:  # flower
        away = (x - 7.5) ** 2 + (y - 8.5) ** 2
        return DAY[8] if away < 2 else FLOWER if away < 10 else DAY[3] if x == 7 and y > 11 else None
    return DAY[2] if min((x - c) ** 2 + (y - 9) ** 2 for c in (4, 8, 11)) < 18 and y < 12 else None  # cloud


def hud(x: int, y: int) -> str | None:
    """A heart of 7x6, then a sun and a moon of 11x11."""
    if x < 7:
        heart = [".##.##.", "#######", "#######", ".#####.", "..###..", "...#..."]
        return None if y >= 6 or heart[y][x] == "." else DAY[9] if (x, y) == (1, 1) else DAY[10]
    across = (x - 8) % 12 - 5
    if (x - 8) // 12 == 0:
        away = across**2 + (y - 5) ** 2
        return LIGHT if away < 6 else DAY[8] if away < 14 or (0 in (across, y - 5) and away < 30) or (abs(across) == abs(y - 5) == 4) else None
    return LIGHT if across**2 + (y - 5) ** 2 < 28 and (across - 3) ** 2 + (y - 4) ** 2 > 18 else None


def write_png(name: str, width: int, height: int, color_of) -> None:
    lines = b""
    for y in range(height):
        lines += b"\0"
        for x in range(width):
            color = color_of(x, y)
            lines += bytes.fromhex(color + "ff" if color else "00000000")
    parts = [(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)), (b"IDAT", zlib.compress(lines, 9)), (b"IEND", b"")]
    chunks = [struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data)) for kind, data in parts]
    (GAME / name).write_bytes(b"\x89PNG\r\n\x1a\n" + b"".join(chunks))


write_png("assets/sheets/village.png", 64, 32, lambda x, y: tile(y // 16 * 4 + x // 16, x % 16, y % 16))
write_png("assets/sheets/hud.png", 32, 11, hud)


def write_map(name: str, columns: int, rows: int, items: list[tuple[int, int, str]], ground: tuple[str, str]) -> None:
    """The last two rows are the ground. Items are placed by column and row."""
    grid = [["."] * columns for _ in range(rows - 2)] + [[ground[0]] * columns, [ground[1]] * columns]
    for column, row, tiles in items:
        for offset, letter in enumerate(tiles):
            grid[row][column + offset] = letter
    (GAME / name).write_text("\n".join("".join(row) for row in grid) + "\n")


scenery = [(3, 2, "~~"), (11, 4, "~"), (18, 1, "~~~"), (27, 3, "~~"), (35, 2, "~")]
for column in (2, 13, 24, 37):
    scenery += [(column, 10, "O"), (column, 11, "O"), (column, 12, "|")]
for column in (7, 29):
    scenery += [(column, 10, "^^^"), (column, 11, "HHH"), (column, 12, "HHH")]
scenery += [(column, 12, "*") for column in (5, 11, 16, 20, 22, 34)]
write_map("assets/maps/village.txt", 40, 15, scenery + [(column, 12, "S") for column in (10, 19, 32)], ("=", "#"))

write_images("assets/sheets/cave-tiles.txt", [
    ("rock", ["ffffffff", "f1ff1fff", "ffffffef", "ff1fffff", "fffff1ff", "1fefffff", "ffffffff", "fff1ffff"]),
    ("edge", ["eeeeeeee", "e2eee2ee", "ffefffef", "ffffffff", "f1ffff1f", "ffffffff", "fff1ffff", "ffffffff"]),
    ("crystal", ["...d....", "..d2c...", "..ddc...", ".dddcc..", ".d2dcc.c", ".dddcc.c", "ddddcccc", "bbbbbbbb"]),
])
ceiling = [(0, row, "#" * 40) for row in range(4)] + [(column, 4, "#" * (3 + column % 5)) for column in range(0, 35, 9)]
write_map("assets/maps/cave.txt", 40, 30, ceiling + [(column, 25, "o") for column in (4, 9, 17, 26, 33)] + [(0, 26, "=" * 40), (0, 27, "#" * 40)], ("#", "#"))
