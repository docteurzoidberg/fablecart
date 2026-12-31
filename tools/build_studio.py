#!/usr/bin/env python3
"""Makes the repository of the players, fablecart-studio: guide for their agent, installation, examples, and an empty folder for their games.

    python3 tools/build_studio.py            in dist/studio
    python3 tools/build_studio.py FOLDER     in a copy of that repository: replaces everything, except .git and games

The texts are in studio/, the examples are games/ and demos/ as they are here. Nothing is corrected in the result: change the source and run it again.
Refuses to finish when a text is wrong: languages that differ, link that leads nowhere, unknown command, personal path.
"""
import re
import shutil
import subprocess
import sys
from pathlib import Path

from build_site import PERSONAL, ROOT, SOFTWARE
from check_spec import compare_pair

STUDIO = ROOT / "studio"
PLAY = "https://docteurzoidberg.github.io/fablecart/play/?cart=../games/{}.wasm"
MARK = "{{EXAMPLES}}\n"
# Not an example to follow: it measures computers.
LEFT_OUT = {"benchmark"}
# Folder: name, what the player sees in both languages, what an agent finds there. The easiest ones first.
EXAMPLES = {
    "rock-shooter": ("Rock Shooter", "a small complete game", "un petit jeu complet",
                     "the shortest complete game, in one file: title, enemies, score, saved best score, sounds"),
    "swarm": ("Swarm", "512 sprites at once", "512 sprites à la fois", "many sprites, turned, enlarged and colored from one drawing"),
    "living-colors": ("Living Colors", "a village, from the day to the night", "un village, du jour à la nuit",
                      "palettes: day and night, water, fire, without drawing again"),
    "airship": ("Airship", "a flight seen from the side, from above, from behind", "un vol vu de côté, d'en haut, puis de derrière",
                "planes: parallax, rotation and zoom, floor in perspective, sprites placed on them"),
    "sound-room": ("Sound Room", "sounds and songs, with the mouse", "des sons et des musiques, à la souris", "sounds, songs, samples, echo, and the mouse"),
    "voxel-flight": ("Voxel Flight", "a flight over a valley of cubes", "un vol au-dessus d'une vallée de cubes", "the voxel library: landscape, textures, things placed in it"),
    "lantern-keep": ("Lantern Keep", "a platform game in a castle, for one or two", "un jeu de plateforme dans un château, seul ou à deux",
                     "platforms, levels drawn as text, light and darkness, two players, a robot that proves that the game can be won"),
    "cat-burglar": ("Cat Burglar", "a cat steals fish out of the sight of the merchants", "un chat vole des poissons à l'insu des marchands",
                    "stealth: what each person sees, drawn on the ground, noises that attract, pursuits, a level per map, stars and progress that are saved"),
    "small-time": ("Small Time", "a city, cars and the police", "une ville, des voitures et la police",
                   "a big map, vehicles, crowds and pursuits that stay light, missions, menus"),
    "voxel-strike": ("Voxel Strike", "a shooter in relief, with bosses", "un jeu de tir en relief, avec des boss", "**in Rust**: models made of cubes, stages, bosses, explosions"),
}


def sources(folder: Path) -> list[Path]:
    """The files of a folder, without what is built there."""
    listed = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "."], cwd=folder, check=True, capture_output=True, text=True).stdout
    return [folder / name for name in listed.split("\0") if name and (folder / name).exists()]


def copy(source: Path, target: Path) -> None:
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy(source, target)


def table(language: str) -> str:
    rows = {"agent": "| Folder | Read it for |\n|---|---|\n", "en": "| Game | What it is |\n|---|---|\n", "fr": "| Jeu | Ce que c'est |\n|---|---|\n"}[language]
    for folder, (title, english, french, agent) in EXAMPLES.items():
        rows += f"| `examples/{folder}` | {agent} |\n" if language == "agent" else f"| [{title}]({PLAY.format(folder)}) | {english if language == 'en' else french} |\n"
    return rows


