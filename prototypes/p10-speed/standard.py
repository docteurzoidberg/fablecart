#!/usr/bin/env python3
"""Fills the scenes of demos/benchmark, the standard game: finds how many things give a chosen load to each one.

Writes the amounts of the demo itself, for a load of 95 percent, and build/speed-standard.wasm: the same scenes alone, at several loads.
A computer that shows every picture up to 100 percent plays every game that stays under it. Points are the same on every machine, so
this can run on any computer. Run it again when the costs or the limit change, then demos/build.sh.
"""
import shutil
import subprocess
from pathlib import Path

from full import AIM, BUILD, HELD, HERE, full_load, points

GAME = HERE / "../../demos/benchmark/game"
SCENES = ("platforms", "swarm", "race", "flight", "paths")
LOADS = (0.8, 1.0, 1.2, 1.4, 1.6)
SAMPLES = (1, 100, 200, 400, 800, 1600, 3200)


def amounts(parts, pages):
    lines = "".join(f'  {{ name: "{name}", count: {count} }},\n' for name, count in parts)
    return f"""// How many things each scene of the speed part holds. Made by prototypes/p10-speed/standard.py.
import type {{ SceneName }} from "./scenes.ts";

/** Pages that call every function of the console come first. */
export const WITH_PAGES = {str(pages).lower()};
/** Frames of each scene. */
export const LENGTH = {HELD};
export const AMOUNTS: readonly {{ name: SceneName; count: number }}[] = [
{lines}];
"""


def build(parts, cart):
    folder = BUILD / "standard"
    shutil.rmtree(folder, ignore_errors=True)
    shutil.copytree(GAME, folder)
    (folder / "src/amounts.ts").write_text(amounts(parts, False))
    subprocess.run([HERE / "../p3-typescript/cart.sh", folder, cart, "--libraries", HERE / "../p6-voxel/build/libraries"], check=True)


def heaviest(parts, cart):
    """Heaviest frame of each part, as a load."""
    build(parts, cart)
    return [max(frames) / full_load() for frames in points(cart, parts, HELD)]


def main():
    cart = BUILD / "standard-samples.wasm"
    parts = [(scene, count) for scene in SCENES for count in SAMPLES]
    measured = dict(zip(parts, heaviest(parts, cart)))

    def count_for(scene, load):
        for low, high in zip(SAMPLES, SAMPLES[1:]):
            before, after = measured[scene, low], measured[scene, high]
            if before <= load < after:
                return int(low + (high - low) * (load - before) / (after - before))
        raise SystemExit(f"{scene}: no amount gives a load of {load}: from {measured[scene, SAMPLES[0]]:.2f} to {measured[scene, SAMPLES[-1]]:.2f}")

    # The work does not grow evenly between two samples: comes closer by measuring again.
    wanted = [(scene, load) for load in (AIM, *LOADS) for scene in SCENES]
    counts = [count_for(scene, load) for scene, load in wanted]
    for _ in range(6):
        parts = [(scene, count) for (scene, _), count in zip(wanted, counts)]
        reached = heaviest(parts, cart)
        empty = [measured[scene, SAMPLES[0]] for scene, _ in wanted]
        good = [load * 0.96 <= got <= load for (_, load), got in zip(wanted, reached)]
        if all(good):
            break
        print("not there yet:", ", ".join(f"{scene} {got * 100:.0f}% for {load * 100:.0f}%" for (scene, load), got, fine in zip(wanted, reached, good) if not fine))
        counts = [count if fine else max(1, int(count * (load * 0.99 - least) / (got - least)))
                  for (_, load), count, got, least, fine in zip(wanted, counts, reached, empty, good)]
    else:
        raise SystemExit("no amounts found")
    for (scene, load), count, got in zip(wanted, counts, reached):
        print(f"{scene:12}{count:6} for {load * 100:4.0f}%: {got * 100:6.1f}%")
    parts = [(scene, count) for (scene, _), count in zip(wanted, counts)]
    (GAME / "src/amounts.ts").write_text(amounts(parts[:len(SCENES)], True))
    build(parts[len(SCENES):], BUILD / "speed-standard.wasm")
    (BUILD / "standard.txt").write_text("".join(f"{name} {count}\n" for name, count in parts[len(SCENES):]))


main()
