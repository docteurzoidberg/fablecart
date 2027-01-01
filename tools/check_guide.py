#!/usr/bin/env python3
"""Checks that docs/guide is complete in both languages, and still true.

    python3 tools/check_guide.py                  every check
    python3 tools/check_guide.py --reviewed PAGE  PAGE (such as play-a-game) was read again, and agrees with the files that it follows
    python3 tools/check_guide.py --self-test      breaks copies of the guide, to see that each mistake is found

docs/guide/follows.json gives the files that each page depends on, as they were when it was last read. When one of them changes, the check
fails until somebody reads the page again. It cannot see a wrong translation: the skill console-docs says how to read one.
"""
import argparse
import hashlib
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from urllib.parse import unquote

import build_diagrams
from check_spec import ROOT, compare_pair

GUIDE = ROOT / "docs/guide"
FABLECART = ROOT / "software/target/release/fablecart"
SDK = ROOT / "software/languages/typescript/sdk/cart-sdk.d.ts"
# Code is the same in both languages, except in these blocks: what a person says to an agent, and what has no language.
TRANSLATED = {"text", ""}


def content(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()[:12]


def blocks(text: str) -> list[tuple[str, str]]:
    return re.findall(r"^```(\w*)\n(.*?)^```$", text, re.S | re.M)


def anchors(path: Path) -> set[str]:
    """The links that GitHub gives to the titles."""
    text = re.sub(r"^```.*?^```$", "", path.read_text(), flags=re.S | re.M)
    titles = re.findall(r"^#+ (.+)$", text, re.M)
    return {re.sub(r"[^\w\- ]", "", title.lower()).replace(" ", "-") for title in titles}


def check_links(page: Path, text: str) -> list[str]:
    problems = []
    for link in re.findall(r"\]\(([^)]+)\)", text) + re.findall(r'src="([^"]+)"', text):
        if re.match(r"https?:", link):
            continue
        file, _, anchor = unquote(link).partition("#")
        target = (page.parent / file).resolve() if file else page
        # The copies of the self-test link to files that were not copied.
        if not target.is_relative_to(ROOT) and not target.exists():
            target = GUIDE.joinpath(file).resolve()
        if not target.exists():
            problems.append(f"{page.name}: broken link {link}")
        elif anchor and anchor not in anchors(target):
            problems.append(f"{page.name}: no title for the link {link}")
    return problems


def check_commands(page: Path, text: str, help_text: str) -> list[str]:
    """The commands and the options of `fablecart`, in blocks and in sentences."""
    problems = []
    # Each line of the help begins with a command, or with one of its options.
    known: dict[str, set[str]] = {}
    current = ""
    for line in help_text.splitlines():
        if found := re.match(r"fablecart (\w+)", line):
            current = found[1]
        if current:
            known.setdefault(current, set()).update(re.findall(r"--[a-z-]+", line))
    lines = [line for kind, code in blocks(text) if kind == "bash" for line in code.splitlines()]
    lines += re.findall(r"`([^`\n]+)`", re.sub(r"^```.*?^```$", "", text, flags=re.S | re.M))
    for line in lines:
        if not (found := re.match(r"(?:\S*/)?fablecart (\w+)(.*)", line)):
            continue
        command, rest = found.groups()
        if command not in known:
            problems.append(f"{page.name}: unknown command in `{line}`")
            continue
        problems += [f"{page.name}: unknown option {option} in `{line}`" for option in re.findall(r"(?<!\S)--[a-z-]+", rest) if option not in known[command]]
    return problems


def check_functions(page: Path, text: str, functions: set[str]) -> list[str]:
    called = re.findall(r"`(\w+)\([^`]*\)`", text)
    return [f"{page.name}: the console has no function {name}()" for name in called if name not in functions | {"init", "update"}]


def play_examples(page: Path, text: str) -> list[str]:
    """Each example in TypeScript is a whole game: it must run without a warning."""
    problems = []
    examples = [code for kind, code in blocks(text) if kind == "ts"]
    for number, code in enumerate(examples, 1):
        with tempfile.TemporaryDirectory() as folder:
            game = Path(folder, "game")
            subprocess.run([FABLECART, "new", game, "--language", "typescript"], check=True, capture_output=True)
            (game / "game/src/main.ts").write_text(code)
            run = subprocess.run([FABLECART, "run", "--frames", "120"], cwd=game, capture_output=True, text=True)
            report = json.loads(run.stdout)
            if not report["ok"] or report["warnings"]:
                problems.append(f"{page.name}: example {number} fails: {report.get('error') or report['warnings']}")
    return problems


def check(guide: Path) -> list[str]:
    problems = []
    for path, drawing in build_diagrams.drawings().items():
        if not path.exists() or path.read_text() != drawing:
            problems.append(f"{path.name} is old: run tools/build_diagrams.py")
    help_text = subprocess.run([FABLECART, "--help"], check=True, capture_output=True, text=True).stdout
    functions = set(re.findall(r"export function (\w+)", SDK.read_text()))
    follows = json.loads((guide / "follows.json").read_text())
    english = {p.name.removesuffix(".md"): p for p in sorted(guide.glob("*.md")) if not p.name.endswith(".fr.md")}
    french = {p.name.removesuffix(".fr.md"): p for p in sorted(guide.glob("*.fr.md"))}

    problems += [f"{name}.fr.md: no English version" for name in french.keys() - english.keys()]
    problems += [f"{name}.md: no French version" for name in english.keys() - french.keys()]
    for name in sorted(english.keys() & french.keys()):
        pages = english[name], french[name]
        texts = [page.read_text() for page in pages]
        problems += compare_pair(*pages, name)
        code = [[(kind, body) for kind, body in blocks(text) if kind not in TRANSLATED] for text in texts]
        if code[0] != code[1]:
            problems.append(f"{name}: the code is not the same in both languages")
        problems += play_examples(pages[0], texts[0])
    for page in [*english.values(), *french.values()]:
        text = page.read_text()
        problems += check_links(page, text) + check_commands(page, text, help_text) + check_functions(page, text, functions)

    for name in sorted((english.keys() | french.keys()) - {"README"}):
        for index in ("README.md", "README.fr.md"):
            if f"]({name}{index.removeprefix('README')})" not in (guide / index).read_text():
                problems.append(f"{index}: does not list {name}")
        if not follows.get(name):
            problems.append(f"follows.json: which files does {name} depend on?")
    for name, files in follows.items():
        if name not in english:
            problems.append(f"follows.json: no page {name}")
        for file, seen in files.items():
            if not (ROOT / file).exists():
                problems.append(f"{name}: follows {file}, which does not exist any more")
            elif content(ROOT / file) != seen:
                problems.append(f"{name}: {file} has changed. Read the page again, correct it, then: python3 tools/check_guide.py --reviewed {name}")
    return problems


def reviewed(name: str) -> None:
    path = GUIDE / "follows.json"
    follows = json.loads(path.read_text())
    if name not in follows:
        sys.exit(f"{name} is not in follows.json: add it, with the files that it depends on")
    follows[name] = {file: content(ROOT / file) for file in follows[name]}
    path.write_text(json.dumps(follows, indent=2) + "\n")


def self_test() -> int:
    game = 'import { clear, frame } from "cart-sdk";\n\nexport function init(): void {}\n\nexport function update(): void {\n  clear(1 + (frame() % 2));\n}\n'

    def change(old: str, new: str, *files: str):
        def apply(guide: Path) -> None:
            for file in files or ("play-a-game.md", "play-a-game.fr.md"):
                text = (guide / file).read_text()
                assert old in text, f"{old} is not in {file}: correct this test"
                (guide / file).write_text(text.replace(old, new))
        return apply

    def add(text: str, *files: str):
        def apply(guide: Path) -> None:
            for file in files or ("play-a-game.md", "play-a-game.fr.md"):
                with (guide / file).open("a") as page:
                    page.write(text)
        return apply

    def forget(guide: Path) -> None:
        path = guide / "follows.json"
        path.write_text(re.sub(r'"[0-9a-f]{12}"', '"000000000000"', path.read_text(), count=1))

    # (mistake, what breaks the copy, what the check must say: nothing when the copy is right)
    trials = [
        ("nothing", lambda guide: None, None),
        ("a good example", add(f"\n```ts\n{game}```\n\n`clear(1)`\n"), None),
        ("a page without its twin", lambda guide: (guide / "play-a-game.fr.md").unlink(), "no French version"),
        ("a title in one language only", add("\n## More\n", "play-a-game.md"), "the two languages differ"),
        ("a renamed function", add("\n`clearAll(1)`\n"), "no function clearAll()"),
        ("a renamed command", change("fablecart play", "fablecart start", "play-with-the-console.md", "play-with-the-console.fr.md"), "unknown command"),
        ("a renamed option", change("fablecart play", "fablecart play --fast", "play-with-the-console.md", "play-with-the-console.fr.md"), "unknown option --fast"),
        ("a broken example", add(f"\n```ts\n{game.replace('clear(1', 'clear(one')}```\n"), "example 1 fails"),
        ("an example in one language", change("lantern-keep", "small-time", "play-with-the-console.md"), "the code is not the same"),
        ("a broken link", change("../spec/README", "../specs/README", "README.md", "README.fr.md"), "broken link"),
        ("a broken title", change("#without-an-agent", "#alone", "README.md"), "no title for the link"),
        ("a page that is not listed", change("play-a-game", "other", "README.md", "README.fr.md"), "does not list play-a-game"),
        ("a followed file that has changed", forget, "has changed"),
    ]
    failures = 0
    for name, damage, expected in trials:
        with tempfile.TemporaryDirectory() as folder:
            guide = Path(folder, "guide")
            shutil.copytree(GUIDE, guide)
            damage(guide)
            found = check(guide)
        ok = any(expected in problem for problem in found) if expected else not found
        failures += not ok
        print(f"{'PASS' if ok else 'FAIL'}  guide: {name}{'' if ok else f': {found}'}")
    return failures


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--reviewed", metavar="PAGE")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.reviewed:
        reviewed(args.reviewed)
        return 0
    if args.self_test:
        return 1 if self_test() else 0
    problems = check(GUIDE)
    print("\n".join(problems) or f"docs/guide: OK, {len(list(GUIDE.glob('*.fr.md')))} pages, 2 languages")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
