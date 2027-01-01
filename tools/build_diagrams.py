#!/usr/bin/env python3
"""Draws the diagrams of the README and of docs/guide as SVG files, in docs/images, one for each language. Needs nothing else than Python.

Each one also has a "-phone" version, narrow and high: there, the letters of the large one would be too small to read. The pages show it
on a narrow screen only, with <picture>.

    python3 tools/build_diagrams.py
"""
import re
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs/images"
GAMEPADS = ROOT / "software/web/gamepads.js"
WIDTH, PHONE = 880, 400
FONT = "system-ui, -apple-system, 'Segoe UI', Roboto, 'Noto Sans', sans-serif"
# The diagram has its own background: it is the same on a light page and on a dark one.
BACK, CARD, EDGE, TEXT, SOFT, ARROW = "#1a1c2c", "#29304a", "#4a5578", "#f4f4f4", "#a9b4cc", "#7d8bb0"
YELLOW, GREEN, BLUE, RED = "#ffcd75", "#38b764", "#41a6f6", "#ff7a6b"

# English, then French.
ARCHITECTURE = {
    "": {
        "cartridge": "CARTRIDGE", "one": "a single .wasm file",
        "parts": [("The game", "TypeScript or Rust"), ("Images, sounds, maps", "read from text and PNG files"), ("Libraries", "voxel landscapes…")],
        "door": "The only way out: a closed list of functions",
        "core": "CORE OF THE CONSOLE", "work": "draws the picture · computes the sound · counts the work",
        "hosts": [("Browser", "to play and to share"), ("Without a window", "for the agents"), ("Window", "Linux, Windows, Mac")],
    },
    ".fr": {
        "cartridge": "CARTOUCHE", "one": "un seul fichier .wasm",
        "parts": [("Le jeu", "TypeScript ou Rust"), ("Images, sons, cartes", "lus dans des textes et des PNG"), ("Librairies", "paysages en voxels…")],
        "door": "La seule sortie : une liste fermée de fonctions",
        "core": "CŒUR DE LA CONSOLE", "work": "dessine l'image · calcule le son · compte le travail",
        "hosts": [("Navigateur", "pour jouer et partager"), ("Sans fenêtre", "pour les agents"), ("Fenêtre", "Linux, Windows, Mac")],
    },
}

LOOP = {
    "": {
        "steps": [("You", "describe your game"), ("Your agent", "writes the game"), ("The console", "plays it alone"), ("You", "play")],
        "back": "pictures, sounds, values, errors", "again": "until it works",
    },
    ".fr": {
        "steps": [("Toi", "tu décris ton jeu"), ("Ton agent", "écrit le jeu"), ("La console", "y joue seule"), ("Toi", "tu joues")],
        "back": "images, sons, valeurs, erreurs", "again": "jusqu'à ce que ça marche",
    },
}

# Steps one after the other: what each one is, then what happens.
INSTALL = {
    "": [("You", "copy the folder"), ("Your agent", "installs the console"), ("You", "describe your game"), ("You", "play")],
    ".fr": [("Toi", "tu copies le dossier"), ("Ton agent", "installe la console"), ("Toi", "tu décris ton jeu"), ("Toi", "tu joues")],
}
PUBLISH = {
    "": [("Once", "account and key"), ("Your agent", "checks the game"), ("You", "agree to the address"), ("Online", "everyone can play")],
    ".fr": [("Une fois", "un compte et une clé"), ("Ton agent", "vérifie le jeu"), ("Toi", "tu acceptes l'adresse"), ("En ligne", "tout le monde y joue")],
}
INSTALL_COLORS, PUBLISH_COLORS, LOOP_COLORS = (YELLOW, BLUE, YELLOW, YELLOW), (YELLOW, BLUE, YELLOW, GREEN), (YELLOW, BLUE, GREEN, YELLOW)

BUTTONS = {
    "": {"keyboard": "KEYBOARD", "gamepad": "GAMEPAD", "Enter": "Enter", "ShiftRight": "right Shift"},
    ".fr": {"keyboard": "CLAVIER", "gamepad": "MANETTE", "Enter": "Entrée", "ShiftRight": "Maj droite"},
}
# Names of the buttons of the console by number, and their color here.
NAMES = ["←", "→", "↑", "↓", "A", "B", "START", "SELECT", "X", "Y", "L", "R"]
COLORS = [SOFT] * 4 + [RED, YELLOW, SOFT, SOFT, BLUE, GREEN, SOFT, SOFT]
# Where each key is drawn: x, y, width.
KEYS = {
    "KeyE": (72, 70, 56), "KeyR": (134, 70, 56), "KeyS": (28, 132, 56), "KeyD": (90, 132, 56), "KeyX": (56, 194, 56), "KeyC": (118, 194, 56),
    "Enter": (212, 132, 96), "ShiftRight": (212, 194, 96), "ArrowUp": (386, 132, 56), "ArrowLeft": (324, 194, 56), "ArrowDown": (386, 194, 56), "ArrowRight": (448, 194, 56),
}


