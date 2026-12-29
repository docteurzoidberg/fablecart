#!/usr/bin/env python3
"""Makes the pictures of the README from real games, in docs/images. Needs Pillow and everything that tools/check.sh builds.

    python3 tools/build_images.py
"""
import subprocess
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
P2 = ROOT / "prototypes/p2-abi"
OUT = ROOT / "docs/images"
STRIKE = "games/voxel-strike"
CITY = "games/small-time"
GAMES = [STRIKE, "games/lantern-keep", CITY]
# The frame of Voxel Strike behind the title.
SCENE = 4500

# (folder of the game, inputs, [(first frame, last frame)...]): one frame out of 4 is 15 pictures per second.
CLIPS = [
    (STRIKE, "win-and-restart", [(4400, 4576)]),
    (CITY, "win-and-restart", [(4212, 4460)]),
    ("demos/voxel-flight", "flight", [(20, 240)]),
    ("demos/airship", None, [(630, 710), (1350, 1430), (1900, 1980)]),
    ("demos/living-colors", "one-day", [(690, 900)]),
    ("demos/swarm", "shapes", [(190, 410)]),
    ("demos/rock-shooter", "one-game", [(400, 620)]),
    ("demos/sound-room", "every-sound", [(120, 340)]),
]
STEP = 4
# The command takes at most this many pictures per run.
BATCH = 24

LETTERS = {
    "F": ["#####", "#....", "#....", "####.", "#....", "#....", "#...."],
    "A": [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
    "B": ["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####."],
    "L": ["#....", "#....", "#....", "#....", "#....", "#....", "#####"],
    "E": ["#####", "#....", "#....", "####.", "#....", "#....", "#####"],
    "C": [".###.", "#...#", "#....", "#....", "#....", "#...#", ".###."],
    "R": ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"],
    "T": ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."],
}
INK = (26, 28, 44)
FIRE = [(255, 244, 200), (255, 226, 140), (255, 205, 117), (250, 170, 96), (239, 125, 87), (214, 86, 84), (177, 62, 83)]


def shots(game: str, inputs: str | None, frames: list[int]) -> list[Image.Image]:
    pictures = []
    script = ["--inputs", ROOT / game / f"tests/{inputs}.inputs"] if inputs else []
    for start in range(0, len(frames), BATCH):
        part = frames[start:start + BATCH]
        with tempfile.TemporaryDirectory() as folder:
            subprocess.run([P2 / "target/release/headless", ROOT / game / f"dist/{Path(game).name}.wasm", *script, "--frames", str(part[-1] + 1),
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


def word(draw: ImageDraw.ImageDraw, text: str, x: int, y: int, size: int) -> None:
    """Chunky letters: a dark outline, then one color per row."""
    pixels = []
    for letter in text:
        pixels += [(x + column * size, y + row * size, row) for row, line in enumerate(LETTERS[letter]) for column, c in enumerate(line) if c == "#"]
        x += 6 * size
    for px, py, _ in pixels:
        draw.rectangle([px - 2, py - 2, px + size + 1, py + size + 3], fill=INK)
    for px, py, row in pixels:
        draw.rectangle([px, py, px + size - 1, py + size - 1], fill=FIRE[row])


def cartridge(picture: Image.Image, x: int, y: int) -> None:
    draw = ImageDraw.Draw(picture)
    draw.rectangle([x - 1, y + 3, x + 56, y + 64], fill=INK)
    draw.rectangle([x + 3, y - 1, x + 52, y + 64], fill=INK)
    draw.rectangle([x, y + 4, x + 55, y + 60], fill=(86, 108, 134))
    draw.rectangle([x + 4, y, x + 51, y + 60], fill=(86, 108, 134))
    draw.rectangle([x + 4, y, x + 51, y + 1], fill=(148, 176, 194))
    for line in range(3):
        draw.rectangle([x + 14, y + 4 + line * 3, x + 41, y + 4 + line * 3], fill=(51, 60, 87))
    draw.rectangle([x + 5, y + 14, x + 50, y + 49], fill=INK)
    for pin in range(8):
        draw.rectangle([x + 9 + pin * 5, y + 55, x + 11 + pin * 5, y + 63], fill=(255, 205, 117))


def bubble(draw: ImageDraw.ImageDraw, x: int, y: int) -> None:
    """The player tells a game: the bubble points to the cartridge."""
    white = (244, 244, 244)
    draw.rectangle([x - 1, y + 1, x + 34, y + 18], fill=INK)
    draw.rectangle([x + 1, y - 1, x + 32, y + 20], fill=INK)
    draw.polygon([(x + 18, y + 19), (x + 34, y + 28), (x + 28, y + 19)], fill=INK)
    draw.rectangle([x, y + 2, x + 33, y + 17], fill=white)
    draw.rectangle([x + 2, y, x + 31, y + 19], fill=white)
    draw.polygon([(x + 20, y + 19), (x + 31, y + 25), (x + 26, y + 19)], fill=white)
    for dot in range(3):
        draw.rectangle([x + 7 + dot * 8, y + 8, x + 10 + dot * 8, y + 11], fill=(177, 62, 83))


def banner() -> None:
    """The three complete games in front of a fight of Voxel Strike."""
    scene = shots(STRIKE, "win-and-restart", [SCENE])[0]
    picture = scene.crop((0, 40, 320, 200))
    places = [(66 + i * 68, 82) for i in range(len(GAMES))]
    for x, y in places:
        cartridge(picture, x, y)
    draw = ImageDraw.Draw(picture)
    bubble(draw, 28, 58)
    word(draw, "FABLECART", 53, 18, 4)
    picture = picture.resize((1280, 640), Image.Resampling.NEAREST)
    # The labels keep the details of the covers.
    for game, (x, y) in zip(GAMES, places):
        cover = Image.open(ROOT / game / "game/cover.png").convert("RGB")
        picture.paste(cover.resize((44 * 4, 33 * 4), Image.Resampling.LANCZOS), ((x + 6) * 4, (y + 15) * 4))
    picture.quantize(256, dither=Image.Dither.NONE).save(OUT / "banner.png", optimize=True)
    print(f"docs/images/banner.png: {(OUT / 'banner.png').stat().st_size // 1024} KB")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    banner()
    for settings in CLIPS:
        clip(*settings)
