#!/usr/bin/env python3
"""Draws the diagrams of the README as SVG files, in docs/images, one for each language. Needs nothing else than Python.

    python3 tools/build_diagrams.py
"""
from html import escape
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "docs/images"
WIDTH = 880
FONT = "system-ui, -apple-system, 'Segoe UI', Roboto, 'Noto Sans', sans-serif"
# The diagram has its own background: it is the same on a light page and on a dark one.
BACK, CARD, EDGE, TEXT, SOFT, ARROW = "#1a1c2c", "#29304a", "#4a5578", "#f4f4f4", "#a9b4cc", "#7d8bb0"
YELLOW, GREEN, BLUE = "#ffcd75", "#38b764", "#41a6f6"

# English, then French.
ARCHITECTURE = {
    "": {
        "cartridge": "CARTRIDGE", "one": "a single .wasm file",
        "parts": [("The game", "TypeScript or Rust"), ("Images, sounds, maps", "read from text and PNG files"), ("Libraries", "voxel landscapes…")],
        "door": "The only way out: a closed list of functions",
        "core": "CORE OF THE CONSOLE", "work": "draws the picture · computes the sound · counts the work",
        "hosts": [("Browser", "to play and to share"), ("Without a window", "for the agents"), ("Window on Linux", "trial")],
    },
    ".fr": {
        "cartridge": "CARTOUCHE", "one": "un seul fichier .wasm",
        "parts": [("Le jeu", "TypeScript ou Rust"), ("Images, sons, cartes", "lus dans des textes et des PNG"), ("Librairies", "paysages en voxels…")],
        "door": "La seule sortie : une liste fermée de fonctions",
        "core": "CŒUR DE LA CONSOLE", "work": "dessine l'image · calcule le son · compte le travail",
        "hosts": [("Navigateur", "pour jouer et partager"), ("Sans fenêtre", "pour les agents"), ("Fenêtre sous Linux", "essai")],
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


def box(x: int, y: int, width: int, height: int, fill: str, edge: str, dashed: bool = False) -> str:
    dash = ' stroke-dasharray="6 5"' if dashed else ""
    return f'<rect x="{x}" y="{y}" width="{width}" height="{height}" rx="8" fill="{fill}" stroke="{edge}" stroke-width="2"{dash}/>'


def text(x: int, y: int, words: str, size: int, color: str, bold: bool = False, anchor: str = "middle") -> str:
    weight = ' font-weight="700"' if bold else ""
    return f'<text x="{x}" y="{y}" font-size="{size}" fill="{color}" text-anchor="{anchor}"{weight}>{escape(words)}</text>'


def arrow(x: int, top: int, bottom: int) -> str:
    return (f'<path d="M{x} {top}V{bottom - 8}" stroke="{ARROW}" stroke-width="3" fill="none"/>'
            f'<path d="M{x - 8} {bottom - 11}h16l-8 11z" fill="{ARROW}"/>')


def svg(height: int, shapes: list[str]) -> str:
    back = f'<rect width="{WIDTH}" height="{height}" rx="14" fill="{BACK}"/>'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} {height}" width="{WIDTH}" height="{height}" font-family="{FONT}">\n'
            + "\n".join([back, *shapes]) + "\n</svg>\n")


def loop(words: dict) -> str:
    width, gap, top, tall = 180, 40, 24, 84
    left = [20 + i * (width + gap) for i in range(4)]
    middle = top + tall // 2
    shapes = []
    for i, (x, (title, detail), edge) in enumerate(zip(left, words["steps"], (YELLOW, BLUE, GREEN, YELLOW), strict=True)):
        shapes += [box(x, top, width, tall, CARD, edge), text(x + width // 2, top + 37, title, 18, TEXT, bold=True), text(x + width // 2, top + 62, detail, 15, SOFT)]
        if i:
            shapes += [f'<path d="M{x - gap + 2} {middle}H{x - 10}" stroke="{ARROW}" stroke-width="3" fill="none"/>', f'<path d="M{x - 13} {middle - 8}v16l11 -8z" fill="{ARROW}"/>']
    agent, console, low = left[1] + width // 2, left[2] + width // 2, top + tall + 46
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
    for i, ((x, width), (title, detail)) in enumerate(zip(columns, words["hosts"], strict=True)):
        shapes += [arrow(x + width // 2, 308, 366), box(x, 368, width, 78, CARD, BLUE, dashed=i == 2),
                   text(x + width // 2, 401, title, 17, TEXT, bold=True), text(x + width // 2, 426, detail, 14, SOFT)]
    return svg(470, shapes)


if __name__ == "__main__":
    for name, draw, languages in (("architecture", architecture, ARCHITECTURE), ("loop", loop, LOOP)):
        for language, words in languages.items():
            path = OUT / f"{name}{language}.svg"
            path.write_text(draw(words))
            print(path.relative_to(OUT.parent.parent))
