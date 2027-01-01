#!/usr/bin/env python3
"""Checks that docs/spec matches the console (functions, constants, options of `fablecart run FILE.wasm`), and that both languages match."""
import re
import sys
from itertools import zip_longest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOFTWARE = ROOT / "software"
SPEC = ROOT / "docs/spec"

# (source file, constant, value in the code, sheet, text that states it in English, in French)
CONSTANTS = [
    ("core/src/lib.rs", "WIDTH", "320", "video", "320×240", "320×240"),
    ("core/src/lib.rs", "HEIGHT", "240", "video", "320×240", "320×240"),
    ("core/src/lib.rs", "MAX_IMAGES", "1024", "video", "1024 images", "1024 images"),
    ("core/src/pictures.rs", "MAX_VIDEO_BYTES", "4 * 1024 * 1024", "video", "4 MB for all the images", "4 Mo pour toutes les images"),
    ("core/src/lib.rs", "MAX_SAVE", "64 * 1024", "memory", "| Player save | 64 KB", "| Sauvegarde du joueur | 64 Ko"),
    ("core/src/card.rs", "MAX_PLAYERS", "4", "input", "| 1 to 4,", "| 1 à 4,"),
    ("core/src/lib.rs", "MAX_SPRITES", "512", "video", "512 per frame", "512 par image"),
    ("core/src/lib.rs", "MAX_TRANSFER", "128 * 1024", "memory", "128 KB at most", "128 Ko au plus par"),
    ("core/src/planes.rs", "PLANES", "5", "video", "4 scrolling planes and 1 fixed plane", "4 plans qui défilent et 1 plan fixe"),
    ("core/src/loader.rs", "MAX_MEMORY_PAGES", "256", "memory", "16 MB at most", "16 Mo au plus"),
    ("core/src/sprites_text.rs", "MAX_TEXTURES", "15", "pictures", "15 at the same time", "15 à la fois"),
    ("core/src/sprites_text.rs", "MAX_SPRITE_TEXT", "1024 * 1024", "pictures", "1 MB of text for all", "1 Mo de texte pour tous"),
    ("core/src/sprites_text.rs", "MAX_OPENED", "16 * 1024 * 1024", "pictures", "opens 16 MB at most", "ouvre 16 Mo au plus"),
    ("core/src/sprites_text.rs", "MAX_DESCRIBED", "512 * 1024", "pictures", "524,288 things at most", "524 288 choses au plus"),
    ("core/src/lib.rs", "MAX_LOG", "64 * 1024", "cpu", "64 KB in one frame, the rest is lost", "64 Ko dans une image, le reste est perdu"),
    ("core/src/sound.rs", "VOICES", "16", "sound", "16 voices", "16 voix"),
    ("core/src/sound.rs", "MAX_SAMPLES", "64", "sound", "64 samples", "64 échantillons"),
    ("core/src/sound.rs", "MAX_SOUND_BYTES", "2 * 1024 * 1024", "sound", "2 MB for all", "2 Mo pour tous"),
    ("core/src/sound.rs", "RATE", "48_000", "sound", "48 kHz stereo", "48 kHz stéréo"),
    ("core/src/lib.rs", "MAX_SOUND_FILE", "8 * 1024 * 1024", "sound", "8 MB at most", "8 Mo au plus"),
    ("core/src/work.rs", "FULL_LOAD", "20_000_000", "cpu", "20 million points", "20 millions de points"),
    ("core/src/pace.rs", "FROZEN", "2 * TURNS_PER_SECOND", "cpu", "2.4 billion points, two seconds of the console", "2,4 milliards de points, soit deux secondes de la console"),
    ("core/src/pace.rs", "START", "10", "cpu", "ten seconds for `init`", "dix secondes pour `init`"),
    ("native/src/machine.rs", "CALL_BUDGET", "200", "cpu", "10 seconds of real time", "10 secondes de temps réel"),
]
# (end of the file name, title of the contract section)
LANGUAGES = [(".md", "## Contract functions"), (".fr.md", "## Fonctions du contrat")]


def outline(text: str) -> list[tuple[str, str]]:
    """What must be the same in both languages: titles, table rows, state marks, items, code blocks and images."""
    found = []
    code = False
    for line in text.splitlines():
        if line.startswith("```"):
            code = not code
            found.append(("code block", line))
        elif not code:
            if kind := re.match(r"#+ |\||- |<img|<source|> \[!\w+\]", line):
                # A picture with words has a version for each language.
                images = " ".join(re.findall(r'src(?:set)?="([^"]+)"', line)).replace(".fr.", ".")
                found.append(("line", f"{kind[0]} {images}".strip()))
            found += [("mark", mark) for mark in re.findall("[✓◐○]", line)]
    return found


def compare_pair(english: Path, french: Path, name: str) -> list[str]:
    """The structure of a page in both languages."""
    problems = []
    texts = english.read_text(), french.read_text()
    if not texts[0].startswith(f"**English** · [Français]({french.name})\n") or not texts[1].startswith(f"[English]({english.name}) · **Français**\n"):
        problems.append(f"{name}: both versions must start with the links to choose the language")
    for number, (first, second) in enumerate(zip_longest(*map(outline, texts))):
        if first != second:
            problems.append(f"{name}: the two languages differ at element {number + 1}: {first} in English, {second} in French")
            break
    return problems


