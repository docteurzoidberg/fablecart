#!/usr/bin/env python3
"""Makes the pictures of the README from real games, in docs/images. Needs Pillow and everything that tools/check.sh builds.

    python3 tools/build_images.py
"""
import math
import random
import subprocess
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
SOFTWARE = ROOT / "software"
OUT = ROOT / "docs/images"
STRIKE = "games/voxel-strike"
CITY = "games/small-time"

# The cartridges of the banner: label (cover of a game, or inputs, frame and part of its picture), then dark, middle and light plastic.
SHELF = [
    (STRIKE, None, ("4c1018", "b02838", "ec6a62")),
    (CITY, None, ("6a4210", "d8902c", "ffd070")),
    ("games/lantern-keep", None, ("2a2058", "5c48b0", "a090f0")),
    ("demos/voxel-flight", ("flight", 90, (40, 30, 280, 220)), ("184828", "3c8a48", "84cc78")),
    ("demos/airship", (None, 60, (80, 60, 240, 190)), ("5a2018", "c85a38", "ff9a70")),
    ("demos/living-colors", ("one-day", 690, (10, 45, 250, 229)), ("203848", "3c7890", "84c4d0")),
    ("demos/swarm", ("shapes", 380, (45, 20, 275, 215)), ("2c2c38", "5c5c70", "a0a0b8")),
]

# (folder of the game, inputs, [(first frame, last frame)...]): one frame out of 4 is 15 pictures per second.
CLIPS = [
    (STRIKE, "win-and-restart", [(4400, 4576)]),
    (CITY, "win-and-restart", [(4212, 4460)]),
    ("games/lantern-keep", "friend_victory", [(1560, 1800)]),
    ("demos/voxel-flight", "flight", [(20, 240)]),
    ("demos/airship", None, [(630, 710), (1350, 1430), (1900, 1980)]),
    ("demos/living-colors", "one-day", [(690, 900)]),
    ("demos/swarm", "shapes", [(190, 410)]),
    ("demos/rock-shooter", "one-game", [(400, 620)]),
    ("demos/sound-room", "every-sound", [(120, 340)]),
    ("demos/benchmark", "everything", [(1340, 1440), (3140, 3240)]),
]
STEP = 4
# The command takes at most this many pictures per run.
BATCH = 24

LETTERS = {
    "F": ["########", "########", "########", "###.....", "#######.", "#######.", "###.....", "###.....", "###....."],
    "A": [".######.", "########", "########", "###..###", "########", "########", "########", "###..###", "###..###"],
    "B": ["#######.", "########", "###..###", "###..###", "#######.", "###..###", "###..###", "########", "#######."],
    "L": ["###.....", "###.....", "###.....", "###.....", "###.....", "###.....", "########", "########", "########"],
    "E": ["########", "########", "########", "###.....", "#######.", "###.....", "########", "########", "########"],
    "C": [".#######", "########", "########", "###.....", "###.....", "###.....", "########", "########", ".#######"],
    "R": ["#######.", "########", "###..###", "###..###", "#######.", "#######.", "###.####", "###..###", "###..###"],
    "T": ["########", "########", "########", "..####..", "..####..", "..####..", "..####..", "..####..", "..####.."],
}


def shots(game: str, inputs: str | None, frames: list[int]) -> list[Image.Image]:
    pictures = []
    script = ["--inputs", ROOT / game / f"tests/{inputs}.inputs"] if inputs else []
    for start in range(0, len(frames), BATCH):
        part = frames[start:start + BATCH]
        with tempfile.TemporaryDirectory() as folder:
            subprocess.run([SOFTWARE / "target/release/fablecart", "run", ROOT / game / f"dist/{Path(game).name}.wasm", *script, "--frames", str(part[-1] + 1),
                            "--shots", ",".join(map(str, part)), "--shots-dir", folder], check=True, capture_output=True)
            pictures += [Image.open(Path(folder) / f"frame-{frame:05}.png").convert("RGB") for frame in part]
    return pictures


def palette_of(pictures: list[Image.Image]) -> Image.Image:
    colors = sorted({color for picture in pictures for _, color in picture.getcolors(1 << 17)})
    palette = Image.new("P", (1, 1))
    palette.putpalette([channel for color in colors for channel in color])
    return palette


