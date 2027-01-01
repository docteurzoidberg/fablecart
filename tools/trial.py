#!/usr/bin/env python3
"""Tries a decompressed archive of the console on this computer, as a player and their agent would: Linux, Windows or Mac.

    python3 tools/trial.py FOLDER_OF_THE_ARCHIVE EMPTY_FOLDER [--studio dist/studio] [--games GAME...] [--walls dist/walls/SYSTEM]

Needs nothing but Python: no Rust, no Node, no network. Everything happens in EMPTY_FOLDER, with a home folder made for the trial. Writes a game, plays it and
publishes it; installs the console, updates it, goes back and removes it; with --studio (made by build_studio.py), follows the guide of the players. Each GAME is the
folder of a game in TypeScript with its tests: they are run too, and the fingerprints of all the cartridges are printed.
--walls (made by build_archive.py --walls) tries to escape from the process of a game, on Windows: the tests of the window do it on the others.
On Windows, the command goes in the PATH of the account, which has no copy for a trial: this part is only tried with --real-path, on a computer that is thrown away.
"""
import argparse
import hashlib
import http.server
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import tarfile
import threading
import urllib.request
from functools import partial
from pathlib import Path

WINDOWS, MAC = os.name == "nt", sys.platform == "darwin"
EXE = ".exe" if WINDOWS else ""
MINE = "# mine\n"
failures = 0


def check(name: str, ok: bool, detail: object = "") -> None:
    global failures
    failures += not ok
    print(f"{'PASS' if ok else 'FAIL'}  {name}" + (f"\n{detail}" if not ok else ""), flush=True)


class Answer:
    """What a program answered. The text has everything, for a message; `data` is its JSON."""

    def __init__(self, *command: object, **options: object) -> None:
        # Long enough for the slowest computer of GitHub: an Intel Mac took from 225 to more than 300 seconds for the tests of one game.
        run = subprocess.run([str(part) for part in command], capture_output=True, stdin=subprocess.DEVNULL, timeout=900, **options)
        self.text = (run.stdout + run.stderr).decode(errors="replace").replace("\r\n", "\n")
        self.ok, self.code = run.returncode == 0, run.returncode
        try:
            self.data = json.loads(run.stdout)
        except ValueError:
            self.data = {}


def expect(name: str, answer: Answer, text: str = "", ok: bool = True) -> Answer:
    check(name, answer.ok == ok and text in answer.text, answer.text[-1500:])
    return answer


def cartridges(folder: Path) -> list[Path]:
    return sorted((folder / "dist").glob("*.wasm"))


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_: object) -> None:
        pass


