#!/usr/bin/env python3
"""Measures the speed of this computer with the trials and three complete games.

  python3 speed.py native                         without a window
  python3 speed.py browser chromium               in a browser, without a window either
  python3 speed.py browser firefox
  python3 speed.py openings firefox               opens a game many times: does it always start and go on?
  python3 speed.py window firefox                 plays the games at normal speed in a window: keep it in front

Every measure is done with and without counting the work, several times: the same frames are played, so the fastest
time of each frame is kept. Writes a table, and everything in results-NAME.json. See pack.sh for the files it needs.
"""
import argparse
import json
import os
import platform
import queue
import shutil
import statistics
import subprocess
import tempfile
import threading
import time
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
TRIAL_FRAMES = 60
WARM_UP = 10
GAMES = {"voxel-strike": 3000, "small-time": 3000, "lantern-keep": 3000}
# A new profile makes a browser download and store many things: it would be measured with the game.
CHROMIUM_QUIET = ["--no-first-run", "--disable-background-networking", "--disable-component-update", "--disable-sync"]
FIREFOX_SETTINGS = """user_pref("media.volume_scale", "0.0");
user_pref("privacy.reduceTimerPrecision", false);
user_pref("media.autoplay.default", 0);
user_pref("browser.shell.checkDefaultBrowser", false);
user_pref("datareporting.policy.dataSubmissionEnabled", false);
user_pref("app.normandy.enabled", false);
user_pref("services.settings.server", "data:,#remote-settings-dummy/v1");
user_pref("media.gmp-manager.updateEnabled", false);
user_pref("media.gmp-provider.enabled", false);
user_pref("browser.safebrowsing.malware.enabled", false);
user_pref("browser.safebrowsing.phishing.enabled", false);
user_pref("browser.safebrowsing.downloads.enabled", false);
user_pref("extensions.update.enabled", false);
user_pref("extensions.getAddons.cache.enabled", false);
user_pref("browser.newtabpage.enabled", false);
user_pref("browser.sessionstore.resume_from_crash", false);
user_pref("toolkit.startup.max_resumed_crashes", -1);
user_pref("toolkit.telemetry.enabled", false);
user_pref("network.captive-portal-service.enabled", false);
user_pref("network.connectivity-service.enabled", false);
"""


def trials():
    lines = (HERE / "trials.txt").read_text().splitlines()
    return [(name, int(times)) for name, times in (line.split() for line in lines if line and not line.startswith("#"))]


def warm_up():
    """Small computers slow down when they have nothing to do, and take a moment to come back."""
    end = time.monotonic() + 2
    while time.monotonic() < end:
        pass


def play_native(cart, frames, inputs, counted):
    with tempfile.TemporaryDirectory() as folder:
        command = [HERE / f"headless-{platform.machine()}", HERE / "games" / cart, "--frames", str(frames)]
        command += ["--points", f"{folder}/points", "--times", f"{folder}/times"]
        command += ["--inputs", HERE / "games" / inputs] if inputs else []
        command += [] if counted else ["--uncounted"]
        warm_up()
        run = subprocess.run(command, capture_output=True, text=True)
        if run.returncode:
            raise SystemExit(run.stderr)
        points, times = ([float(line) for line in Path(folder, name).read_text().split()] for name in ("points", "times"))
        return points, [time / 1000 for time in times]


class Browser:
    """A server for the page of the console, and a new browser for each measure."""

    def __init__(self, program, options):
        self.program, self.options, self.answers = program, options, queue.Queue()
        answers = self.answers

        class Handler(SimpleHTTPRequestHandler):
            def translate_path(self, path):
                path = path.split("?")[0]
                for prefix, folder in (("/games/", HERE / "games"), ("/tests/", HERE / "games")):
                    if path.startswith(prefix):
                        return str(folder / Path(path).name)
                return super().translate_path(path)

            def end_headers(self):
                # Lets the page read the time precisely.
                self.send_header("Cross-Origin-Opener-Policy", "same-origin")
                self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
                self.send_header("Cache-Control", "no-store")
                super().end_headers()

            def do_POST(self):
                answers.put(json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
                self.send_response(204)
                self.end_headers()

            def log_message(self, *_):
                pass

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), lambda *a: Handler(*a, directory=str(HERE / "web")))
        self.profile = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def play(self, cart, frames, inputs, counted):
        answer = self.open(cart, f"&frames={frames}" + (f"&inputs={inputs}" if inputs else "") + ("" if counted else "&uncounted=1"))
        return answer["points"], answer["times"]

    def open(self, cart, query, hidden=True, patience=600):
        url = f"http://127.0.0.1:{self.server.server_port}/?cart=/games/{cart}{query}"
        headless = ["--headless"] if hidden else []
        profile = self.profile.name
        if "firefox" in Path(self.program).name:
            Path(profile, "user.js").write_text(FIREFOX_SETTINGS)
            command = [self.program, *headless, "--no-remote", "--profile", profile, *self.options, url]
        else:
            command = [self.program, *headless, "--mute-audio", "--autoplay-policy=no-user-gesture-required", *CHROMIUM_QUIET, f"--user-data-dir={profile}", *self.options, url]
        browser = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        try:
            answer = self.answers.get(timeout=patience)
        finally:
            os.killpg(browser.pid, 15)
            try:
                browser.wait(timeout=20)
            except subprocess.TimeoutExpired:
                os.killpg(browser.pid, 9)
                browser.wait()
        if not answer["ok"]:
            raise SystemExit(answer["message"])
        self.agent = answer["agent"]
        return answer


