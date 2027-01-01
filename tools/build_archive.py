#!/usr/bin/env python3
"""Makes the archives of the whole console, in dist/archive: everything to write, try and publish a game in TypeScript.

    python3 tools/build_archive.py                  for every system
    python3 tools/build_archive.py linux-x86_64     for one of them, or several
    python3 tools/build_archive.py --mac-window     on a Mac, before the others: the window for both processors, in software/target/mac-window
    python3 tools/build_archive.py --walls          the window of Windows with what tries to escape from it, in a folder of dist/walls for each processor: for tools/trial.py
    python3 tools/build_archive.py --here           only the folder, for this computer, with the programs of software/build.sh: see build_here.sh

Needs what tools/check.sh builds (engine of the scripts, core of the page, libraries), and cargo-zigbuild with zig, or Nix, which then
only downloads them; and dpkg-deb for the window. Everything is compiled on Linux, except the window of the Mac: SDL needs the files of Apple.
Without it, the archives of the Mac open games in the browser. The command needs no library to install: on Linux it is linked statically, on Windows
and Mac it only uses those of the system. Refuses to finish if a file tells anything about the computer that built it.
"""
import argparse
import base64
import gzip
import hashlib
import io
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import tomllib
import urllib.request
from pathlib import Path

from linux_headers import environment as linux_headers
from published import PERSONAL, PLAYER, ROOT, SOFTWARE, notices

TYPESCRIPT = SOFTWARE / "languages/typescript"
VOXEL = SOFTWARE / "libraries/voxel"
COMMAND = SOFTWARE / "command"
OUT = ROOT / "dist/archive"
PROGRAMS = {"fablecart": COMMAND, "cart": SOFTWARE / "cart"}
WINDOW = SOFTWARE / "window"
# The second one runs the code of a game, without any right.
WINDOW_PROGRAMS = ("fablecart-window", "fablecart-game")
# Name of the system, as the command knows it: its target for Rust, its name for the package of TypeScript, and what people call it.
SYSTEMS = {
    "linux-x86_64": ("x86_64-unknown-linux-musl", "linux-x64", "Linux on PC (x86-64)"),
    "linux-aarch64": ("aarch64-unknown-linux-musl", "linux-arm64", "Linux on ARM 64 bits"),
    "windows-x86_64": ("x86_64-pc-windows-gnu", "win32-x64", "Windows on PC (x86-64)"),
    "windows-aarch64": ("aarch64-pc-windows-gnullvm", "win32-arm64", "Windows on ARM 64 bits"),
    "macos-aarch64": ("aarch64-apple-darwin", "darwin-arm64", "Mac with an Apple processor"),
    "macos-x86_64": ("x86_64-apple-darwin", "darwin-x64", "Mac with an Intel processor"),
}
# The window is another program: on Linux, it finds the libraries of the screen and of the sound when it starts, and cannot be linked statically. It
# starts with glibc 2.31, of 2020, or a later one. For the Mac, see mac_window.
WINDOWS = {"linux-x86_64": "x86_64-unknown-linux-gnu", "linux-aarch64": "aarch64-unknown-linux-gnu", "windows-x86_64": "x86_64-pc-windows-gnu", "windows-aarch64": "aarch64-pc-windows-gnullvm"}
OLDEST_GLIBC = ".2.31"
MAC_WINDOW = SOFTWARE / "target/mac-window"
# SDL leaves out what it does not find, without failing.
LINUX_LIBRARIES = (b"libX11.so", b"libwayland-client.so", b"libdecor-0.so", b"libEGL.so", b"libasound.so", b"libpulse.so", b"libpipewire-0.3.so", b"libudev.so")
MUSL = "musl (MIT), inside the programs\nhttps://musl.libc.org\n\n"

READ_ME = """\
Fablecart {version}, for {system}

A fantasy console made for agents. This folder is complete. Install it for you alone, without administrator rights:

    {run} setup

Or put this folder where you want, and keep it whole:

    {run} new ~/my-game --language typescript    a new game, that already runs
    {run} play FILE.wasm                         a game that somebody gave you
    {run} --help                                 everything else

Then open your agent in ~/my-game and tell it your game. TypeScript needs nothing more. Rust needs its compiler: https://rustup.rs

Early version: a game made today may need to be built again with a later one.
MIT license: LICENSE. Software used by the console: THIRD-PARTY.txt.
https://github.com/docteurzoidberg/fablecart
"""