def box(x: int, y: int, width: int, height: int, fill: str, edge: str) -> str:
    return f'<rect x="{x}" y="{y}" width="{width}" height="{height}" rx="8" fill="{fill}" stroke="{edge}" stroke-width="2"/>'


def text(x: int, y: int, words: str, size: int, color: str, bold: bool = False, anchor: str = "middle") -> str:
    weight = ' font-weight="700"' if bold else ""
    return f'<text x="{x}" y="{y}" font-size="{size}" fill="{color}" text-anchor="{anchor}"{weight}>{escape(words)}</text>'


def arrow(x: int, top: int, bottom: int) -> str:
    return (f'<path d="M{x} {top}V{bottom - 8}" stroke="{ARROW}" stroke-width="3" fill="none"/>'
            f'<path d="M{x - 8} {bottom - 11}h16l-8 11z" fill="{ARROW}"/>')


def svg(height: int, shapes: list[str], width: int = WIDTH) -> str:
    back = f'<rect width="{width}" height="{height}" rx="14" fill="{BACK}"/>'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" font-family="{FONT}">\n'
            + "\n".join([back, *shapes]) + "\n</svg>\n")


# The four boxes of a row: places, width, space between them, top and height.
LEFT, STEP, GAP, TOP, TALL = [20 + i * 220 for i in range(4)], 180, 40, 24, 84


