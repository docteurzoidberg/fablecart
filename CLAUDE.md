# Fablecart: instructions for Claude

Fablecart is a fantasy console made for agents: a player describes a game to an LLM, which writes it, tests it and fixes it. Web first, testable locally, games in WebAssembly written in several languages (TypeScript and Rust first).

**`plans/PLAN.md` is the authority**: studies and plans in the common format (skill `etude-plan`), state of the steps and
resume point kept up to date along the way (skill `reprise` at the start and at the end of a session). Every decision is
recorded there with its date, not only in the conversation.

## Languages

| What | Language |
|---|---|
| Code, identifiers, comments, displayed messages, file and folder names, data keys, scripts, commit messages | English |
| `CLAUDE.md`, `.claude/skills/`, agent guides in `software/command/templates/` | English |
| `README.md`, `studio/README.md`, `software/README.md`, `docs/spec/` | English, each with a French twin `NAME.fr.md` |
| `docs/guide/` | written in French first (`NAME.fr.md`), then translated (`NAME.md`) |
| `plans/` (working notebook) and conversations with the user | French |

- **Both twins change in the same commit**, and each one starts with the links to choose the language. `tools/check_spec.py`
  compares their structure: titles, table rows, state marks, code blocks. It cannot see a wrong translation.
- Repeat these rules in every sub-agent brief.

## Method

- **Prototype phase** (step G2 of the plan): no purchase, order, flashing or printing without an explicit request.
- Design choices belong to the user: present the options with a recommendation, do not decide alone. A decision recorded in
  the plan is not discussed again without something new.
- **Sources**: technical facts come from documents stored in `docs/sources/` and indexed in its `README.md`, or from links
  noted with their date. Quote the source, and say what is deduced or estimated.
- `reference/` (created when needed): cloned repositories and large documents, ignored by git, read only. The command that recreates each entry
  (URL, commit) is noted in `docs/sources/README.md`.
- `archive/`: local folder ignored by git.

## Reference sheets

`docs/spec/`: one sheet per important part of the console (video, sound, processor, memories, cartridge, input, states,
languages, tools for agents). Request of the user, 2026-12-28: **they stay up to date**. A change of the core, of the contract,
of a limit or of a decision corrects the sheet in the same commit, in both languages, and a new important part gets its own.
Each game receives the English ones in its `sdk/docs/`, for the agent of the player: what only serves this repository goes in a paragraph that begins with "Code: ", which the copy leaves out, and a new sheet gets
its line in the table of `software/command/templates/common/AGENTS.md`.
Check: `python3 tools/check_spec.py`.

## Guide

`docs/guide/`: short pages for those who play and make games, with an agent or without (`plans/plan-documentation.md`). They describe what exists, never
what is planned. Load the skill `console-docs` to write or correct a page. Check: `python3 tools/check_guide.py`; it also fails when a file that a page
follows has changed: read the page again, do not only silence it.

## Project skills

In `.claude/skills/`. **Load the skill before the first change of the session in its part** (table asked by the user, 2026-12-31), even if you believe you
remember it, and again after a summary of the conversation: an old copy may come back with it.

| Before touching | Load |
|---|---|
| `software/core`, a function or a limit that games see, the hosts, the SDKs | `console-contract` |
| `games/`, `demos/`, `software/tests/carts/`, the guides of `software/command/templates/` | `console-game` |
| `docs/guide/`, or anything that a player or an author will see change | `console-docs` |
| a menu, the page that plays a game, an icon, a picture, a message of the console | `console-style` |
| `release.yml`, the archives, the installation, `studio/`, a version | `console-release` |
| before saying that a change of code is finished, or when a check fails | `console-check` |

Note in each one the traps met along the way.

## Parts of the project and tools

<!-- nouveau-projet:parts=software -->
### Software (application, web, tools, server)

- **Software**: test command noted in "Checks" as soon as there is code, run before saying that a change is finished. Python: venv `.venv/` at the root, ignored by git.

<!-- nouveau-projet:end -->

## Publishing

A version of the console: load the skill `console-release`. Before each one, the plans, sheets, guide and README are read again in full (request of the user, 2026-12-31). A change of `release.yml` or of its scripts
corrects this skill in the same commit.

Public repository `docteurzoidberg/fablecart`: decision of 2026-12-28. Our games and demos are on the site, https://fablecart.tppt.eu, under the account `fablecart`; GitHub Pages only leads
the old links there (`plans/PLAN.md`, 2027-01-01). Everything that is committed is meant to be read by everyone. Published files never point to a private file or a personal
path: those go to `CLAUDE.local.md` (ignored by git). Before publishing, check that no address, key, `/mnt/c/Users/…` path or
personal data gets out.

Compiled files count too: the compiler writes the paths of the sources in them. Compile with the scripts of the repository, which
load `software/wasm-env.sh`.

The pictures of the README and of the guide come from `tools/build_images.py`, the covers of the demos from `tools/build_covers.py`, the icon (`assets/icon`, and the one in the page that plays a game) from `tools/build_icon.py`, its diagrams from `tools/build_diagrams.py`: not Mermaid, whose texts are cut and covered by the buttons of GitHub.

## Checks

One command per part, to run before saying that a change is finished:

- Everything: `tools/check.sh` (documents, core, both hosts, Rust and TypeScript cartridges, libraries, sound, `fablecart`
  command).
- Archives of the console for Linux, Windows and Mac: `python3 tools/build_archive.py`, after `tools/check.sh`; then `tools/trial.py`, in a container without network, on the uConsole and on Windows. The Mac is only tried by GitHub.
- Repository of the players, `fablecart-studio`: texts in `studio/`, made by `python3 tools/build_studio.py` (in `tools/check.sh`), never corrected in the result. Then `tools/trial.py --studio dist/studio` with a decompressed archive.
- `games/` and `demos/`: `games/build.sh --test` and `demos/build.sh --test`, included in `tools/check.sh`. One folder per complete game or demo, as a player would have it; `sdk/`, `out/`
  and `dist/` are made by the script, never committed.
- `software/`: the code of the console; folders, commands to build and one test alone in `software/README.md`.
- `tools/speed/`: measures the speed of a computer, and fills the scenes of `demos/benchmark`; its commands are at the top of `speed.py`. The trials of the study phase (`prototypes/`) are only in the history of git.

## Git

- Branch `main`. Commit only when the user asks, with a message in English.
- A file made by a script is not edited by hand: change the script and run it again.