class Trial:
    def __init__(self, archive: Path, work: Path) -> None:
        self.archive, self.work, self.home, self.site = archive, work, work / "home", work / "site"
        self.program = archive / f"fablecart{EXE}"
        self.home.mkdir(parents=True)
        os.environ.update({"USERPROFILE" if WINDOWS else "HOME": str(self.home), "SHELL": "/bin/bash"})
        # Never a window nor a sound on the computer of somebody.
        os.environ.update({"SDL_VIDEO_DRIVER": "dummy", "SDL_AUDIO_DRIVER": "dummy"})
        self.shell_file = self.home / (".bash_profile" if MAC else ".bashrc")
        self.shell_file.write_text(MINE, "utf-8")
        self.root = self.home / ("AppData/Local/Fablecart" if WINDOWS else "Library/Application Support/Fablecart" if MAC else ".local/share/fablecart")
        self.installed = self.root / f"current/fablecart{EXE}"
        # What a guide writes: it can be typed in any shell, and does not tell the name of the user.
        self.typed = "~/'Library/Application Support/Fablecart/current/fablecart'" if MAC else f"~/{self.installed.relative_to(self.home).as_posix()}"
        self.own = Answer(self.program, "--version").text.split()[-1]
        # Two later versions, whose numbers are as long: they are written over the real one.
        self.middle, self.latest = "8" + self.own[1:], "9" + self.own[1:]
        text = (archive / "README.txt").read_text("utf-8")
        windows, mac = "Windows" in text.splitlines()[0], "Mac" in text.splitlines()[0]
        processor = "aarch64" if re.search("ARM 64 bits$|Apple", text.splitlines()[0]) else "x86_64"
        self.system = f"{'windows' if windows else 'macos' if mac else 'linux'}-{processor}"

    def file(self, version: str) -> Path:
        return self.site / f"download/v{version}/fablecart-{version}-{self.system}.tar.gz"

    def release(self, version: str) -> None:
        """Puts a version on the site: the same console, that tells another number."""
        folder = self.work / "release" / version / "fablecart"
        shutil.copytree(self.archive, folder)
        if version != self.own:
            program = folder / f"fablecart{EXE}"
            program.write_bytes(program.read_bytes().replace(self.own.encode(), version.encode()))
            if MAC:
                # A program whose signature is wrong does not start.
                subprocess.run(["codesign", "--force", "--sign", "-", program], check=True, capture_output=True)
        file = self.file(version)
        file.parent.mkdir(parents=True)
        with tarfile.open(file, "w:gz", compresslevel=1) as archive:
            archive.add(folder, "fablecart")
        file.with_name("SHA256SUMS").write_bytes(f"{hashlib.sha256(file.read_bytes()).hexdigest()}  {file.name}\n".encode())
        latest = self.site / "latest/download"
        latest.mkdir(parents=True, exist_ok=True)
        shutil.copy(file.with_name("SHA256SUMS"), latest)

    def serve(self) -> None:
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), partial(Quiet, directory=str(self.site)))
        threading.Thread(target=server.serve_forever, daemon=True).start()
        os.environ["FABLECART_RELEASES"] = f"http://127.0.0.1:{server.server_port}"

    def version(self) -> str:
        return Answer(self.installed, "--version").text.strip()

    def write_a_game(self, games: list[Path]) -> None:
        folder = self.work / "first"
        expect("a new game", Answer(self.program, "new", folder, "--language", "typescript"))
        run = expect("it runs, with a picture", Answer(self.program, "run", "--frames", "120", "--press", "30 a; 60-100 right", "--shots", "45", cwd=folder))
        check("the picture is there", run.data.get("shots") == ["out/shots/frame-00045.png"] and (folder / "out/shots/frame-00045.png").stat().st_size > 0, run.data.get("shots"))
        expect("it can be published", Answer(self.program, "build", cwd=folder))
        main = folder / "game/src/main.ts"
        main.write_text(main.read_text("utf-8").replace('watch("x", x)', 'watch("x", y0)'), "utf-8")
        broken = Answer(self.program, "run", cwd=folder)
        check("a mistake names its line", re.search(r"game/src/main\.ts:\d+:\d+: error", broken.text) is not None, broken.text)
        folders = [folder]
        for game in games:
            copy = self.work / game.name
            shutil.copytree(game, copy, ignore=shutil.ignore_patterns("dist", "out", "target"))
            expect(f"{game.name}: its tests", Answer(self.program, "test", cwd=copy))
            expect(f"{game.name}: published", Answer(self.program, "build", cwd=copy))
            folders.append(copy)
        server = subprocess.Popen([self.program, "play", cartridges(folder)[0], "--port", "8690"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        address = ""
        while "http" not in address and server.poll() is None:
            address = server.stdout.readline().decode()
        for file in ("", "main.js", "carts/console_core.wasm", "game.wasm"):
            try:
                size = len(urllib.request.urlopen(f"http://127.0.0.1:8690/{file}", timeout=10).read())
            except OSError as error:
                size, address = 0, str(error)
            check(f"the page gives /{file}", size > 0, address)
        server.kill()
        server.wait()
        for cart in (cart for folder in folders for cart in cartridges(folder)):
            print(f"{hashlib.sha256(cart.read_bytes()).hexdigest()}  {cart.name}")

    def open_the_window(self) -> None:
        """Without a screen: the game, closed in its own process, then the menu."""
        window, cart = self.archive / f"fablecart-window{EXE}", cartridges(self.work / "first")[0]
        if not window.exists():
            print("note: this archive has no window")
            return
        picture = self.work / "window.rgba"
        expect("the window plays a game", Answer(window, cart, "--mute", "--inputs", self.inputs("30 a\n60-100 right\n"), "--frames", "120", "--picture", picture))
        check("the window shows it", picture.exists() and len(set(picture.read_bytes())) > 8)
        expect("the menu opens", Answer(window, "--mute", "--inputs", self.inputs("200 b\n"), "--frames", "240", cwd=self.work))
        os.environ["SDL_VIDEO_DRIVER"] = "absent"
        without = Answer(window, cart, "--frames", "10")
        check("without a screen, the command can open the page instead", without.code == 3, without.text)
        os.environ["SDL_VIDEO_DRIVER"] = "dummy"

    def escape(self, programs: Path) -> None:
        """The same attempts without the walls, where all must work, then with them."""
        folder = self.work / "walls"
        folder.mkdir()
        with socket.create_server(("127.0.0.1", 0)) as listening:
            text = Answer(programs / f"fablecart-window{EXE}", "--probe", folder, listening.getsockname()[1]).text
        for name, word, part in zip(("without walls, everything works", "with them, nothing"), ("DONE", "refused"), text.split("closed in: ")[1:] + ["", ""]):
            lines = part.splitlines()[1:]
            check(name, len(lines) >= 12 and all(line.startswith(word) for line in lines), text)

    def inputs(self, text: str) -> Path:
        file = self.work / "window.inputs"
        file.write_text(text, "utf-8")
        return file

    def install(self, real_path: bool) -> None:
        player = self.work / "player"
        player.mkdir()
        run = partial(Answer, self.installed, cwd=player)
        expect("nothing to update before it is installed", Answer(self.program, "update"), "not installed", ok=False)
        setup = expect("setup", Answer(self.program, "setup"), f'"version": "{self.own}"')
        check("setup changes nothing else without asking", self.shell_file.read_text("utf-8") == MINE and not (self.home / ".local/bin").exists())
        check("setup says what to ask", f"ask the user, then {self.typed} setup --command" in "".join(setup.data.get("next", [])), setup.text)
        check("the installed console works", self.version() == f"fablecart {self.own}", self.version())
        command = self.home / ".local/bin/fablecart"
        if WINDOWS:
            account = r'[Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment").GetValue("Path", "", "DoNotExpandEnvironmentNames")'
            path = lambda: Answer("powershell", "-NoProfile", "-Command", account).text.strip()
            before = path()
            if real_path:
                expect("the command", run("setup", "--command"), "open a new terminal")
                check("it is in the PATH, once", path().split(";").count(str(self.root / "current")) == 1 and path().startswith(before.rstrip(";")), path())
                expect("a second time changes nothing", run("setup", "--command"))
                check("it is still there once", path().split(";").count(str(self.root / "current")) == 1, path())
        else:
            expect("the command", run("setup", "--command"), "~/.local/bin is not in the PATH")
            check("the command works", Answer(command, "--version").text.strip() == f"fablecart {self.own}")
            expect("the PATH of the shell", run("setup", "--path"), "open a new terminal")
            run("setup", "--path")
            check("the PATH is added once", self.shell_file.read_text("utf-8").count("local/bin") == 1, self.shell_file.read_text("utf-8"))

        (self.root / "data").mkdir()
        (self.root / "data/save").write_text("progress", "utf-8")
        expect("a game in a folder of games", run("new", "games/first", "--language", "typescript"))
        guide = (player / "games/first/AGENTS.md").read_text("utf-8")
        check("its guide calls the console by its full path, without a version", f"{self.typed} run" in guide and "versions" not in guide)
        types = player / "games/first/sdk/cart-sdk.d.ts"
        types.write_text("old", "utf-8")
        self.release(self.middle)
        self.release(self.latest)
        update = expect("update", run("update"), f'"version": "{self.latest}"')
        games = update.data.get("games", [])
        check("the games were tried again", [g["game"] for g in games] == ["games/first"] and games[0]["answer"]["ok"] and types.read_text("utf-8") != "old", update.text)
        check("the new version answers", self.version() == f"fablecart {self.latest}", self.version())
        if not WINDOWS:
            check("the command follows", Answer(command, "--version").text.strip() == f"fablecart {self.latest}")
        expect("no newer version", run("update"), "nothing to do")
        expect("a chosen version", run("update", self.middle), f'"version": "{self.middle}"')
        expect("the version in use stays", run("uninstall", self.middle), "choose another version first", ok=False)
        expect("back to the first", run("use", self.own), f'"version": "{self.own}"')
        expect("an unknown version", run("use", "5.0.0"), "choose one of the installed versions", ok=False)
        expect("one version less", run("uninstall", self.latest), '"removed"')
        with self.file(self.latest).open("ab") as file:
            file.write(b"broken")
        expect("a damaged download is refused", run("update", self.latest), "is damaged", ok=False)
        check("and nothing is changed or left", self.version() == f"fablecart {self.own}" and not (self.root / ".new").exists(), self.version())
        run("uninstall", self.middle)
        expect("a file as the source", run("update", self.file(self.middle)), f'"version": "{self.middle}"')
        expect("the list of versions", run("uninstall"), '"in_use": true')
        run("use", self.own)

        # A cartridge made by a later version, with a function that this console does not have.
        Answer(self.installed, "build", cwd=player / "games/first")
        cart, mark = (player / "games/first/out/game.wasm").read_bytes(), b"*console" + self.own.encode()
        check("a cartridge holds the version that made it", cart.count(mark) == 1)
        later = self.work / "later.wasm"
        later.write_bytes(cart.replace(mark, b"*console" + self.middle.encode()).replace(b"console_v0", b"console_v9"))
        expect("a cartridge finds its version", run("play", later), f"versions/{self.middle}/fablecart{EXE}", ok=False)

        expect("everything is removed", run("uninstall", "--all"), "still has what the games kept")
        check("except the progress of the player", [entry.name for entry in self.root.iterdir()] == ["data"] and (self.root / "data/save").read_text("utf-8") == "progress", list(self.root.iterdir()))
        if WINDOWS:
            check("the PATH is as before", path() == before, f"{before}\n{path()}")
        else:
            check("the command and the PATH are gone", not command.is_symlink() and self.shell_file.read_text("utf-8") == MINE, self.shell_file.read_text("utf-8"))
        expect("setup again", Answer(self.program, "setup"))
        expect("everything is removed, progress included", run("uninstall", "--all", "--data"))
        check("and nothing is left", not self.root.exists(), self.root)

    def follow(self, guide: Path) -> None:
        """The repository of the players: new game, game made from an example, update, return."""
        studio = self.work / "studio"
        shutil.copytree(guide, studio)
        run = partial(Answer, self.installed, cwd=studio)
        # What the skill does after the download.
        expect("studio: install", Answer(self.program, "setup"), '"ok": true')
        check("studio: the guide names this place", self.typed.removesuffix(EXE) in (studio / "AGENTS.md").read_text("utf-8"), self.typed)
        expect("studio: an example passes its tests", Answer(self.installed, "test", cwd=studio / "examples/rock-shooter"))
        expect("studio: a new game", run("new", "games/first", "--language", "typescript"))
        run("new", "games/shooter", "--language", "typescript")
        shutil.rmtree(studio / "games/shooter/game")
        shutil.copytree(studio / "examples/rock-shooter/game", studio / "games/shooter/game")
        card = studio / "games/shooter/game/cart.txt"
        before = re.search("^id=.*\n", card.read_text("utf-8"), re.M)[0]
        card.write_text(card.read_text("utf-8").replace(before, ""), "utf-8")
        expect("studio: a game made from an example", Answer(self.installed, "build", cwd=studio / "games/shooter"))
        check("studio: it has its own id", "\nid=" in "\n" + card.read_text("utf-8") and before not in card.read_text("utf-8"), card.read_text("utf-8"))
        update = expect("studio: update", run("update", self.middle), f'"version": "{self.middle}"')
        check("studio: both games were tried again", [g["game"] for g in update.data.get("games", [])] == ["games/first", "games/shooter"], update.text)
        expect("studio: return", run("use", self.own), f'"version": "{self.own}"')
        expect("studio: everything is removed", run("uninstall", "--all", "--data"))
        check("studio: except the games", not self.root.exists() and (studio / "games/first/game/src/main.ts").exists())


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("archive", type=Path)
    parser.add_argument("work", type=Path)
    parser.add_argument("--studio", type=Path)
    parser.add_argument("--games", type=Path, nargs="*", default=[])
    parser.add_argument("--walls", type=Path)
    parser.add_argument("--real-path", action="store_true", help="on Windows, also changes the PATH of this account")
    options = parser.parse_args()
    work = options.work.resolve()
    if work.exists() and any(work.iterdir()):
        sys.exit(f"{work} is not empty")
    for tool in ("rustc", "cargo", "node", "tsc"):
        if shutil.which(tool):
            print(f"note: {tool} is on this computer, this trial does not prove that it is useless")
    trial = Trial(options.archive.resolve(), work)
    print(f"Fablecart {trial.own}, {trial.system}")
    trial.write_a_game([game.resolve() for game in options.games])
    trial.open_the_window()
    if options.walls:
        trial.escape(options.walls.resolve())
    trial.serve()
    trial.install(options.real_path)
    if options.studio:
        trial.follow(options.studio.resolve())
    print(f"{failures} failed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