def row(steps: list[tuple[str, str]], colors: tuple[str, ...]) -> list[str]:
    width, gap, top, tall = STEP, GAP, TOP, TALL
    middle = top + tall // 2
    shapes = []
    for i, (x, (title, detail), edge) in enumerate(zip(LEFT, steps, colors, strict=True)):
        shapes += [box(x, top, width, tall, CARD, edge), text(x + width // 2, top + 37, title, 18, TEXT, bold=True), text(x + width // 2, top + 62, detail, 15, SOFT)]
        if i:
            shapes += [f'<path d="M{x - gap + 2} {middle}H{x - 10}" stroke="{ARROW}" stroke-width="3" fill="none"/>', f'<path d="M{x - 13} {middle - 8}v16l11 -8z" fill="{ARROW}"/>']
    return shapes


def loop(words: dict) -> str:
    shapes, width, top, tall = row(words["steps"], LOOP_COLORS), STEP, TOP, TALL
    agent, console, low = LEFT[1] + width // 2, LEFT[2] + width // 2, top + tall + 46
    shapes += [f'<path d="M{console} {top + tall + 2}V{low}H{agent}V{top + tall + 11}" stroke="{ARROW}" stroke-width="3" fill="none"/>',
               f'<path d="M{agent - 8} {top + tall + 14}h16l-8 -11z" fill="{ARROW}"/>',
               text((agent + console) // 2, low + 26, words["back"], 15, TEXT), text((agent + console) // 2, low + 48, words["again"], 14, SOFT)]
    return svg(224, shapes)


def architecture(words: dict) -> str:
    columns = [(40 + i * 272, 256) for i in range(3)]
    shapes = [box(20, 20, 840, 138, "none", YELLOW),
              text(40, 52, words["cartridge"], 17, YELLOW, bold=True, anchor="start"), text(840, 52, words["one"], 15, SOFT, anchor="end")]
    for (x, width), (title, detail) in zip(columns, words["parts"], strict=True):
        shapes += [box(x, 70, width, 70, CARD, EDGE), text(x + width // 2, 100, title, 17, TEXT, bold=True), text(x + width // 2, 124, detail, 14, SOFT)]
    shapes += [arrow(440, 158, 222), text(460, 196, words["door"], 15, TEXT, anchor="start")]
    shapes += [box(20, 224, 840, 84, "#1f3d3a", GREEN), text(440, 258, words["core"], 17, GREEN, bold=True), text(440, 287, words["work"], 16, TEXT)]
    for (x, width), (title, detail) in zip(columns, words["hosts"], strict=True):
        shapes += [arrow(x + width // 2, 308, 366), box(x, 368, width, 78, CARD, BLUE),
                   text(x + width // 2, 401, title, 17, TEXT, bold=True), text(x + width // 2, 426, detail, 14, SOFT)]
    return svg(470, shapes)


def keys_of_the_page() -> dict[str, int]:
    table = re.search(r"export const KEYS = \{(.*?)\};", GAMEPADS.read_text(), re.S)[1]
    keys = {key: int(button) for key, button in re.findall(r"(\w+): (\d+)", table)}
    if keys.keys() != KEYS.keys():
        raise SystemExit(f"{GAMEPADS.name} has other keys than this diagram: {sorted(keys.keys() ^ KEYS.keys())}")
    return keys


def buttons(words: dict) -> str:
    keys = keys_of_the_page()
    shapes = [text(28, 46, words["keyboard"], 17, YELLOW, bold=True, anchor="start"), text(560, 46, words["gamepad"], 17, YELLOW, bold=True, anchor="start")]
    for key, (x, y, width) in KEYS.items():
        button = keys[key]
        shapes.append(box(x, y, width, 56, CARD, COLORS[button] if button > 3 else EDGE))
        if button < 4:
            shapes.append(text(x + width // 2, y + 36, NAMES[button], 22, TEXT, bold=True))
        else:
            shapes += [text(x + width // 2, y + 23, words.get(key, key[-1]), 14, SOFT), text(x + width // 2, y + 45, NAMES[button], 18, COLORS[button], bold=True)]
    # The four buttons of a gamepad have the places of the console, whatever is written on them.
    shapes.append(f'<rect x="560" y="96" width="292" height="154" rx="62" fill="{CARD}" stroke="{EDGE}" stroke-width="2"/>')
    for x, name in ((590, "L"), (762, "R")):
        shapes += [box(x, 66, 60, 26, CARD, EDGE), text(x + 30, 85, name, 15, SOFT, bold=True)]
    shapes += [f'<path d="M618 142h22v22h22v22h-22v22h-22v-22h-22v-22h22z" fill="{SOFT}"/>']
    for x, name in ((682, "SELECT"), (738, "START")):
        shapes += [f'<rect x="{x - 14}" y="196" width="28" height="10" rx="5" fill="{SOFT}"/>', text(x, 226, name, 11, SOFT)]
    for x, y, name in ((792, 142, "X"), (822, 172, "A"), (792, 202, "B"), (762, 172, "Y")):
        color = COLORS[NAMES.index(name)]
        shapes += [f'<circle cx="{x}" cy="{y}" r="16" fill="{color}"/>', text(x, y + 6, name, 16, BACK, bold=True)]
    return svg(276, shapes)


def column(steps: list[tuple[str, str]], colors: tuple[str, ...], top: int, left: int = 16, width: int = 368, tall: int = 72, step: int = 104, arrows: bool = True) -> list[str]:
    shapes = []
    for i, ((title, detail), edge) in enumerate(zip(steps, colors, strict=True)):
        y, middle = top + i * step, left + width // 2
        shapes += [box(left, y, width, tall, CARD, edge), text(middle, y + 31, title, 20, TEXT, bold=True), text(middle, y + 57, detail, 18, SOFT)]
        if i and arrows:
            shapes.append(arrow(middle, y - step + tall + 2, y - 2))
    return shapes


def steps_phone(steps: list[tuple[str, str]], colors: tuple[str, ...]) -> str:
    return svg(416, column(steps, colors, 16), PHONE)


def loop_phone(words: dict) -> str:
    # What comes back is written between the agent and the console, beside both arrows.
    (you, agent, console, player), (one, two, three, four) = words["steps"], LOOP_COLORS
    what, rest = words["back"].split(", ", 2)[:2], words["back"].split(", ", 2)[2]
    shapes = [*column([you, agent], (one, two), 16), *column([console, player], (three, four), 320)]
    shapes += [arrow(70, 194, 318), f'<path d="M330 318V205" stroke="{ARROW}" stroke-width="3" fill="none"/>', f'<path d="M322 208h16l-8 -11z" fill="{ARROW}"/>',
               text(200, 231, ", ".join(what) + ",", 18, TEXT), text(200, 256, rest, 18, TEXT), text(200, 288, words["again"], 18, SOFT)]
    return svg(512, shapes, PHONE)


def architecture_phone(words: dict) -> str:
    shapes = [box(8, 12, 384, 318, "none", YELLOW), text(24, 42, words["cartridge"], 19, YELLOW, bold=True, anchor="start"), text(376, 42, words["one"], 17, SOFT, anchor="end"),
              *column(words["parts"], (EDGE,) * 3, 58, 20, 360, 76, 86, arrows=False)]
    door, work = words["door"].split(": ") if ": " in words["door"] else words["door"].split(" : "), words["work"].split(" · ")
    shapes += [arrow(40, 330, 398), text(62, 360, door[0] + (" :" if " : " in words["door"] else ":"), 18, TEXT, anchor="start"), text(62, 384, door[1], 18, TEXT, anchor="start")]
    shapes += [box(8, 400, 384, 134, "#1f3d3a", GREEN), text(200, 430, words["core"], 19, GREEN, bold=True)]
    shapes += [text(200, 460 + i * 26, line, 18, TEXT) for i, line in enumerate(work)]
    shapes += [arrow(200, 534, 570), *column(words["hosts"], (BLUE,) * 3, 572, 8, 384, 76, 86, arrows=False)]
    return svg(832, shapes, PHONE)


# The keys of KEYS, in less width: the arrows go under the others.
PHONE_KEYS = {
    "KeyE": (72, 52, 60), "KeyR": (140, 52, 60), "KeyS": (20, 118, 60), "KeyD": (88, 118, 60), "KeyX": (52, 184, 60), "KeyC": (120, 184, 60),
    "Enter": (244, 118, 136), "ShiftRight": (244, 184, 136), "ArrowUp": (170, 266, 60), "ArrowLeft": (102, 332, 60), "ArrowDown": (170, 332, 60), "ArrowRight": (238, 332, 60),
}


def buttons_phone(words: dict) -> str:
    keys = keys_of_the_page()
    shapes = [text(20, 36, words["keyboard"], 19, YELLOW, bold=True, anchor="start"), text(20, 440, words["gamepad"], 19, YELLOW, bold=True, anchor="start")]
    for key, (x, y, width) in PHONE_KEYS.items():
        button, middle = keys[key], x + width // 2
        shapes.append(box(x, y, width, 60, CARD, COLORS[button] if button > 3 else EDGE))
        if button < 4:
            shapes.append(text(middle, y + 39, NAMES[button], 24, TEXT, bold=True))
        else:
            shapes += [text(middle, y + 24, words.get(key, key[-1]), 18, SOFT), text(middle, y + 50, NAMES[button], 20, COLORS[button], bold=True)]
    shapes.append(f'<rect x="20" y="490" width="360" height="190" rx="76" fill="{CARD}" stroke="{EDGE}" stroke-width="2"/>')
    for x, name in ((58, "L"), (272, "R")):
        shapes += [box(x, 456, 70, 32, CARD, EDGE), text(x + 35, 479, name, 19, SOFT, bold=True)]
    shapes.append(f'<path d="M90 546h26v26h26v26h-26v26h-26v-26h-26v-26h26z" fill="{SOFT}"/>')
    for x, name in ((172, "SELECT"), (234, "START")):
        shapes += [f'<rect x="{x - 17}" y="606" width="34" height="12" rx="6" fill="{SOFT}"/>', text(x, 642, name, 15, SOFT)]
    for x, y, name in ((306, 546, "X"), (344, 584, "A"), (306, 622, "B"), (268, 584, "Y")):
        shapes += [f'<circle cx="{x}" cy="{y}" r="20" fill="{COLORS[NAMES.index(name)]}"/>', text(x, y + 7, name, 20, BACK, bold=True)]
    return svg(696, shapes, PHONE)


def drawings() -> dict[Path, str]:
    every = (("architecture", architecture, ARCHITECTURE), ("loop", loop, LOOP), ("buttons", buttons, BUTTONS),
             ("install", lambda steps: svg(132, row(steps, INSTALL_COLORS)), INSTALL), ("publish", lambda steps: svg(132, row(steps, PUBLISH_COLORS)), PUBLISH),
             ("architecture-phone", architecture_phone, ARCHITECTURE), ("loop-phone", loop_phone, LOOP), ("buttons-phone", buttons_phone, BUTTONS),
             ("install-phone", lambda steps: steps_phone(steps, INSTALL_COLORS), INSTALL), ("publish-phone", lambda steps: steps_phone(steps, PUBLISH_COLORS), PUBLISH))
    return {OUT / f"{name}{language}.svg": draw(words) for name, draw, languages in every for language, words in languages.items()}


if __name__ == "__main__":
    for path, drawing in drawings().items():
        path.write_text(drawing)
        print(path.relative_to(ROOT))
