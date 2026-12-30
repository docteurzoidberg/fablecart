#!/usr/bin/env python3
"""Makes the pictures of the menu mockups from the real games: covers, and saved states. Needs Pillow and the built games.

    python3 prototypes/p14-menus/make_pictures.py
"""
import subprocess
import tempfile
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
GAME = HERE / "menu-lab/game"
FABLECART = ROOT / "software/target/release/fablecart"

# Name, folder, then for each picture: inputs and frame. A game with a cover has its states only.
GAMES = [
    ("lantern", "games/lantern-keep", "solo_victory", [900, 2600, 4400]),
    ("time", "games/small-time", "tour", [900, 3000, 5200]),
    ("strike", "games/voxel-strike", "win-and-restart", [1500, 2000, 4000]),
    ("rock", "demos/rock-shooter", "one-game", [500]),
    ("airship", "demos/airship", "player", [60]),
    ("living", "demos/living-colors", "one-day", [690]),
    ("flight", "demos/voxel-flight", "flight", [90]),
]
SIZES = {"l": (160, 120), "c": (128, 96), "m": (96, 72), "s": (56, 42)}
# Entries 1 to 36 belong to the interface.
COLORS = 216


def shots(folder: str, inputs: str, frames: list[int]) -> list[Image.Image]:
    with tempfile.TemporaryDirectory() as out:
        subprocess.run([FABLECART, "run", ROOT / folder / f"dist/{Path(folder).name}.wasm", "--inputs", ROOT / folder / f"tests/{inputs}.inputs", "--frames", str(frames[-1] + 1),
                        "--shots", ",".join(map(str, frames)), "--shots-dir", out], check=True, capture_output=True)
        return [Image.open(Path(out) / f"frame-{frame:05}.png").convert("RGB") for frame in frames]


def main() -> None:
    parts: list[tuple[str, Image.Image]] = []
    for name, folder, inputs, frames in GAMES:
        pictures = shots(folder, inputs, frames)
        cover = ROOT / folder / "game/cover.png"
        kept = {f"{name}": Image.open(cover).convert("RGB") if cover.exists() else pictures[0]}
        if cover.exists():
            kept |= {f"{name}{number}": picture for number, picture in enumerate(pictures, 1)}
        for kind, light in (("play", 1.0), ("dark", 0.36)):
            picture = pictures[0].point(lambda value: round(value * light))
            # An image of the console has at most 256 pixels per side: two halves.
            parts += [(f"{name}.{kind}{half}", picture.crop((half * 160, 0, half * 160 + 160, 240))) for half in (0, 1)]
        for key, picture in kept.items():
            parts += [(f"{key}.{letter}", picture.resize(size, Image.Resampling.BOX if size[0] == 160 else Image.Resampling.LANCZOS)) for letter, size in SIZES.items()]

    # Shelves of pictures, the highest first.
    parts.sort(key=lambda part: (-part[1].height, part[0]))
    places, x, y, high = [], 0, 0, 0
    for _, picture in parts:
        if x + picture.width > 1280:
            x, y, high = 0, y + high, 0
        places.append((x, y))
        x, high = x + picture.width, max(high, picture.height)
    sheet = Image.new("RGB", (1280, y + high))
    for (_, picture), place in zip(parts, places):
        sheet.paste(picture, place)
    sheet.quantize(COLORS, method=Image.Quantize.MEDIANCUT, kmeans=2, dither=Image.Dither.NONE).convert("RGB").save(GAME / "assets/sheets/pictures.png", optimize=True)

    lines = [f"image pictures.{name.replace('.', '-')} at={x},{y} size={picture.width}x{picture.height}" for (name, picture), (x, y) in zip(parts, places)]
    (GAME / "pictures-sprites.txt").write_text("# Made by ../../make_pictures.py\nsheet pictures file=assets/sheets/pictures.png\n" + "\n".join(lines) + "\n")
    print(f"{len(parts)} pictures, {sheet.width}x{sheet.height}")


if __name__ == "__main__":
    main()
