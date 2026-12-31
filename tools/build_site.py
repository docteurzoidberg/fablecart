#!/usr/bin/env python3
"""Builds the static site with the playable demos in dist/site. Needs everything that tools/check.sh builds.

    python3 tools/build_site.py
    python3 -m http.server -d dist/site 8700

Refuses to finish if a file tells anything about the computer that built it.
"""
import hashlib
import html
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOFTWARE = ROOT / "software"
QUICKJS = ROOT / "software/languages/typescript/vendor"
OUT = ROOT / "dist/site"
PLAYER = ["index.html", "main.js", "worker.js", "console.js", "speaker.js", "recorder.js", "gamepads.js", "mouse.js", "pace.js", "whole-screen.js", "speaker-worklet.js", "pause.js", "texts.js", "start.js",
          "page.css"]
PERSONAL = re.compile(rb"/home/|/Users/|/mnt/[a-z]/|[A-Z]:\\Users|/root/|" + re.escape(str(Path.home()).encode()))

SITE = "https://docteurzoidberg.github.io/fablecart/"
ABOUT = "A small virtual console made for agents: describe a game, an LLM writes it, tests it and fixes it."
# What chats and social networks show for a link: they need whole addresses, and do not run scripts.
SHARE = f"""<meta name="description" content="{ABOUT}" />
    <meta property="og:type" content="website" />
    <meta property="og:site_name" content="Fablecart" />
    <meta property="og:title" content="Fablecart, a fantasy console made for agents" />
    <meta property="og:description" content="{ABOUT}" />
    <meta property="og:image" content="{SITE}banner.png" />
    <meta property="og:image:width" content="1280" />
    <meta property="og:image:height" content="460" />
    <meta property="og:image:alt" content="A shelf of game cartridges under the name Fablecart" />
    <meta name="twitter:card" content="summary_large_image" />
    <meta name="theme-color" content="#ffcd75" />"""

# An old page kept by the browser gets the new one before it starts, once.
START = """<script type="module">
      const mine = "VERSION";
      const live = await fetch("version.txt", { cache: "no-store" }).then((r) => (r.ok ? r.text() : mine)).catch(() => mine);
      if (live !== mine && new URLSearchParams(location.hash.slice(1)).get("updated") !== live) {
        await fetch(location.href, { cache: "reload" }).catch(() => {});
        location.hash = `updated=${live}`;
        location.reload();
      } else {
        // The address stays the one that players share.
        if (location.hash.startsWith("#updated=")) history.replaceState(null, "", location.pathname + location.search);
        await import(`./${mine}/main.js`).catch((error) => {
          console.error(error);
          window.fablecart?.failed();
        });
      }
    </script>"""

PAGE = """<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width" />
    <title>Fablecart: demos</title>
    <link rel="icon" href="favicon.ico" />
    <meta property="og:url" content="{site}" />
    {share}
    <style>
      :root {{ color-scheme: dark; }}
      body {{ margin: 0 auto; max-width: 1000px; padding: 32px 20px; background: #16161d; color: #d6d6e0; font: 16px/1.5 system-ui, sans-serif; }}
      h1 {{ margin: 0 0 20px; }}
      h1 img {{ display: block; width: 100%; height: auto; border-radius: 8px; }}
      a {{ color: #8fc7ff; }}
      ul {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 24px; margin: 20px 0; padding: 0; list-style: none; }}
      li {{ background: #20202b; border-radius: 8px; overflow: hidden; }}
      li img {{ display: block; width: 100%; height: auto; aspect-ratio: 4 / 3; image-rendering: pixelated; }}
      li div {{ padding: 12px 16px 16px; }}
      h2 {{ margin: 48px 0 0; padding-top: 20px; border-top: 1px solid #3a3a4a; color: #fff; font-size: 26px; }}
      h3 {{ margin: 0; font-size: 18px; }}
      .demos li {{ background: none; border: 1px solid #3a3a4a; }}
      p {{ margin: 6px 0; }}
      small {{ color: #9a9aad; }}
      .shows {{ color: #ffcd75; }}
      .notice {{ margin: 16px 0; padding: 10px 16px; border-left: 4px solid #ffcd75; background: #20202b; }}
    </style>
  </head>
  <body>
    <h1><img src="banner.png" alt="Fablecart" width="1280" height="460" /></h1>
    <p>A fantasy console made for agents: you describe a game, an LLM writes it, tests it and fixes it.</p>
    <p class="notice"><strong>Prototype, work in progress.</strong> Nothing is stable yet: games, tools and formats can change or break at any time.</p>
    <p><small>320x240, 256 colors, 16 voices. A keyboard is needed, and the sound starts with the first key or click.</small></p>
    <h2>Games</h2>
    <p>Complete games, written by agents: they can be won and lost.</p>
    <ul class="games">
{games}
    </ul>
    <h2>Technical demos</h2>
    <p>Small programs, not games to finish: each one shows one ability of the console.</p>
    <ul class="demos">
{demos}
    </ul>
    <p><small>MIT license. <a href="THIRD-PARTY.txt">Software used by the console and its games</a>.</small></p>
  </body>
</html>
"""
CARD = """      <li>
        <a href="play/?cart=../games/{file}.wasm"><img src="games/{file}.png" alt="{title}" width="320" height="240" /></a>
        <div>
          <h3><a href="play/?cart=../games/{file}.wasm">{title}</a></h3>
{shows}          <p>{text}</p>
          <small>{keys} Written in {language}.</small>
        </div>
      </li>"""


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


