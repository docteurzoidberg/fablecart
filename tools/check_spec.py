#!/usr/bin/env python3
"""Checks that docs/spec matches the prototype: ABI functions, constants and headless options."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROTOTYPE = ROOT / "prototypes/p2-abi"
SPEC = ROOT / "docs/spec"

# (source file, constant, value in the code, sheet, text that states it)
CONSTANTS = [
    ("core/src/lib.rs", "WIDTH", "320", "video.md", "320×240"),
    ("core/src/lib.rs", "HEIGHT", "240", "video.md", "320×240"),
    ("core/src/lib.rs", "MAX_IMAGES", "1024", "video.md", "1024 images"),
    ("core/src/lib.rs", "MAX_SPRITES", "512", "video.md", "512 par image"),
    ("core/src/lib.rs", "MAX_TRANSFER", "128 * 1024", "memory.md", "128 Ko au plus par"),
    ("core/src/planes.rs", "PLANES", "5", "video.md", "4 plans qui défilent et 1 plan fixe"),
    ("core/src/loader.rs", "MAX_MEMORY_PAGES", "256", "memory.md", "16 Mo au plus"),
    ("core/src/sound.rs", "VOICES", "16", "sound.md", "16 voix"),
    ("core/src/sound.rs", "MAX_SAMPLES", "64", "sound.md", "64 échantillons"),
    ("core/src/sound.rs", "MAX_SOUND_BYTES", "2 * 1024 * 1024", "sound.md", "2 Mo pour tous"),
    ("core/src/sound.rs", "RATE", "48_000", "sound.md", "48 kHz stéréo"),
    ("core/src/lib.rs", "MAX_SOUND_FILE", "8 * 1024 * 1024", "sound.md", "8 Mo au plus"),
    ("native/src/main.rs", "CALL_BUDGET", "40", "cpu.md", "plus de 2 secondes"),
]


def documented_functions(text: str) -> dict[str, int]:
    """Name and argument count of the functions listed in the contract section of a sheet."""
    section = text.partition("## Fonctions du contrat")[2]
    rows = [line.split("|")[1] for line in section.splitlines() if line.startswith("|")]
    calls = re.findall(r"`(\w+)\(([^)]*)\)`", " ".join(rows))
    return {name: len([a for a in args.split(",") if a.strip()]) for name, args in calls}


def main() -> int:
    problems = []
    documented: dict[str, int] = {}
    for sheet in sorted(SPEC.glob("*.md")):
        for name, count in documented_functions(sheet.read_text()).items():
            if name in documented:
                problems.append(f"{name}: documented twice")
            documented[name] = count

    host = (PROTOTYPE / "native/src/main.rs").read_text()
    provided = {}
    for name, args in re.findall(r'func_wrap\(M, "(\w+)", (?:move )?\|([^|]*)\|', host):
        provided[name] = len(args.split(",")) - 1  # without the caller
    for name in sorted(provided.keys() | documented.keys()):
        if name not in documented:
            problems.append(f"{name}: in the console, missing from docs/spec")
        elif name not in provided:
            problems.append(f"{name}: in docs/spec, missing from the console")
        elif documented[name] != provided[name]:
            problems.append(f"{name}: {provided[name]} arguments in the console, {documented[name]} in docs/spec")

    options = set(re.findall(r'"(--[a-z-]+)"', host))
    listed = set(re.findall(r"`(--[a-z-]+)", (SPEC / "agent-tools.md").read_text()))
    for option in sorted(options ^ listed):
        problems.append(f"{option}: only in {'the console' if option in options else 'agent-tools.md'}")

    for file, constant, value, sheet, statement in CONSTANTS:
        found = re.search(rf"const {constant}: \w+ = ([^;]+);", (PROTOTYPE / file).read_text())
        if not found or found[1] != value:
            problems.append(f"{constant}: {found[1] if found else 'not found'} in the code, {value} expected by {sheet}")
        if statement not in (SPEC / sheet).read_text():
            problems.append(f"{sheet}: does not state \"{statement}\" ({constant})")

    print("\n".join(problems) or f"docs/spec: OK, {len(provided)} functions, {len(CONSTANTS)} constants, {len(options)} options")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