def version() -> str:
    return tomllib.loads((COMMAND / "Cargo.toml").read_text())["package"]["version"]


def typescript(name: str) -> Path:
    """The official compiler of TypeScript for a system, checked with the fingerprint given by npm."""
    wanted = re.search(r"^TYPESCRIPT=(.+)$", (TYPESCRIPT / "fetch-vendor.sh").read_text(), re.M)[1]
    folder = TYPESCRIPT / f"vendor/typescript-{name}-{wanted}"
    if folder.exists():
        return folder
    package = json.loads(urllib.request.urlopen(f"https://registry.npmjs.org/@typescript/typescript-{name}/{wanted}").read())
    data = urllib.request.urlopen(package["dist"]["tarball"]).read()
    kind, expected = package["dist"]["integrity"].split("-", 1)
    if base64.b64encode(hashlib.new(kind, data).digest()).decode() != expected:
        sys.exit(f"the package of TypeScript for {name} is damaged")
    part = folder.with_suffix(".part")
    shutil.rmtree(part, ignore_errors=True)
    with tarfile.open(fileobj=io.BytesIO(data)) as package_file:
        package_file.extractall(part, filter="data")
    (part / "package").rename(folder)
    part.rmdir()
    return folder


def anonymous_build() -> dict[str, str]:
    """What cargo needs to leave no folder of this computer in a program."""
    cargo_home = os.environ.get("CARGO_HOME", str(Path.home() / ".cargo"))
    sysroot = subprocess.run(["rustc", "--print", "sysroot"], check=True, capture_output=True, text=True).stdout.strip()
    names = {cargo_home: "cargo", sysroot: "rust", str(ROOT): "console"}
    flags = "\x1f".join(f"--remap-path-prefix={folder}={name}" for folder, name in names.items())
    # The oldest Mac that the compiler of TypeScript accepts: without this, ours would ask for a later one.
    return {"CARGO_ENCODED_RUSTFLAGS": flags, "MACOSX_DEPLOYMENT_TARGET": "13.0"}


def zigbuild() -> list[str]:
    # The compiler for both kinds of computers: the one of the computer, or Nix brings it.
    nix = [] if shutil.which("cargo-zigbuild") and shutil.which("zig") else ["nix", "--extra-experimental-features", "nix-command flakes", "shell", "nixpkgs#cargo-zigbuild", "nixpkgs#zig", "-c"]
    return [*nix, "cargo", "zigbuild", "--release", "--locked"]


def compile_programs(system: str) -> dict[str, Path]:
    target, window = SYSTEMS[system][0], WINDOWS.get(system)
    environment = os.environ | anonymous_build()
    packages = [word for name in PROGRAMS for word in ("-p", name)]
    build = zigbuild()
    subprocess.run([*build, *packages, "--target", target], cwd=SOFTWARE, env=environment, check=True)
    programs = {name: SOFTWARE / "target" / target / "release" / (name + suffix(target)) for name in PROGRAMS}
    if window:
        linux = system.startswith("linux-")
        more = linux_headers(system.removeprefix("linux-")) if linux else {}
        subprocess.run([*build, "-p", "window", "--target", window + (OLDEST_GLIBC if linux else "")], cwd=SOFTWARE, env=environment | more, check=True)
        programs |= {name: SOFTWARE / "target" / window / "release" / (name + suffix(window)) for name in WINDOW_PROGRAMS}
        written = programs["fablecart-window"].read_bytes()
        if linux and (absent := [name.decode() for name in LINUX_LIBRARIES if name not in written]):
            sys.exit(f"the window for {system} was compiled without {', '.join(absent)}")
    elif (MAC_WINDOW / system).is_dir():
        programs |= {name: MAC_WINDOW / system / name for name in WINDOW_PROGRAMS}
    elif system.startswith("macos-"):
        print(f"note: the archive for {system} has no window, see --mac-window")
    return programs


