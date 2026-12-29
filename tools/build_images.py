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
STRIKE = "prototypes/p8-agent/games/voxel-strike"
CITY = "prototypes/p8-agent/games/small-time"
VOXEL = "prototypes/p6-voxel/build/voxel-ts.wasm"

# (name, cartridge, inputs, first frame, last frame, step): one frame out of 4 is 15 pictures per second.
CLIPS = [
    ("voxel", VOXEL, "prototypes/p2-abi/tests/voxel.inputs", 200, 420, 4),
    ("voxel-strike", STRIKE + "/dist/voxel-strike.wasm", STRIKE + "/tests/win-and-restart.inputs", 4400, 4576, 4),
    ("small-time", CITY + "/dist/small-time.wasm", CITY + "/tests/win-and-restart.inputs", 4212, 4460, 4),
    ("planes", "prototypes/p3-typescript/build/planes.wasm", "prototypes/p2-abi/tests/planes.inputs", 410, 590, 4),
    ("shooter", "prototypes/p3-typescript/build/shooter-ts.wasm", "prototypes/p2-abi/tests/shooter.inputs", 20, 240, 4),
]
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


def shots(cart: str, inputs: str, frames: list[int]) -> list[Image.Image]:
    pictures = []
    rules = (ROOT / inputs).read_text().splitlines()
    if cart == VOXEL:
        # Button B switches to the smooth ground: these pictures only show the cubes.
        rules = [rule for rule in rules if not rule.endswith(" b")]
    for start in range(0, len(frames), BATCH):
        part = frames[start:start + BATCH]
        with tempfile.TemporaryDirectory() as folder:
            script = Path(folder) / "script.inputs"
            script.write_text("\n".join(rules) + "\n")
            subprocess.run([P2 / "target/release/headless", ROOT / cart, "--inputs", script, "--frames", str(part[-1] + 1),
                            "--shots", ",".join(map(str, part)), "--shots-dir", folder], check=True, capture_output=True)
            pictures += [Image.open(Path(folder) / f"frame-{frame:05}.png").convert("RGB") for frame in part]
    return pictures


def clip(name: str, cart: str, inputs: str, first: int, last: int, step: int) -> None:
    pictures = shots(cart, inputs, list(range(first, last, step)))
    # A game has 256 colors, like a GIF: one palette for the whole clip keeps the exact ones.
    colors = sorted({color for picture in pictures for _, color in picture.getcolors(1 << 17)})
    palette = Image.new("P", (1, 1))
    palette.putpalette([channel for color in colors[:256] for channel in color])
    frames = [picture.quantize(palette=palette, dither=Image.Dither.NONE) for picture in pictures]
    path = OUT / f"{name}.gif"
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=step * 1000 // 60, loop=0, optimize=False, disposal=1)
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


def cartridge(picture: Image.Image, label: Image.Image, x: int, y: int) -> None:
    draw = ImageDraw.Draw(picture)
    draw.rectangle([x - 1, y + 3, x + 56, y + 64], fill=INK)
    draw.rectangle([x + 3, y - 1, x + 52, y + 64], fill=INK)
    draw.rectangle([x, y + 4, x + 55, y + 60], fill=(86, 108, 134))
    draw.rectangle([x + 4, y, x + 51, y + 60], fill=(86, 108, 134))
    draw.rectangle([x + 4, y, x + 51, y + 1], fill=(148, 176, 194))
    for line in range(3):
        draw.rectangle([x + 14, y + 4 + line * 3, x + 41, y + 4 + line * 3], fill=(51, 60, 87))
    draw.rectangle([x + 5, y + 14, x + 50, y + 49], fill=INK)
    picture.paste(label.resize((44, 33), Image.Resampling.LANCZOS), (x + 6, y + 15))
    for pin in range(8):
        draw.rectangle([x + 9 + pin * 5, y + 55, x + 11 + pin * 5, y + 63], fill=(255, 205, 117))


def bubble(draw: ImageDraw.ImageDraw, x: int, y: int) -> None:
    """The player tells a game: the bubble points to the cartridge."""
    white = (244, 244, 244)
    draw.rectangle([x - 1, y + 1, x + 34, y + 18], fill=INK)
    draw.rectangle([x + 1, y - 1, x + 32, y + 20], fill=INK)
    draw.polygon([(x + 5, y + 19), (x + 5, y + 28), (x + 15, y + 19)], fill=INK)
    draw.rectangle([x, y + 2, x + 33, y + 17], fill=white)
    draw.rectangle([x + 2, y, x + 31, y + 19], fill=white)
    draw.polygon([(x + 7, y + 19), (x + 7, y + 25), (x + 13, y + 19)], fill=white)
    for dot in range(3):
        draw.rectangle([x + 7 + dot * 8, y + 8, x + 10 + dot * 8, y + 11], fill=(177, 62, 83))


def banner() -> None:
    scene, label = shots(VOXEL, "prototypes/p2-abi/tests/voxel.inputs", [204, 230])
    picture = scene.crop((0, 60, 320, 168))
    cartridge(picture, label, 20, 34)
    draw = ImageDraw.Draw(picture)
    bubble(draw, 52, 7)
    word(draw, "FABLECART", 92, 30, 4)
    picture = picture.resize((1280, 432), Image.Resampling.NEAREST)
    picture.quantize(256, dither=Image.Dither.NONE).save(OUT / "banner.png", optimize=True)
    print(f"docs/images/banner.png: {(OUT / 'banner.png').stat().st_size // 1024} KB")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    banner()
    for settings in CLIPS:
        clip(*settings)
