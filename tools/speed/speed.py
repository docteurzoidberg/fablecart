#!/usr/bin/env python3
"""Measures the speed of this computer with the trials and three complete games.

  python3 speed.py standard native                the standard game, in a window: up to which load does this computer show every picture?
  python3 speed.py standard                       the same without a window: how many times faster than needed is this computer?
  python3 speed.py native                         without a window
  python3 speed.py browser chromium               in a browser, without a window either
  python3 speed.py browser firefox
  python3 speed.py curve chromium                 a few trials at more and more load: from which one are pictures late?
  python3 speed.py jump chromium                  from a rest to a heavy load at once
  python3 speed.py window|full|curve|jump native  the same without a browser, in the window of the console
  python3 speed.py openings firefox               opens a game many times: does it always start and go on?
  python3 speed.py window firefox                 plays the games at normal speed in a window: keep it in front
  python3 speed.py full chromium                  the same with trials that nearly fill a frame: none may be late

Every measure is done with and without counting the work, several times: the same frames are played, so the fastest
time of each frame is kept. Writes a table, and everything in results-NAME.json. 
On the computer of the sources: tools/check.sh, tools/build_archive.py for the Linux systems to measure, then tools/speed/build.sh and tools/speed/pack.sh. The folder that
the last one makes is copied to the computer to measure, which only needs Python 3, and a browser for the measures in a page. trials.txt and trials-ts.txt say how many
times each trial does its work; full.py repeats it until a frame is nearly full; standard.py fills the scenes of demos/benchmark, to run again when a cost or the limit changes.

On a small computer, keep the screen awake and the power plugged in, and the window in front: many slow down their processor otherwise.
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
PROGRAMS = HERE / platform.machine()
TRIAL_FRAMES = 120
WARM_UP = 10
# Trials at normal speed last longer: a processor may change its speed only every few seconds, 6.4 on the uConsole. Their work is
# measured once it is settled; late pictures before that are counted apart.
HELD_FRAMES, SETTLED = 600, 480
# A cartridge and its list, for each language.
TRIALS = {"speed.wasm": "trials.txt", "speed-ts.wasm": "trials-ts.txt"}
FULL = {"speed-full.wasm": "full.txt", "speed-ts-full.wasm": "full-ts.txt"}
CURVE = {"speed-curve.wasm": "curve.txt", "speed-ts-curve.wasm": "curve-ts.txt"}
JUMP = {"speed-jump.wasm": "jump.txt"}
STANDARD = {"speed-standard.wasm": "standard.txt"}
FRAME_MS = 1000 / 60
# Longer than this between two pictures: the player waited for one.
LATE_MS = 25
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


def trials(name):
    lines = (HERE / name).read_text().splitlines()
    return [(name, int(times)) for name, times in (line.split() for line in lines if line and not line.startswith("#"))]


class Machine:
    """Reads the speed and the temperature of the processor during a measure, where Linux gives them."""

    SPEEDS = sorted(Path("/sys/devices/system/cpu").glob("cpu[0-9]*/cpufreq/scaling_cur_freq"))
    HEAT = Path("/sys/class/thermal/thermal_zone0/temp")

    def __enter__(self):
        self.mhz, self.degrees, self.stopped = [], [], threading.Event()
        self.started, self.times = time.monotonic(), []
        self.thread = threading.Thread(target=self.watch, daemon=True)
        self.thread.start()
        return self

    def watch(self):
        while not self.stopped.wait(0.1):
            if self.SPEEDS:
                self.times.append(time.monotonic() - self.started)
                self.mhz.append(max(int(path.read_text()) for path in self.SPEEDS) / 1000)
            if self.HEAT.exists():
                self.degrees.append(int(self.HEAT.read_text()) / 1000)

    def __exit__(self, *_):
        self.lasted = time.monotonic() - self.started
        self.stopped.set()
        self.thread.join()

    def between(self, begin, end):
        """Average speed between two moments, in seconds since the start."""
        return statistics.mean([mhz for at, mhz in zip(self.times, self.mhz) if begin <= at < end] or [0])

    def summary(self):
        return {"mhz": statistics.mean(self.mhz) if self.mhz else None, "degrees": max(self.degrees, default=None)}


def warm_up():
    """Small computers slow down when they have nothing to do, and take a moment to come back."""
    end = time.monotonic() + 2
    while time.monotonic() < end:
        pass


def play_native(cart, frames, inputs, counted):
    with tempfile.TemporaryDirectory() as folder:
        command = [PROGRAMS / "fablecart", "run", HERE / "games" / cart, "--frames", str(frames)]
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

    def replay(self, cart, frames, inputs=None):
        """Plays at normal speed in a window. A late picture comes after the work that delayed it."""
        answer = self.open(cart, f"&live={frames}" + (f"&inputs={inputs}" if inputs else ""), hidden=False)
        kept = {key: answer[key] for key in ("times", "shows", "shown", "upTo", "sound", "followsScreen")}
        return kept | {"waits": list(zip(answer["upTo"], answer["shown"], answer["shown"][1:]))}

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


class Window:
    """The window of the console, on the whole screen."""

    program, agent = "window", None

    def replay(self, cart, frames, inputs=None):
        """The time of a picture is taken once it is on the screen: after the work that delayed it."""
        with tempfile.TemporaryDirectory() as folder:
            report = Path(folder, "report.json")
            command = [str(PROGRAMS / "fablecart-window"), str(HERE / "games" / cart)]
            command += ["--mute", "--fullscreen", "--frames", str(frames), "--report", str(report)] + (["--inputs", str(HERE / "games" / inputs)] if inputs else [])
            subprocess.run(command, check=True, stderr=None if self.agent is None else subprocess.DEVNULL)
            answer = json.loads(report.read_text())
        self.agent = answer["computer"]
        kept = {"times": answer["times"], "shows": answer["shows"], "shown": answer["shown"], "upTo": answer["up_to"], "sound": answer["sound"]}
        return kept | {"followsScreen": answer["follows_screen"], "waits": list(zip(answer["up_to"][1:], answer["shown"], answer["shown"][1:]))}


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
    browser.replay(f"{first}.wasm", 1200, f"{first}.inputs")
    for name, frames in GAMES.items():
        with Machine() as machine:
            answer = browser.replay(f"{name}.wasm", frames, f"{name}.inputs")
        shown = answer["shown"]
        waits = [after - before for before, after in zip(shown, shown[1:])]
        seconds = (shown[-1] - shown[0]) / 1000
        missed = len(answer["times"]) - len(shown)
        print(f"{name:22}{seconds:9.1f}{frames / 60:9.1f}{len(shown):10}{missed:8}{max(waits):11.0f} ms"
              f"{statistics.mean(answer['times']):8.2f} ms{statistics.mean(answer['shows']):6.2f} ms  {answer.get('followsScreen')}  {machine.summary()}")
        results[name] = answer | machine.summary()
    return {"window": results}


def watch_trials(browser, carts):
    """Heavy trials, at normal speed in a window. Their loads come from full.py."""
    loads = json.loads((HERE / "loads.json").read_text())
    print(f"{'trial':22}{'load':>7}{'usual':>9}{'slow':>9}{'slowest':>9}{'showing':>9}{'late':>6}{'late at first':>15}{'full load would be':>20}{'MHz':>7}")
    results = {}
    first = next(iter(GAMES))
    browser.replay(f"{first}.wasm", 1200, f"{first}.inputs")
    for cart, listed in carts.items():
        played = trials(listed)
        with Machine() as machine:
            answer = browser.replay(cart, HELD_FRAMES * len(played))
        for index, ((name, times), load) in enumerate(zip(played, loads[cart])):
            start = index * HELD_FRAMES
            begin, end = start + SETTLED, start + HELD_FRAMES
            spent = sorted(answer["times"][begin:end])
            shows = [show for show, last in zip(answer["shows"], answer["upTo"]) if begin < last <= end]
            late = [last for last, before, after in answer["waits"] if start + WARM_UP < last <= end and after - before > LATE_MS]
            settled = sum(last > begin for last in late)
            usual, slow = statistics.median(spent), spent[len(spent) * 95 // 100]
            shown = statistics.median(shows)
            # A program takes seconds to start on a small computer, and none to stop: its last picture is the end of the measure.
            when = [machine.lasted + (at - answer["shown"][-1]) / 1000 for at, last in zip(answer["shown"], answer["upTo"]) if begin < last <= end]
            mhz = machine.between(when[0], when[-1])
            print(f"{name:22}{load * 100:6.0f}%{usual:9.2f}{slow:9.2f}{spent[-1]:9.2f}{shown:9.2f}{settled:6}{len(late) - settled:15}{usual / load:17.1f} ms{mhz:7.0f}")
            # A curve has the same trial several times.
            results[f"{index} {name}"] = {"times": times, "load": load, "usual_ms": usual, "slow_ms": slow, "slowest_ms": spent[-1], "show_ms": shown, "late": settled, "late_first": len(late) - settled, "mhz": mhz}
        print(f"{cart}: {machine.summary()}, follows the screen: {answer['followsScreen']}", flush=True)
        results[cart] = machine.summary() | {"seconds": machine.times, "speeds": machine.mhz}
    if carts in (CURVE, STANDARD):
        print(f"\n{'load':>5}{'late':>7}")
        measured = [trial for trial in results.values() if "load" in trial]
        for load in sorted({round(trial["load"], 1) for trial in measured}):
            late = [trial["late"] for trial in measured if round(trial["load"], 1) == load]
            print(f"{load * 100:4.0f}%{sum(late) / len(late) / (HELD_FRAMES - SETTLED) * 100:6.1f}%")
    return {"trials": results}


def compute_standard(repeats):
    """The standard game without a window: only what the processor does, to compare two computers."""
    (cart, listed), = STANDARD.items()
    played, loads = trials(listed), json.loads((HERE / "loads.json").read_text())[cart]
    _, times, _ = measure(play_native, cart, HELD_FRAMES * len(played), None, repeats)
    results = {}
    print(f"{'scene':22}{'load':>7}{'usual':>9}{'slow':>9}{'full load would be':>20}")
    for index, ((name, count), load) in enumerate(zip(played, loads)):
        spent = sorted(times[index * HELD_FRAMES + WARM_UP:(index + 1) * HELD_FRAMES])
        usual, slow = statistics.median(spent), spent[len(spent) * 95 // 100]
        print(f"{name:22}{load * 100:6.0f}%{usual:9.2f}{slow:9.2f}{usual / load:17.1f} ms")
        results[f"{index} {name}"] = {"times": count, "load": load, "usual_ms": usual, "slow_ms": slow}
    full = statistics.mean(trial["usual_ms"] / trial["load"] for trial in results.values())
    print(f"a full load takes {full:.1f} ms on average: this computer could do {FRAME_MS / full:.1f} times what the console allows")
    return {"trials": results, "full_load_ms": full}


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
    parser.add_argument("host", choices=["native", "browser", "openings", "window", "full", "curve", "jump", "standard"])
    parser.add_argument("program", nargs="?", help="the browser, or native")
    parser.add_argument("--name", help="name of the results")
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--option", action="append", default=[], help="given to the browser")
    args = parser.parse_args()
    if args.host == "native" or args.host == "standard" and not args.program:
        # A single core, for this command and those it starts: moving from one to another costs time.
        os.sched_setaffinity(0, {max(os.sched_getaffinity(0))})
    browser = None
    if args.program == "native":
        browser = Window()
    elif args.host != "native" and (args.program or args.host != "standard"):
        program = shutil.which(args.program or "chromium")
        if not program:
            raise SystemExit(f"{args.program or 'chromium'} was not found")
        browser = Browser(program, args.option)

    if args.host == "openings":
        openings(browser)
        return
    if args.host == "standard" and not browser:
        write(args, None, compute_standard(args.repeats))
        return
    if args.host in ("window", "full", "curve", "jump", "standard"):
        write(args, browser, watch(browser) if args.host == "window" else watch_trials(browser, {"full": FULL, "curve": CURVE, "jump": JUMP, "standard": STANDARD}[args.host]))
        return
    play = browser.play if browser else play_native
    results = {"trials": {}, "games": {}}
    for cart, name in TRIALS.items():
        listed = trials(name)
        work, counted, plain = measure(play, cart, TRIAL_FRAMES * len(listed), None, args.repeats)
        for index, (name, times) in enumerate(listed):
            kept = slice(index * TRIAL_FRAMES + WARM_UP, (index + 1) * TRIAL_FRAMES)
            points, slow, fast = (statistics.median(values[kept]) for values in (work, counted, plain))
            results["trials"][name] = {"times": times, "points": points, "counted_ms": slow, "plain_ms": fast}
    print(f"{'trial':22}{'ms a frame':>12}{'ns each time':>14}{'points':>12}{'counting':>10}")
    for name, trial in results["trials"].items():
        empty = "ts_empty" if name.startswith("ts_") else "empty"
        alone = trial["plain_ms"] - (0 if name == empty else results["trials"][empty]["plain_ms"])
        cost = (trial["counted_ms"] / trial["plain_ms"] - 1) * 100
        print(f"{name:22}{trial['plain_ms']:12.3f}{alone * 1e6 / trial['times']:14.1f}{trial['points']:12.0f}{cost:+9.1f}%")

    print(f"\n{'game':22}{'average':>12}{'slowest':>12}{'over 16.7':>12}{'points':>12}{'counting':>10}")
    for name, frames in GAMES.items():
        work, counted, plain = measure(play, f"{name}.wasm", frames, f"{name}.inputs", args.repeats)
        results["games"][name] = {"points": work, "counted_ms": counted, "plain_ms": plain}
        late = sum(time > FRAME_MS for time in counted)
        cost = (sum(counted) / sum(plain) - 1) * 100
        print(f"{name:22}{statistics.mean(counted):12.3f}{max(counted):12.3f}{late:12}{statistics.mean(work):12.0f}{cost:+9.1f}%")

    write(args, browser, results)


def write(args, browser, results):
    results["machine"] = {"system": platform.machine(), "browser": browser and browser.agent}
    name = args.name or "-".join(filter(None, [platform.machine(), args.host, browser and Path(browser.program).name]))
    (HERE / f"results-{name}.json").write_text(json.dumps(results))


main()