def mac_window() -> None:
    """On a Mac: compiles the window for both processors, where compile_programs finds it."""
    if platform.system() != "Darwin":
        sys.exit("the window of the Mac is only compiled on a Mac")
    for system in ("macos-aarch64", "macos-x86_64"):
        target = SYSTEMS[system][0]
        subprocess.run(["cargo", "build", "--release", "--locked", "-p", "window", "--target", target], cwd=SOFTWARE, env=os.environ | anonymous_build(), check=True)
        (MAC_WINDOW / system).mkdir(parents=True, exist_ok=True)
        for name in WINDOW_PROGRAMS:
            shutil.copy(SOFTWARE / "target" / target / "release" / name, MAC_WINDOW / system)


def walls() -> None:
    """Never in an archive: these programs try to escape, or break on purpose."""
    for system in ("windows-x86_64", "windows-aarch64"):
        target, folder = WINDOWS[system], ROOT / "dist/walls" / system
        subprocess.run([*zigbuild(), "-p", "window", "--features", "trials", "--target", target], cwd=SOFTWARE, env=os.environ | anonymous_build(), check=True)
        folder.mkdir(parents=True, exist_ok=True)
        for name in WINDOW_PROGRAMS:
            # Not left where the archive of Windows takes its own.
            shutil.move(SOFTWARE / "target" / target / "release" / f"{name}.exe", folder / f"{name}.exe")


def sdl() -> str:
    """The licence of SDL, which is inside the window. Its sources come with a package that only serves to compile."""
    command = ["cargo", "metadata", "--format-version", "1", "--manifest-path", str(WINDOW / "Cargo.toml")]
    packages = json.loads(subprocess.run(command, check=True, capture_output=True, text=True).stdout)["packages"]
    folder = next(Path(package["manifest_path"]).parent for package in packages if package["name"] == "sdl3-src")
    return f"SDL (Zlib), inside the window\nhttps://libsdl.org\n\n{(folder / 'SDL/LICENSE.txt').read_text().strip()}\n\n{'=' * 78}\n\n"


def suffix(system: str) -> str:
    return ".exe" if "windows" in system else ""


def here() -> str:
    """The name of the system of this computer, among SYSTEMS."""
    machine = {"arm64": "aarch64"}.get(platform.machine(), platform.machine())
    return f"{'macos' if platform.system() == 'Darwin' else 'linux'}-{machine}"


def gather(system: str, programs: dict[str, Path]) -> Path:
    target, package, label = SYSTEMS[system]
    exe = suffix(system)
    compiler = typescript(package)
    root = OUT / system / "fablecart"
    shutil.rmtree(root, ignore_errors=True)
    copies = {
        f"fablecart{exe}": programs["fablecart"],
        f"tools/cart{exe}": programs["cart"],
        **{f"{name}{exe}": programs[name] for name in WINDOW_PROGRAMS if name in programs},
        "engine/runtime.wasm": SOFTWARE / "build/engine/runtime.wasm",
        "engine/compiler.wasm": SOFTWARE / "build/engine/compiler.wasm",
        "sdk/typescript/cart-sdk.d.ts": TYPESCRIPT / "sdk/cart-sdk.d.ts",
        "sdk/rust/lib.rs": SOFTWARE / "languages/rust/src/lib.rs",
        "sdk/rust/voxel.rs": VOXEL / "rust/voxel.rs",
        **{f"sdk/docs/{file.name}": file for file in (ROOT / "docs/spec").glob("*.md") if not file.name.endswith(".fr.md")},
        "player/console_core.wasm": SOFTWARE / "build/console_core.wasm",
        "icon.png": ROOT / "assets/icon/fablecart-256.png",
        "LICENSE": ROOT / "LICENSE",
        **{f"player/{name}": SOFTWARE / "web" / name for name in PLAYER},
        **{f"libraries/{file.name}": file for file in (SOFTWARE / "build/libraries").iterdir()},
        **{f"templates/{file.relative_to(COMMAND / 'templates')}": file for file in (COMMAND / "templates").rglob("*") if file.is_file()},
        **{f"tools/typescript/{file.relative_to(compiler)}": file for file in compiler.rglob("*") if file.is_file()},
    }
    for name, source in copies.items():
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, root / name)
    for name in (f"fablecart{exe}", *(f"{name}{exe}" for name in WINDOW_PROGRAMS), f"tools/cart{exe}", f"tools/typescript/lib/tsc{exe}"):
        if (root / name).exists():
            (root / name).chmod(0o755)
    (root / "README.txt").write_text(READ_ME.format(version=version(), system=label, run=".\\fablecart.exe" if exe else "./fablecart"))
    manifests = [(folder / "Cargo.toml", target) for folder in PROGRAMS.values()]
    manifests += [(folder / "Cargo.toml", "wasm32-unknown-unknown") for folder in (SOFTWARE / "core", VOXEL)]
    manifests += [(WINDOW / "Cargo.toml", WINDOWS.get(system, target))] if WINDOW_PROGRAMS[0] in programs else []
    more = "\n\n" + "=" * 78 + "\n\n" + (MUSL if "linux" in system else "") + (sdl() if WINDOW_PROGRAMS[0] in programs else "") + "TypeScript (Apache-2.0), in tools/typescript, with its own licence files\nhttps://github.com/microsoft/typescript-go\n"
    (root / "THIRD-PARTY.txt").write_text(notices("This console", manifests) + more)
    return root


