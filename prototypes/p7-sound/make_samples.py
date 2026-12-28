#!/usr/bin/env python3
"""Writes the WAV samples of the sound room. They are computed, so nobody else's recording is involved."""
import math
import random
import struct
import wave
from pathlib import Path

RATE = 32000
OUT = Path(__file__).parent / "game"


def write(name: str, values: list[float]) -> None:
    peak = max(abs(v) for v in values)
    with wave.open(str(OUT / name), "wb") as file:
        file.setparams((1, 2, RATE, 0, "NONE", ""))
        file.writeframes(b"".join(struct.pack("<h", round(v / peak * 32000)) for v in values))


def kick() -> list[float]:
    phase, values = 0.0, []
    for i in range(int(RATE * 0.28)):
        t = i / RATE
        phase += 2 * math.pi * (45 + 130 * math.exp(-t * 35)) / RATE
        values.append(math.sin(phase) * math.exp(-t * 14))
    return values


def snare(noise: random.Random) -> list[float]:
    values = []
    for i in range(int(RATE * 0.22)):
        t = i / RATE
        values.append(noise.uniform(-1, 1) * math.exp(-t * 22) + 0.7 * math.sin(2 * math.pi * 185 * t) * math.exp(-t * 30))
    return values


def pluck(noise: random.Random) -> list[float]:
    """A plucked string tuned to C4: a burst of noise that goes round and loses its high notes."""
    length = RATE / 261.626 - 0.5
    string = [noise.uniform(-1, 1) for _ in range(int(length) + 2)]
    values = []
    for _ in range(int(RATE * 1.4)):
        whole, part = int(length), length - int(length)
        late = string[-whole] * (1 - part) + string[-whole - 1] * part
        later = string[-whole - 1] * (1 - part) + string[max(-whole - 2, -len(string))] * part
        string.append(0.4985 * (late + later))
        values.append(string[-1])
    return [v * min(1, (len(values) - i) / 2000) for i, v in enumerate(values)]


source = random.Random(7)
write("kick.wav", kick())
write("snare.wav", snare(source))
write("pluck.wav", pluck(source))