def compare_languages() -> list[str]:
    problems = []
    for english in [ROOT / "README.md", ROOT / "software/README.md", *sorted(p for p in SPEC.glob("*.md") if not p.name.endswith(".fr.md"))]:
        french = english.with_suffix(".fr.md")
        name = str(english.relative_to(ROOT))
        problems += compare_pair(english, french, name) if french.exists() else [f"{name}: no French version"]
    for french in SPEC.glob("*.fr.md"):
        if not french.with_name(french.name.replace(".fr.md", ".md")).exists():
            problems.append(f"{french.name}: no English version")
    return problems


def ours_only(text: str) -> list[str]:
    """What the sheets of a game cannot lead to: "fablecart new" copies them without the paragraphs that begin with "Code:"."""
    paragraphs = [p for p in text.split("\n\n") if not p.startswith("Code: ")]
    return re.findall(r"(?:software|plans|demos)/[\w./-]+|\(study, \w+\)|step P\d+", "\n\n".join(paragraphs))


def documented_functions(text: str, title: str) -> dict[str, int]:
    """Name and argument count of the functions listed in the contract section of a sheet."""
    section = text.partition(title)[2]
    rows = [line.split("|")[1] for line in section.splitlines() if line.startswith("|")]
    calls = re.findall(r"`(\w+)\(([^)]*)\)`", " ".join(rows))
    return {name: len([a for a in args.split(",") if a.strip()]) for name, args in calls}


def main() -> int:
    problems = compare_languages()
    for sheet in sorted(p for p in SPEC.glob("*.md") if not p.name.endswith(".fr.md") and p.name != "README.md"):
        problems += [f"{sheet.name}: a game has this sheet, but not {name}: put it in a paragraph that begins with \"Code:\"" for name in ours_only(sheet.read_text())]
    host = "".join((SOFTWARE / name).read_text() for name in ("command/src/alone.rs", "native/src/machine.rs"))
    provided = {}
    for name, args in re.findall(r'func_wrap\(M, "(\w+)", (?:move )?\|([^|]*)\|', host):
        provided[name] = len(args.split(",")) - 1  # without the caller
    listed = set(re.findall(r'\("(\w+)", "[a-z:]*"\)', (SOFTWARE / "core/src/contract.rs").read_text()))
    for name in sorted(listed ^ provided.keys()):
        problems.append(f"{name}: only in {'core/src/contract.rs' if name in listed else 'the console'}")
    signatures = re.findall(r'\("(\w+)", "([a-z:]*)"\)', (SOFTWARE / "core/src/contract.rs").read_text())
    types = {"i": "i32", "f": "f32", "d": "f64"}
    written = []
    for name, signature in signatures:
        taken, _, given = signature.partition(":")
        written.append(f"{name}({', '.join(types[t] for t in taken)})" + (f" -> {types[given]}" if given else ""))
    for suffix, _ in LANGUAGES:
        text = (SPEC / f"contract{suffix}").read_text()
        if f"{len(written)} " not in text or "\n".join(sorted(written)) not in text:
            problems.append(f"contract{suffix}: its functions are not those of core/src/contract.rs")
    options = set(re.findall(r'"(--[a-z-]+)"', host))

    for suffix, title in LANGUAGES:
        documented: dict[str, int] = {}
        for sheet in sorted(p for p in SPEC.glob("*.md") if p.name.endswith(".fr.md") == (suffix == ".fr.md")):
            for name, count in documented_functions(sheet.read_text(), title).items():
                if name in documented:
                    problems.append(f"{name}: documented twice in *{suffix}")
                documented[name] = count
        for name in sorted(provided.keys() | documented.keys()):
            if name not in documented:
                problems.append(f"{name}: in the console, missing from docs/spec/*{suffix}")
            elif name not in provided:
                problems.append(f"{name}: in docs/spec/*{suffix}, missing from the console")
            elif documented[name] != provided[name]:
                problems.append(f"{name}: {provided[name]} arguments in the console, {documented[name]} in docs/spec/*{suffix}")
        listed = set(re.findall(r"`(--[a-z-]+)", (SPEC / f"agent-tools{suffix}").read_text().partition("`fablecart run CART")[2]))
        for option in sorted(options ^ listed):
            problems.append(f"{option}: only in {'the console' if option in options else f'agent-tools{suffix}'}")

    for file, constant, value, sheet, *statements in CONSTANTS:
        found = re.search(rf"const {constant}: \w+ = ([^;]+);", (SOFTWARE / file).read_text())
        if not found or found[1] != value:
            problems.append(f"{constant}: {found[1] if found else 'not found'} in the code, {value} expected by {sheet}.md")
        for (suffix, _), statement in zip(LANGUAGES, statements, strict=True):
            if statement not in (SPEC / (sheet + suffix)).read_text():
                problems.append(f"{sheet}{suffix}: does not state \"{statement}\" ({constant})")

    print("\n".join(problems) or f"docs/spec: OK, {len(provided)} functions, {len(CONSTANTS)} constants, {len(options)} options, 2 languages")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