def personal(root: Path) -> list[str]:
    # The compiler of TypeScript is published by its authors: what it tells is not ours.
    files = [file for file in root.rglob("*") if file.is_file() and not file.is_relative_to(root / "tools/typescript")]
    return [f"{file.relative_to(root)}: contains {found.decode()}" for file in files for found in sorted(set(PERSONAL.findall(file.read_bytes())))]


def pack(root: Path, system: str) -> Path:
    """The same files always give the same archive: no date, no user name."""
    def anonymous(entry: tarfile.TarInfo) -> tarfile.TarInfo:
        entry.uid = entry.gid = entry.mtime = 0
        entry.uname = entry.gname = ""
        entry.mode = 0o755 if entry.isdir() or entry.mode & 0o100 else 0o644
        return entry

    archive = OUT / f"fablecart-{version()}-{system}.tar.gz"
    with archive.open("wb") as file, gzip.GzipFile(filename="", fileobj=file, mode="wb", compresslevel=9, mtime=0) as packed, tarfile.open(fileobj=packed, mode="w") as tar:
        # tarfile adds the files of a folder in alphabetical order.
        tar.add(root, "fablecart", filter=anonymous)
    return archive


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("system", nargs="*", choices=[[], *SYSTEMS], help="such as linux-x86_64")
    parser.add_argument("--here", action="store_true", help="a folder for this computer, that nobody else receives")
    parser.add_argument("--mac-window", action="store_true", help="on a Mac, the window for both processors")
    parser.add_argument("--walls", action="store_true", help="the window of Windows with its trials")
    options = parser.parse_args()
    if options.walls:
        walls()
        return 0
    if options.mac_window:
        mac_window()
        return 0
    if options.here:
        names = [*PROGRAMS, *WINDOW_PROGRAMS]
        root = gather(here(), {name: SOFTWARE / "target/release" / name for name in names})
        print(root.relative_to(ROOT))
        return 0
    systems = options.system or list(SYSTEMS)
    lines = []
    for system in systems:
        root = gather(system, compile_programs(system))
        if problems := personal(root):
            print("\n".join(problems), "the archive is not ready to be published", sep="\n")
            return 1
        archive = pack(root, system)
        whole = sum(file.stat().st_size for file in root.rglob("*") if file.is_file())
        lines.append(f"{hashlib.sha256(archive.read_bytes()).hexdigest()}  {archive.name}")
        print(f"{archive.relative_to(ROOT)}: {archive.stat().st_size / 1e6:.1f} MB, {whole / 1e6:.1f} MB once decompressed")
    (OUT / "SHA256SUMS").write_text("\n".join(lines) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
