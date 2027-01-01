"""What the scripts that make published files share: folders, files of the page that plays a game, personal words to refuse, licenses."""
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOFTWARE = ROOT / "software"
QUICKJS = SOFTWARE / "languages/typescript/vendor"
PLAYER = ["index.html", "main.js", "worker.js", "console.js", "speaker.js", "recorder.js", "gamepads.js", "mouse.js", "pace.js", "whole-screen.js", "speaker-worklet.js", "pause.js", "texts.js", "start.js",
          "page.css"]
PERSONAL = re.compile(rb"/home/|/Users/|/mnt/[a-z]/|[A-Z]:\\Users|/root/|" + re.escape(str(Path.home()).encode()))


def notices(what: str, manifests: list[tuple[Path, str]]) -> str:
    """Names and licences of everything compiled into the published files: each program is given with its target."""
    parts = [f"{what} contains compiled code from the following projects.\n"]
    seen = set()
    for manifest, target in manifests:
        command = ["cargo", "metadata", "--format-version", "1", "--filter-platform", target, "--manifest-path", str(manifest)]
        data = json.loads(subprocess.run(command, check=True, capture_output=True, text=True).stdout)
        packages = {p["id"]: p for p in data["packages"]}
        nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
        wanted = [p["id"] for p in data["packages"] if Path(p["manifest_path"]) == manifest]
        while wanted:
            node = nodes[wanted.pop()]
            wanted += [d["pkg"] for d in node["deps"] if d["pkg"] not in seen and any(k["kind"] is None for k in d["dep_kinds"])]
            package = packages[node["id"]]
            if node["id"] in seen or package["source"] is None:
                continue
            seen.add(node["id"])
            folder = Path(package["manifest_path"]).parent
            files = sorted(f for f in folder.iterdir() if re.match(r"(?i)(licen[sc]e|copying|notice|unlicense)", f.name) and f.is_file())
            # With a choice, the MIT text is the shortest one that applies.
            chosen = [f for f in files if "mit" in f.name.lower()] or files
            texts = "\n\n".join(f.read_text(errors="replace").strip() for f in chosen)
            parts.append(f"{package['name']} {package['version']} ({package['license']})\n{package['repository'] or ''}\n\n{texts}")
    source = (QUICKJS / "quickjs/quickjs-amalgam.c").read_text(errors="replace")
    header = next(c for c in re.findall(r"/\*.*?\*/", source, re.S) if "Permission is hereby granted" in c)
    permission = "\n".join(line.strip(" */") for line in header.splitlines()).strip()
    permission = permission[permission.index("Permission is"):]
    # Several people wrote it, each with a line of their own.
    authors = sorted({line.strip(" */") for line in source.splitlines() if re.match(r"[\s/*]*Copyright \(c\) \d{4}", line)})
    parts.append("QuickJS-ng (MIT), inside the games written in TypeScript\nhttps://github.com/quickjs-ng/quickjs\n\n"
                 + "\n".join(authors) + "\n\n" + permission)
    parts.append("wasi-libc and compiler-rt (MIT, Apache-2.0 WITH LLVM-exception), inside the games written in TypeScript\n"
                 "https://github.com/WebAssembly/wasi-libc\nhttps://github.com/llvm/llvm-project")
    parts.append("Rust standard library (MIT OR Apache-2.0)\nhttps://github.com/rust-lang/rust")
    return ("\n\n" + "=" * 78 + "\n\n").join(parts) + "\n"