def fill(out: Path) -> None:
    for file in sources(STUDIO):
        copy(file, out / file.relative_to(STUDIO))
    for name, language in (("AGENTS.md", "agent"), ("README.md", "en"), ("README.fr.md", "fr")):
        text = (out / name).read_text()
        if text.count(MARK) != 1:
            sys.exit(f"studio/{name}: one line {MARK.strip()} is expected")
        (out / name).write_text(text.replace(MARK, table(language)))
    found = {path.parent.name: path.parent for kind in ("games", "demos") for path in (ROOT / kind).glob("*/game")}
    if set(found) - LEFT_OUT != set(EXAMPLES):
        sys.exit(f"tools/build_studio.py: EXAMPLES does not match games/ and demos/: {', '.join(sorted(set(found) - LEFT_OUT ^ set(EXAMPLES)))}")
    for name in EXAMPLES:
        for file in sources(found[name]):
            copy(file, out / "examples" / name / file.relative_to(found[name]))
        sdk = out / "examples" / name / "sdk"
        # The same as "fablecart new": the functions, to read, and what Rust needs to compile.
        if (found[name] / "Cargo.toml").exists():
            copy(SOFTWARE / "command/templates/rust/files/sdk/Cargo.toml", sdk / "Cargo.toml")
            copy(SOFTWARE / "languages/rust/src/lib.rs", sdk / "src/lib.rs")
        else:
            copy(SOFTWARE / "languages/typescript/sdk/cart-sdk.d.ts", sdk / "cart-sdk.d.ts")
            copy(SOFTWARE / "libraries/voxel/typescript/voxel.d.ts", sdk / "voxel.d.ts")
    copy(ROOT / "LICENSE", out / "LICENSE")
    (out / ".gitignore").write_text("# Made when an example is played or tried. A game has its own .gitignore.\n/examples/*/dist/\n/examples/*/out/\n/examples/*/target/\n")
    (out / "games").mkdir(exist_ok=True)
    (out / "games/.gitkeep").touch()


def problems(out: Path) -> list[str]:
    found = compare_pair(out / "README.md", out / "README.fr.md", "studio/README")
    help_text = (SOFTWARE / "command/src/main.rs").read_text().split('const HELP: &str = "', 1)[1].split('";', 1)[0]
    commands = set(re.findall(r"^fablecart (\w+)", help_text, re.M))
    texts = [file for file in out.rglob("*.md") if not file.is_relative_to(out / "examples") and not file.is_relative_to(out / "games")]
    for file in texts:
        text, name = file.read_text(), file.relative_to(out)
        # In code only: a sentence may have "Fablecart" followed by any word.
        code = "\n".join(re.findall(r"^ {4,}.+$|`[^`\n]+`", text, re.M))
        found += [f"{name}: unknown command {word}" for word in re.findall(r"(?:current/fablecart|FABLECART|`fablecart) ([a-z]\w*)", code) if word not in commands]
        found += [f"{name}: broken link {link}" for link in re.findall(r"\]\(([^):]+)\)", text) if not (file.parent / link.partition("#")[0]).exists()]
        found += [f"{name}: {path} does not exist" for path in re.findall(r"(?:\.claude|examples)/[\w./-]*\w", code) if not (out / path).exists()]
        if "{{" in text:
            found.append(f"{name}: a mark was not replaced")
    ours = [file for file in out.rglob("*") if file.is_file() and not {".git", "games"} & set(file.relative_to(out).parts[:1])]
    return found + [f"{file.relative_to(out)}: contains {word.decode()}" for file in ours for word in sorted(set(PERSONAL.findall(file.read_bytes())))]


def main() -> int:
    out = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ROOT / "dist/studio"
    if out.exists() and any(out.iterdir()) and not (out / "AGENTS.md").exists() and [entry.name for entry in out.iterdir()] != [".git"]:
        sys.exit(f"{out} is not a copy of fablecart-studio: nothing was changed")
    out.mkdir(parents=True, exist_ok=True)
    for entry in out.iterdir():
        if entry.name not in (".git", "games"):
            shutil.rmtree(entry) if entry.is_dir() else entry.unlink()
    fill(out)
    if wrong := problems(out):
        print("\n".join(wrong), "the repository of the players is not ready", sep="\n")
        return 1
    files = [file for file in out.rglob("*") if file.is_file() and ".git" not in file.relative_to(out).parts]
    print(f"{out.name}: OK, {len(EXAMPLES)} examples, {len(files)} files, {sum(file.stat().st_size for file in files) / 1e6:.1f} MB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
