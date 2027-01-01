#!/usr/bin/env python3
"""Makes the covers of the demos, demos/NAME/game/cover.png: a moment of the demo without its lines of text, and its title. Needs Pillow and the
`fablecart` command of this version: the one that tools/check.sh builds, or the one that FABLECART names.

    python3 tools/build_covers.py [NAME...]
"""
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageChops

from build_images import LETTERS, ROOT, SOFTWARE, word

COMMAND = os.environ.get("FABLECART", SOFTWARE / "target/release/fablecart")

LETTERS.update({
    "D": ["#######.", "########", "###..###", "###..###", "###..###", "###..###", "###..###", "########", "#######."],
    "G": [".#######", "########", "###.....", "###.....", "###.####", "###..###", "###..###", "########", ".######."],
    "H": ["###..###", "###..###", "###..###", "########", "########", "########", "###..###", "###..###", "###..###"],
    "I": ["########", "########", "..####..", "..####..", "..####..", "..####..", "..####..", "########", "########"],
    "K": ["###..###", "###..###", "###.###.", "######..", "#####...", "######..", "###.###.", "###..###", "###..###"],
    "M": ["##....##", "###..###", "########", "########", "##.##.##", "##.##.##", "##....##", "##....##", "##....##"],
    "N": ["##...###", "###..###", "####.###", "########", "########", "###.####", "###..###", "###..###", "###...##"],
    "O": [".######.", "########", "###..###", "###..###", "###..###", "###..###", "###..###", "########", ".######."],
    "P": ["#######.", "########", "###..###", "###..###", "########", "#######.", "###.....", "###.....", "###....."],
    "S": [".#######", "########", "###.....", "#######.", "########", ".#######", ".....###", "########", "#######."],
    "U": ["###..###", "###..###", "###..###", "###..###", "###..###", "###..###", "###..###", "########", ".######."],
    "V": ["###..###", "###..###", "###..###", "###..###", "###..###", "###..###", ".######.", "..####..", "...##..."],
    "W": ["##....##", "##....##", "##....##", "##.##.##", "##.##.##", "########", "########", "###..###", "##....##"],
    "X": ["###..###", "###..###", ".######.", "..####..", "..####..", "..####..", ".######.", "###..###", "###..###"],
})

# What the demo draws last, over its picture: its lines of text.
TEXTS = [("main.ts", "  drawTo(WINDOW);\n  clear(0);\n", "  return;\n")]
# Inputs, frame, lines of the title, size of its dots, center of the title, and what to leave out of the picture.
COVERS = {
    "airship": (None, 1950, ["AIRSHIP"], 4, (160, 32), TEXTS),
    "benchmark": ("everything", 1400, ["BENCHMARK"], 3, (160, 98),
                  [("main.ts", "  part.play(frame() - since);\n  drawTo(WINDOW);\n", "  return;\n"), ("scenes.ts", "  drawTo(WINDOW);\n  clear(0);\n", "  drawTo(0);\n  return;\n")]),
    "living-colors": ("one-day", 690, ["LIVING", "COLORS"], 3, (110, 38), TEXTS),
    "rock-shooter": ("one-game", 1328, ["ROCK", "SHOOTER"], 3, (160, 36), TEXTS),
    "sound-room": ("every-sound", 133, ["SOUND ROOM"], 2, (160, 13), TEXTS),
    "swarm": ("shapes", 380, ["SWARM"], 2, (160, 11), TEXTS),
    "voxel-flight": ("flight", 90, ["VOXEL", "FLIGHT"], 3, (160, 42), TEXTS),
}
# Light above, dark below, as on the covers of the games.
SHADES = ["ffe8b8", "ffe8b8", "ffe8b8", "ffcd75", "ffcd75", "ffcd75", "f08a3c", "f08a3c", "f08a3c"]


def picture(name: str, inputs: str | None, frame: int, without: list[tuple[str, str, str]]) -> Image.Image:
    with tempfile.TemporaryDirectory() as folder:
        game = Path(folder) / name
        shutil.copytree(ROOT / "demos" / name, game, ignore=shutil.ignore_patterns("sdk", "out", "dist"))
        for file, last, added in without:
            source = game / "game/src" / file
            text = source.read_text()
            if last not in text:
                sys.exit(f"{name}: {file} changed, its texts are no longer after:\n{last}")
            start, end = text.rsplit(last, 1)
            source.write_text(start + last + added + end)
        # A copy without the functions of the console: `renew` gives them, and its tests fail without the values that they watch.
        subprocess.run([COMMAND, "renew"], cwd=game, capture_output=True)
        script = ["--inputs", f"tests/{inputs}.inputs"] if inputs else []
        made = subprocess.run([COMMAND, "run", *script, "--frames", str(frame + 1), "--shots", str(frame)], cwd=game, capture_output=True, text=True)
        found = list(game.glob(f"out/**/frame-{frame:05}.png"))
        if made.returncode or not found:
            sys.exit(f"{name}: {made.stdout}{made.stderr}")
        return Image.open(found[0]).convert("RGB")


def grown(mask: Image.Image, by: int) -> Image.Image:
    result = mask
    for x in range(-by, by + 1):
        for y in range(-by, by + 1):
            result = ImageChops.lighter(result, ImageChops.offset(mask, x, y))
    return result


def title(image: Image.Image, lines: list[str], dot: int, center: tuple[int, int]) -> None:
    height = 9 * dot
    step = height + 2 * dot
    top = center[1] - (step * len(lines) - 2 * dot) // 2
    mask, colors = Image.new("L", image.size), Image.new("RGB", image.size)
    for i, line in enumerate(lines):
        words = Image.new("L", ((len(line) * 9 - 1) * dot, height))
        for place, letter in enumerate(line):
            if letter != " ":
                words.paste(word(letter, dot, dot), (place * 9 * dot, 0))
        mask.paste(words, (center[0] - words.width // 2, top + i * step))
        for row, shade in enumerate(SHADES):
            colors.paste(f"#{shade}", (0, top + i * step + row * dot, image.width, top + i * step + (row + 1) * dot))
    edge = grown(mask, dot - 1)
    edge = ImageChops.lighter(edge, ImageChops.offset(edge, 0, dot))
    image.paste("#1a1c2c", (0, 0), edge)
    image.paste(colors, (0, 0), mask)


def main() -> None:
    for name in sys.argv[1:] or COVERS:
        inputs, frame, lines, dot, center, without = COVERS[name]
        image = picture(name, inputs, frame, without)
        title(image, lines, dot, center)
        path = ROOT / "demos" / name / "game/cover.png"
        image.save(path, optimize=True)
        print(f"{path.relative_to(ROOT)}: {path.stat().st_size // 1024} KB")


main()
