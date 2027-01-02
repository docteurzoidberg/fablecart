---
name: console-docs
description: Write, correct or check a page of the guide of the Fablecart fantasy console (docs/guide), for the people who play and make games, in French then in English — when a page is worth writing, how, what the check sees and what it cannot see. Load it to write or translate a page, when tools/check_guide.py fails or says that a followed file has changed, and at the end of a change that players or authors can see (button, command, option, function, message, installation).
---

# The guide of the console

`docs/guide/` is for people. The agents of the players have `AGENTS.md`, and every detail is in `docs/spec/`: link to them, do not copy them. The list of
the pages to write is in step DC2 of `plans/plan-documentation.md`.

## When

- A change that a player or an author can see corrects its page in the same commit.
- A part that was just finished or explained to the user, and has no page: propose it, and add it to the list of DC2.
- Never for what does not exist yet: a page about publishing on the site waits for the site.

## Write

1. **Try it first.** Run each command, press each button. Write what you saw, not what the code seems to do.
2. Write `NAME.fr.md`, in French, for somebody who does not program: one question, short sentences, "tu". What to do comes first, reasons after.
   A table "Si ça ne marche pas" at the end, with the exact messages of the console.
3. Translate to `NAME.md`: same titles, lists, tables and code, in the same order. The names of files and the code are in English in both.
4. Add both to the index (`README.fr.md`, `README.md`), and the page to `follows.json` with the files that would make it wrong if they changed. Choose small files.
5. `python3 tools/check_guide.py --reviewed NAME`, then `python3 tools/check_guide.py`.
6. Look at the page in a browser, on a light and on a dark background, then ask the user to read it.

A diagram is drawn by `tools/build_diagrams.py`, from the code when possible (the keys come from `gamepads.js`), a picture of a game by `tools/build_images.py`. No Mermaid: GitHub cuts
the texts and covers them with its buttons.

Every page has one picture at least, real when it can be: a game, a menu (`build_images.py` draws both without a window). The user wants a beautiful guide (2027-01-01). The site of Fablecart shows the guide too,
and only lets two forms of HTML through, both from `docs/images`: a picture alone on its line, and the `<picture>` block of a diagram that has a narrow twin for phones, written exactly as in `README.md`
(four lines, `max-width: 600px` included). No other HTML. Keep the same `##` titles in the same order in both indexes: its menu is made from them.

An example in a `ts` block is a whole game with `init` and `update`: the check plays it. Do not leave a piece of code that cannot run.

## A followed file has changed

Read the difference (`git log -p -- FILE`), then **the whole page in both languages**, as if you did not know the console. Correct it, or not, then `--reviewed NAME`. Using
`--reviewed` without reading makes the check useless.

## What the check cannot see

- **A wrong translation.** Read both pages side by side, sentence by sentence: a "not" that was lost, another number, another button.
- A page that is true and useless, or too hard.
- An example in Rust: compile it by hand.
- An address outside of the repository.
