#!/usr/bin/env python3
"""The picture that comes from the isolated process must be the one of the host without a window. Needs software/ built."""
import os, struct, subprocess, sys, tempfile, zlib
from pathlib import Path

HERE = Path(__file__).parent
GAMES = HERE / "../../games"
RECORDS = {"voxel-strike": "win-and-restart", "small-time": "win-and-restart", "lantern-keep": "friend_victory"}
FRAMES = 700


def pixels(png):
    """RGB of a PNG file of 8 bits, with or without a palette or an alpha channel."""
    data, at, chunks = png.read_bytes(), 8, {}
    while at < len(data):
        size, kind = struct.unpack(">I4s", data[at:at + 8])
        chunks[kind] = chunks.get(kind, b"") + data[at + 8:at + 8 + size]
        at += size + 12
    width, height, _, color = struct.unpack(">IIBB", chunks[b"IHDR"][:10])
    channels = {2: 3, 3: 1, 6: 4}[color]
    raw, rows, before = zlib.decompress(chunks[b"IDAT"]), [], bytes(width * channels)
    for y in range(height):
        start = y * (width * channels + 1)
        method, row = raw[start], bytearray(raw[start + 1:start + 1 + width * channels])
        for i in range(len(row)):
            a, b, c = row[i - channels] if i >= channels else 0, before[i], before[i - channels] if i >= channels else 0
            p = a + b - c
            near = min((abs(p - a), 0, a), (abs(p - b), 1, b), (abs(p - c), 2, c))[2]
            row[i] = (row[i] + [0, a, b, (a + b) // 2, near][method]) & 255
        rows.append(before := bytes(row))
    flat = b"".join(rows)
    if color == 3:
        return b"".join(chunks[b"PLTE"][i * 3:i * 3 + 3] for i in flat)
    return b"".join(flat[i:i + 3] for i in range(0, len(flat), channels))


failed = 0
quiet = os.environ | {"SDL_VIDEO_DRIVER": "dummy", "SDL_AUDIO_DRIVER": "dummy"}
with tempfile.TemporaryDirectory() as folder:
    raw, png = Path(folder, "picture.raw"), Path(folder, "picture.png")
    for game, record in RECORDS.items():
        play = [GAMES / game / f"dist/{game}.wasm", "--inputs", GAMES / game / f"tests/{record}.inputs", "--frames", str(FRAMES)]
        subprocess.run([HERE / "target/release/fablecart-isolated", *play, "--mute", "--picture", raw], check=True, env=quiet)
        subprocess.run([HERE / "../../software/target/release/fablecart", "run", *play, "--png", png], check=True, capture_output=True)
        rgba = raw.read_bytes()
        same = b"".join(rgba[i:i + 3] for i in range(0, len(rgba), 4)) == pixels(png)
        failed += not same
        print("PASS" if same else "FAIL", f" {game}: same picture at frame {FRAMES}")
sys.exit(bool(failed))