def clip(game: str, inputs: str | None, parts: list[tuple[int, int]]) -> None:
    pictures = shots(game, inputs, [frame for first, last in parts for frame in range(first, last, STEP)])
    # A game has 256 colors, like a GIF: one palette for the whole clip keeps the exact ones. When the game changes its
    # colors, each picture has its own palette.
    colors = {color for picture in pictures for _, color in picture.getcolors(1 << 17)}
    whole = palette_of(pictures) if len(colors) <= 256 else None
    frames = [picture.quantize(palette=whole or palette_of([picture]), dither=Image.Dither.NONE) for picture in pictures]
    path = OUT / f"{Path(game).name}.gif"
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=STEP * 1000 // 60, loop=0, optimize=False, disposal=1)
    print(f"{path.relative_to(ROOT)}: {len(frames)} pictures, {len(colors)} colors, {path.stat().st_size // 1024} KB")


def word(text: str, width: int, height: int) -> Image.Image:
    """A mask with the letters, whose cells have this size."""
    mask = Image.new("L", ((len(text) * 9 - 1) * width, 9 * height))
    draw = ImageDraw.Draw(mask)
    for i, letter in enumerate(text):
        for row, line in enumerate(LETTERS[letter]):
            for column, dot in enumerate(line):
                if dot == "#":
                    x, y = (i * 9 + column) * width, row * height
                    draw.rectangle([x, y, x + width - 1, y + height - 1], fill=255)
    return mask


def cartridge(label: Image.Image, plastic: tuple[str, str, str]) -> Image.Image:
    """144x176 pixels, lit from the top left. Every pixel of the plastic is doubled, the label is finer."""
    picture = Image.new("RGBA", (72, 88))
    draw = ImageDraw.Draw(picture)
    dark, middle, light = ("#" + color for color in plastic)
    for box, color in [([0, 6, 71, 87], dark), ([5, 0, 66, 87], dark), ([0, 6, 69, 85], middle), ([5, 1, 64, 85], middle),
                       ([0, 6, 1, 85], light), ([5, 0, 66, 1], light), ([4, 20, 67, 74], "#14121c")]:
        draw.rectangle(box, fill=color)
    for y in (6, 10, 14):
        draw.rectangle([20, y, 51, y + 1], fill=dark)
    picture = picture.resize((144, 176), Image.Resampling.NEAREST)
    picture.paste(label.resize((120, 102), Image.Resampling.LANCZOS), (12, 44))
    return picture


def banner() -> None:
    """The games and the demos, as cartridges on a shelf."""
    rng = random.Random(5)
    picture = Image.new("RGB", (1280, 460))
    draw = ImageDraw.Draw(picture)
    wall = ["#241a34", "#2e2140", "#3a2a4e", "#48345c", "#58406a", "#6a4e78"]
    for y in range(0, 460, 4):
        for x in range(0, 1280, 4):
            light = max(0, 1 - math.hypot((x - 640) / 900, (y - 60) / 420)) * 5 + ((x // 4 ^ y // 4) & 1) * 0.5
            draw.rectangle([x, y, x + 3, y + 3], fill=wall[min(5, int(light))])
    title = word("FABLECART", 8, 12)
    left = 640 - title.width // 2
    picture.paste("#1a1226", (left + 6, 52), title)
    picture.paste("#ffe9b8", (left, 44), title)
    for top, bottom, color in [(400, 459, "#7a4a2c"), (400, 411, "#b87a48"), (448, 459, "#4c2c20")]:
        draw.rectangle([0, top, 1279, bottom], fill=color)
    for _ in range(70):
        x, y = rng.randrange(320) * 4, rng.randrange(104, 111) * 4
        draw.rectangle([x, y, x + rng.randrange(4, 30) * 4, y + 3], fill="#6a3e26")
    for i, (game, source, plastic) in enumerate(SHELF):
        if source:
            inputs, frame, part = source
            label = shots(game, inputs, [frame])[0].crop(part)
        else:
            label = Image.open(ROOT / game / "game/cover.png").convert("RGB")
        x = 80 + i * 164
        draw.rectangle([x + 10, 400, x + 154, 407], fill="#5c3824")
        cart = cartridge(label, plastic)
        picture.paste(cart, (x, 228), cart)
    picture.save(OUT / "banner.png", optimize=True)
    print(f"docs/images/banner.png: {(OUT / 'banner.png').stat().st_size // 1024} KB")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    banner()
    for settings in CLIPS:
        clip(*settings)
