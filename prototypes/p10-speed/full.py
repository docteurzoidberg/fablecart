#!/usr/bin/env python3
"""Writes the lists of the full trials: the same work as trials.txt and trials-ts.txt, repeated until a frame holds 95% of
what the console allows. Points are the same on every machine, so this can run on any computer.

The curve lists do a few of these trials at several loads, to find the load from which pictures come late. The jump list goes from
a rest to a heavy load at once: the processor of a small computer may take seconds to become fast again.

Trials that a limit of the console stops earlier (512 sprites, 16 voices, 4 planes) keep the most they can do.

"full.py check" verifies the cartridges made from the lists, and writes the load of each trial in loads.json.
"""
import json
import re
import statistics
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
BUILD = HERE / "build"
FABLECART = HERE / "../../software/target/release/fablecart"
# Frames of a trial: in the lists as written, then in those made here.
SHORT, HELD, WARM_UP = 120, 600, 10
AIM = 0.95
CURVE = {"trials.txt": ("integers", "read_objects", "rect_320x240", "sprite_turned_64x64", "voxel_cubes"), "trials-ts.txt": ("ts_loop", "ts_objects")}
CURVE_LOADS = (0.8, 1.0, 1.2, 1.4, 1.6)
JUMP, JUMP_LOADS = ("integers", "sprite_turned_64x64", "voxel_cubes"), (0.5, 0.75, 1.0)
MOST = {"sprite": 512, "plane": 4, "sound": 16}
MADE = {"speed-full.wasm": "full.txt", "speed-ts-full.wasm": "full-ts.txt", "speed-curve.wasm": "curve.txt", "speed-ts-curve.wasm": "curve-ts.txt", "speed-jump.wasm": "jump.txt", "speed-standard.wasm": "standard.txt"}


def read(path):
    lines = path.read_text().splitlines()
    return [(name, int(times)) for name, times in (line.split() for line in lines if line and not line.startswith("#"))]


def points(cart, trials, frames):
    """The points of each frame, trial by trial."""
    subprocess.run([FABLECART, "run", cart, "--frames", str(frames * len(trials)), "--points", BUILD / "points"], check=True, stdout=subprocess.DEVNULL)
    values = [int(line) for line in (BUILD / "points").read_text().split()]
    return [values[i * frames + WARM_UP:(i + 1) * frames] for i in range(len(trials))]


def full_load():
    source = (HERE / "../../software/core/src/work.rs").read_text()
    return int(re.search(r"FULL_LOAD: u64 = ([\d_]+);", source)[1].replace("_", ""))


def check(full):
    loads = {}
    for cart, listed in MADE.items():
        trials = read(BUILD / listed)
        worked = points(BUILD / cart, trials, HELD)
        loads[cart] = [statistics.median(frames) / full for frames in worked]
        if listed.startswith("full"):
            for (name, times), frames in zip(trials, worked):
                print(f"{name:22}{times:10}{max(frames) / full * 100:8.1f}%")
                assert max(frames) <= full, f"{name} goes over the limit"
    (BUILD / "loads.json").write_text(json.dumps(loads))


def main():
    full = full_load()
    if sys.argv[1:] == ["check"]:
        check(full)
        return
    for cart, listed, target in (("speed.wasm", "trials.txt", "full.txt"), ("speed-ts.wasm", "trials-ts.txt", "full-ts.txt")):
        trials = read(HERE / listed)
        # The heaviest frame: a full trial must stay under the limit all the time.
        worked = {name: (times, max(frames)) for (name, times), frames in zip(trials, points(BUILD / cart, trials, SHORT))}
        empty = next(iter(worked.values()))[1]

        def repeated(name, load):
            times, total = worked[name]
            wanted = max(1, int(times * (full * load - empty) / (total - empty)))
            return f"{name} {min(wanted, MOST.get(name.split('_')[0], wanted) if load == AIM else wanted)}\n"

        (BUILD / target).write_text("".join(repeated(name, AIM) for name in list(worked)[1:]))
        (BUILD / target.replace("full", "curve")).write_text("".join(repeated(name, load) for load in CURVE_LOADS for name in CURVE[listed]))
        if listed == "trials.txt":
            (BUILD / "jump.txt").write_text("".join("empty 1\n" + repeated(name, load) for load in JUMP_LOADS for name in JUMP))


if __name__ == "__main__":
    main()