def measure(play, cart, frames, inputs, repeats):
    """Points of each frame, then its best time with and without counting. Turn by turn: a slow moment touches both."""
    best = {}
    for turn in range(repeats):
        for counted in (True, False) if turn % 2 == 0 else (False, True):
            points, times = play(cart, frames, inputs, counted)
            best[counted] = [min(pair) for pair in zip(best.get(counted, times), times)]
            if counted:
                work = points
    return work, best[True], best[False]


def watch(browser):
    """What a player would see: the games at normal speed, in a window."""
    print(f"{'game':22}{'seconds':>9}{'expected':>9}{'pictures':>10}{'missed':>8}{'longest wait':>14}{'computing':>11}{'showing':>9}  follows the screen")
    results = {}
    # The first game is played twice: the first time fills the profile and is not counted.
    first = next(iter(GAMES))
    browser.open(f"{first}.wasm", f"&live=1200&inputs={first}.inputs", hidden=False)
    for name, frames in GAMES.items():
        answer = browser.open(f"{name}.wasm", f"&live={frames}&inputs={name}.inputs", hidden=False)
        shown = answer["shown"]
        waits = [after - before for before, after in zip(shown, shown[1:])]
        seconds = (shown[-1] - shown[0]) / 1000
        missed = len(answer["times"]) - len(shown)
        print(f"{name:22}{seconds:9.1f}{frames / 60:9.1f}{len(shown):10}{missed:8}{max(waits):11.0f} ms"
              f"{statistics.mean(answer['times']):8.2f} ms{statistics.mean(answer['shows']):6.2f} ms  {answer.get('followsScreen')}")
        results[name] = {key: answer[key] for key in ("times", "shows", "shown", "sound", "followsScreen")}
    return {"window": results}


def openings(browser, times=12):
    """A game that stays still now and then: seen once in three with Firefox on the uConsole."""
    name = list(GAMES)[-1]
    stuck = 0
    for turn in range(times):
        try:
            browser.open(f"{name}.wasm", f"&live=600&inputs={name}.inputs", hidden=False, patience=60)
            print(f"{turn + 1}: played to the end")
        except queue.Empty:
            stuck += 1
            print(f"{turn + 1}: STUCK")
    print(f"{stuck} stuck out of {times}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("host", choices=["native", "browser", "openings", "window"])
    parser.add_argument("program", nargs="?", help="the browser")
    parser.add_argument("--name", help="name of the results")
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--option", action="append", default=[], help="given to the browser")
    args = parser.parse_args()
    if args.host == "native":
        # A single core, for this command and those it starts: moving from one to another costs time.
        os.sched_setaffinity(0, {max(os.sched_getaffinity(0))})
    browser = None
    if args.host != "native":
        program = shutil.which(args.program or "chromium")
        if not program:
            raise SystemExit(f"{args.program or 'chromium'} was not found")
        browser = Browser(program, args.option)
    play = browser.play if browser else play_native

    if args.host == "openings":
        openings(browser)
        return
    if args.host == "window":
        write(args, browser, watch(browser))
        return
    listed = trials()
    work, counted, plain = measure(play, "speed.wasm", TRIAL_FRAMES * len(listed), None, args.repeats)
    results = {"trials": {}, "games": {}}
    for index, (name, times) in enumerate(listed):
        kept = slice(index * TRIAL_FRAMES + WARM_UP, (index + 1) * TRIAL_FRAMES)
        points, slow, fast = (statistics.median(values[kept]) for values in (work, counted, plain))
        results["trials"][name] = {"times": times, "points": points, "counted_ms": slow, "plain_ms": fast}
    empty = results["trials"]["empty"]["plain_ms"]
    print(f"{'trial':22}{'ms a frame':>12}{'ns each time':>14}{'points':>12}{'counting':>10}")
    for name, trial in results["trials"].items():
        alone = trial["plain_ms"] - (0 if name == "empty" else empty)
        cost = (trial["counted_ms"] / trial["plain_ms"] - 1) * 100
        print(f"{name:22}{trial['plain_ms']:12.3f}{alone * 1e6 / trial['times']:14.1f}{trial['points']:12.0f}{cost:+9.1f}%")

    print(f"\n{'game':22}{'average':>12}{'slowest':>12}{'over 16.7':>12}{'points':>12}{'counting':>10}")
    for name, frames in GAMES.items():
        work, counted, plain = measure(play, f"{name}.wasm", frames, f"{name}.inputs", args.repeats)
        results["games"][name] = {"points": work, "counted_ms": counted, "plain_ms": plain}
        late = sum(time > 1000 / 60 for time in counted)
        cost = (sum(counted) / sum(plain) - 1) * 100
        print(f"{name:22}{statistics.mean(counted):12.3f}{max(counted):12.3f}{late:12}{statistics.mean(work):12.0f}{cost:+9.1f}%")

    write(args, browser, results)


def write(args, browser, results):
    results["machine"] = {"system": platform.machine(), "browser": browser and browser.agent}
    name = args.name or "-".join(filter(None, [platform.machine(), args.host, browser and Path(browser.program).name]))
    (HERE / f"results-{name}.json").write_text(json.dumps(results))


main()
