"""Plays the three complete games in the window, at normal speed, and tells how smooth they were.

python3 measure.py [--frames 3000] [--mute] [--run "PREFIX"] [--program NAME] [GAME...]

It needs the folder made by pack.sh, nothing else than Python 3 and SDL2. The window fills the screen: do not touch the keyboard.
--program chooses between the programs of the folder: fablecart-window, or fablecart-isolated (../p12-isolated/pack.sh).
--run puts words before the program, for systems that do not find its libraries by themselves.
"""
import argparse
import json
import platform
import shlex
import statistics
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).parent
GAMES = ["voxel-strike", "small-time", "lantern-keep"]
BUDGET_MS = 1000 / 60


def play(game, args):
    report = HERE / "report.json"
    command = shlex.split(args.run) + [str(HERE / f"{args.program}-{platform.machine()}"), str(HERE / "games" / f"{game}.wasm")]
    command += ["--inputs", str(HERE / "games" / f"{game}.inputs"), "--frames", str(args.frames), "--report", str(report)]
    subprocess.run(command + (["--mute"] if args.mute else []), check=True)
    result = json.loads(report.read_text())
    report.unlink()
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("games", nargs="*", default=GAMES)
    parser.add_argument("--frames", type=int, default=3000)
    parser.add_argument("--mute", action="store_true")
    parser.add_argument("--run", default="")
    parser.add_argument("--program", default="fablecart-window")
    args = parser.parse_args()
    results = {"machine": platform.machine(), "window": {}}
    print(f"{'game':14}{'compute':>9}{'worst':>8}{'> 16.7':>8}{'draw':>7}{'pictures':>10}{'missed':>8}{'gaps':>6}{'sound':>8}")
    for game in args.games:
        seen = results["window"][game] = play(game, args)
        times, frames = seen["times"], len(seen["times"])
        missed = frames - len(seen["shown"])
        print(f"{game:14}{statistics.mean(times):7.2f}ms{max(times):6.0f}ms{sum(t > BUDGET_MS for t in times):8}{statistics.mean(seen['shows']):5.2f}ms"
              f"{len(seen['shown']):10}{missed:8}{seen['sound']['gaps']:6}{seen['sound']['waiting_ms']:6.0f}ms"
              + (f"   travel {statistics.mean(seen['travel']):.2f} ms, {max(seen['travel']):.1f} at worst, ready in {seen['ready_ms'] / 1000:.1f} s" if "travel" in seen else ""), flush=True)
        results["computer"] = seen["computer"]
    print(results.get("computer"), "one frame for each picture of the screen:", {g: r["follows_screen"] for g, r in results["window"].items()})
    (HERE / f"results-{platform.machine()}-{args.program}.json").write_text(json.dumps(results))


if __name__ == "__main__":
    sys.exit(main())