def packed(cart: Path) -> dict[str, bytes]:
    """The files inside a cartridge."""
    data = cart.read_bytes()

    def number(at: int) -> tuple[int, int]:
        value = shift = 0
        while True:
            byte = data[at]
            value |= (byte & 127) << shift
            at, shift = at + 1, shift + 7
            if byte < 128:
                return value, at

    files = {}
    at = 8
    while at < len(data):
        kind = data[at]
        size, start = number(at + 1)
        at = start + size
        if kind == 0:
            length, name = number(start)
            if data[name : name + length].startswith(b"res:"):
                files[data[name + 4 : name + length].decode()] = data[name + length : at]
    return files


def card(text: str) -> dict[str, str]:
    return dict(line.split("=", 1) for line in text.splitlines() if "=" in line and not line.startswith("#"))


def shows(game: dict) -> str:
    """What a demo puts forward: the ability, then its details."""
    if "shows" not in game:
        return ""
    ability, details = (html.escape(part) for part in game["shows"].split(": ", 1))
    return f'          <p class="shows"><strong>{ability}</strong>: {details}</p>\n'


def main() -> int:
    shutil.rmtree(OUT, ignore_errors=True)
    # Browsers keep files for ten minutes: each version has its own folder, so that old and new scripts never mix.
    core = SOFTWARE / "build/console_core.wasm"
    parts = [SOFTWARE / "web" / name for name in PLAYER]
    version = hashlib.sha256(b"".join(part.read_bytes() for part in [*parts, core])).hexdigest()[:12]
    folder = OUT / "play" / version
    (folder / "carts").mkdir(parents=True)
    (OUT / "games").mkdir()
    for part in parts:
        shutil.copy(part, folder if part.name != "index.html" else OUT / "play")
    (OUT / "play/version.txt").write_text(version)
    player = OUT / "play/index.html"
    title = "<title>Fablecart</title>"
    script = '<script type="module" src="main.js"></script>'
    beside = ['href="page.css"', 'src="start.js"']
    page = player.read_text()
    assert all(part in page for part in [title, script, *beside]), "index.html changed: correct build_site.py"
    for part in beside:
        page = page.replace(part, part.replace('="', f'="{version}/'))
    player.write_text(page.replace(title, f"{title}\n    {SHARE}").replace(script, START.replace("VERSION", version)))
    shutil.copy(core, folder / "carts")
    for game in GAMES:
        cart = OUT / f"games/{game['file']}.wasm"
        shutil.copy(ROOT / game["source"], cart)
        files = packed(cart)
        told = card(files.get("cart.txt", b"").decode())
        game["title"] = told.get("title") or game["title"]
        game["category"] = told.get("category", "game")
        game["text"] = told["description.en"]
        if int(told.get("players", 1)) > 1:
            game["keys"] = f"1 to {told['players']} players. {game['keys']}"
        if "*cover.png" in files:
            cart.with_suffix(".png").write_bytes(files["*cover.png"])
            continue
        # Our own demos have no cover: a picture of a played game.
        inputs = ["--inputs", str(ROOT / game["inputs"])] if "inputs" in game else []
        subprocess.run([SOFTWARE / "target/release/fablecart", "run", cart, *inputs, "--frames", str(game["frame"]), "--png", cart.with_suffix(".png")],
                       check=True, capture_output=True)
    cards = {category: "\n".join(CARD.format(**{k: html.escape(str(v)) for k, v in game.items()} | {"shows": shows(game)}) for game in GAMES if game["category"] == category)
             for category in ("game", "demo")}
    (OUT / "index.html").write_text(PAGE.format(site=SITE, share=SHARE, games=cards["game"], demos=cards["demo"]))
    shutil.copy(ROOT / "docs/images/banner.png", OUT)
    shutil.copy(ROOT / "assets/icon/fablecart.ico", OUT / "favicon.ico")
    manifests = [SOFTWARE / "core/Cargo.toml", SOFTWARE / "libraries/voxel/Cargo.toml", *(ROOT / game["manifest"] for game in GAMES if "manifest" in game)]
    (OUT / "THIRD-PARTY.txt").write_text(notices("This site", [(manifest, "wasm32-unknown-unknown") for manifest in manifests]))
    # GitHub Pages must serve the files as they are.
    (OUT / ".nojekyll").touch()

    problems = 0
    for file in sorted(f for f in OUT.rglob("*") if f.is_file()):
        for found in sorted(set(PERSONAL.findall(file.read_bytes()))):
            problems += 1
            print(f"{file.relative_to(OUT)}: contains {found.decode()}")
    if problems:
        print("the site is not ready to be published")
        return 1
    size = sum(f.stat().st_size for f in OUT.rglob("*") if f.is_file())
    print(f"dist/site: {len(GAMES)} games and demos, {size // 1024} KB, nothing personal inside")
    return 0


GAMES = json.loads((ROOT / "tools/site/games.json").read_text())

if __name__ == "__main__":
    sys.exit(main())
