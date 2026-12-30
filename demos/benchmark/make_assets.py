#!/usr/bin/env python3
"""Makes the small drawings and the sample of this demo, in game/assets. Needs nothing else than Python."""
import math
import struct
import wave
from pathlib import Path

ASSETS = Path(__file__).resolve().parent / "game/assets"
ROBOT = """
......7.........
......7.........
....444444......
...44444444.....
...47744774.....
...47144714.....
...44444444.....
....444444......
..444444444444..
.44.44444444.44.
.44.44566544.44.
.77.44444444.77.
....44444444....
"""
LEGS = ("""
....33....33....
....33....33....
...333....333...
""", """
.....33..33.....
......3333......
.....333333.....
""")
LETTERS = {
    "B": ["11111..", "11..11.", "11111..", "11..11.", "11..11.", "11111.."], "E": ["111111.", "11.....", "1111...", "11.....", "11.....", "111111."],
    "N": ["11..11.", "111.11.", "111111.", "11.111.", "11..11.", "11..11."], "C": [".1111..", "11..11.", "11.....", "11.....", "11..11.", ".1111.."],
    "H": ["11..11.", "11..11.", "111111.", "11..11.", "11..11.", "11..11."], "M": ["11...11", "111.111", "1111111", "11.1.11", "11...11", "11...11"],
    "A": [".1111..", "11..11.", "11..11.", "111111.", "11..11.", "11..11."], "R": ["11111..", "11..11.", "11..11.", "11111..", "11.11..", "11..11."],
    "K": ["11..11.", "11.11..", "1111...", "1111...", "11.11..", "11..11."],
}


def rows(text):
    return text.strip("\n").split("\n")


def block(kind):
    """Earth under grass, the same without grass, then the two halves of a road."""
    def pixel(x, y):
        spot = (x * 5 + y * 11) % 13 == 0
        if kind == "grass" and y < 5:
            return "2" if (x + y) % 3 else "6"
        if kind in ("grass", "earth"):
            return "3" if spot or x == 0 or y == 15 else "5"
        return "9" if spot else ("a" if kind == "dark" else "3")
    return ["".join(pixel(x, y) for x in range(16)) for y in range(16)]


def main():
    sheets = ASSETS / "sheets"
    (sheets / "robot.txt").write_text("\n\n".join("\n".join(rows(ROBOT) + rows(legs)) for legs in LEGS) + "\n")
    (sheets / "blocks.txt").write_text("\n\n".join("\n".join(block(kind)) for kind in ("earth", "grass", "dark", "light")) + "\n")
    letters = [[row.replace("1", "7").ljust(8, ".") for row in LETTERS[letter]] + ["........"] * 2 for letter in dict.fromkeys("BENCHMARK")]
    (sheets / "title.txt").write_text("\n\n".join("\n".join(letter) for letter in letters) + "\n")
    with wave.open(str(ASSETS / "sounds/drum.wav"), "wb") as drum:
        drum.setparams((1, 2, 12000, 0, "NONE", ""))
        for i in range(2400):
            # Falls from 160 to 50 Hz.
            turns = 50 * i / 12000 + 110 * 0.04 * (1 - math.exp(-i / 12000 / 0.04))
            drum.writeframesraw(struct.pack("<h", int(24000 * math.exp(-i / 700) * math.sin(2 * math.pi * turns))))


main()
