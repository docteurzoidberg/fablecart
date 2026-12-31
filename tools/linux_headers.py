#!/usr/bin/env python3
"""The headers of the screen and of the sound of Linux, that SDL reads when the window is compiled for the archives.

    python3 tools/linux_headers.py x86_64      prints the folder: software/target/headers/x86_64

They are the ones of Ubuntu 22.04, for both processors: a window compiled with them starts on every Linux of the last five years. Nothing
of them goes in the window, which looks for the libraries of the computer when it starts, and does without those that are missing.
Downloads about 10 MB the first time. The list of packages never changes again, so its fingerprint covers all of them. Needs dpkg-deb.
"""
import gzip
import hashlib
import re
import shutil
import subprocess
import sys
import urllib.request
from pathlib import Path

SOFTWARE = Path(__file__).resolve().parent.parent / "software"
# Where the packages are, and the fingerprint of their list (dists/jammy/main/binary-*/Packages.gz), checked with the signature of Ubuntu on 2026-12-31.
SOURCES = {
    "x86_64": ("http://archive.ubuntu.com/ubuntu", "amd64", "712ee19b50fa5a5963b82b8dd00438f59ef1f088db8e3e042f4306d2b7c89c69"),
    "aarch64": ("http://ports.ubuntu.com/ubuntu-ports", "arm64", "70a4c2132adf534c121e4a8d12ca8df455147c67f97c1c07675c09c6363dc70a"),
}
PACKAGES = """libx11-dev libxext-dev libxcursor-dev libxi-dev libxrandr-dev libxfixes-dev libxrender-dev x11proto-dev libxcb1-dev libxau-dev libxdmcp-dev
    libwayland-dev libxkbcommon-dev libdecor-0-dev libegl-dev libgles-dev libgl-dev libglx-dev libgbm-dev libdrm-dev
    libasound2-dev libpulse-dev libpipewire-0.3-dev libspa-0.2-dev libudev-dev libdbus-1-dev libffi-dev""".split()


def download(address: str, fingerprint: str) -> bytes:
    # The server refuses the usual name of Python: this one says what it is.
    request = urllib.request.Request(address, headers={"User-Agent": "linux-headers-build-script/1"})
    data = urllib.request.urlopen(request, timeout=60).read()
    if hashlib.sha256(data).hexdigest() != fingerprint:
        sys.exit(f"{address} is not the expected file")
    return data


def headers(processor: str) -> Path:
    """One folder with include, lib and lib/pkgconfig, made once."""
    root = SOFTWARE / "target/headers" / processor
    if root.exists():
        return root
    if not shutil.which("dpkg-deb"):
        sys.exit("dpkg-deb is missing: install the package dpkg")
    source, name, fingerprint = SOURCES[processor]
    known = {}
    for text in gzip.decompress(download(f"{source}/dists/jammy/main/binary-{name}/Packages.gz", fingerprint)).decode().split("\n\n"):
        fields = dict(re.findall(r"^([\w-]+): (.*)$", text, re.M))
        known[fields.get("Package")] = fields
    # The library itself comes with its headers: SDL reads its name.
    wanted = set(PACKAGES) | {library for package in PACKAGES for library in re.findall(r"([\w.+-]+) \(= ", known[package].get("Depends", ""))}
    part = root.with_name(f"{processor}.part")
    shutil.rmtree(part, ignore_errors=True)
    (part / "packages").mkdir(parents=True)
    for package in sorted(wanted):
        file = part / "packages/one.deb"
        file.write_bytes(download(f"{source}/{known[package]['Filename']}", known[package]["SHA256"]))
        subprocess.run(["dpkg-deb", "-x", file, part / "packages/all"], check=True)
    # Ubuntu has one folder of libraries for each processor. Here there is only one.
    tree, triplet = part / "packages/all", f"{processor}-linux-gnu"
    shutil.copytree(tree / "usr/include", part / "include", symlinks=True)
    for folder in (tree / "lib" / triplet, tree / "usr/lib" / triplet):
        if folder.is_dir():
            shutil.copytree(folder, part / "lib", symlinks=True, dirs_exist_ok=True)
    if (tree / "usr/share/pkgconfig").is_dir():
        shutil.copytree(tree / "usr/share/pkgconfig", part / "lib/pkgconfig", dirs_exist_ok=True)
    for link in (part / "lib").iterdir():
        if link.is_symlink() and link.readlink().is_absolute():
            to = link.readlink().name
            link.unlink()
            link.symlink_to(to)
    for file in (part / "lib/pkgconfig").glob("*.pc"):
        text = file.read_text().replace(f"/lib/{triplet}", "/lib").replace(f"/include/{triplet}", "/include")
        file.write_text(re.sub(r"(?<![\w}])/usr\b", str(root), text))
    shutil.rmtree(part / "packages")
    part.rename(root)
    return root


def environment(processor: str) -> dict[str, str]:
    """What cargo needs to compile the window with them, and with nothing of this computer."""
    root = str(headers(processor))
    return {
        "PKG_CONFIG_LIBDIR": f"{root}/lib/pkgconfig", "PKG_CONFIG_ALLOW_CROSS": "1", "CMAKE_PREFIX_PATH": root,
        # SDL looks for the header of udev as if it came with the compiler. Some headers write their own place in the program.
        f"CFLAGS_{processor}_unknown_linux_gnu": f"-idirafter {root}/include -ffile-prefix-map={root}=headers",
    }


if __name__ == "__main__":
    if len(sys.argv) != 2 or sys.argv[1] not in SOURCES:
        sys.exit(__doc__)
    print(headers(sys.argv[1]))
