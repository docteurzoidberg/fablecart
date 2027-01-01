---
name: console-style
description: The visual style of Fablecart, to follow for every interface and picture of the console itself — start animation, menus, game list, in-game menu, saved states, messages, tools, web pages, site, icon, diagrams. Colors, letters, shapes, selection, buttons, sounds, words. Load it before drawing, writing or changing any of them, or a mockup of one. Not for the games, which choose their own style.
---

# The style of Fablecart

**In one sentence: a small console of the nineties that was well looked after.** Square pixels, a dark blue night, a red cartridge, four lights, few words.

It comes from what the user chose on 2026-12-30: the icon (`tools/build_icon.py`) and the start animation CHECK. A change of this sheet is their
decision: propose it, do not slip it into a drawing.

## Colors

| Name | Value | For |
|---|---|---|
| `ink` | `1a1c2c` | background, outlines, text on a light color |
| `night` | `29304a` | panels |
| `slate` | `4a5578` | borders, lines, what cannot be chosen |
| `mist` | `a9b4cc` | secondary text |
| `white` | `f4f4f4` | main text |
| `yellow` | `ffcd75` | **what is selected**, and nothing else in a menu |
| `red` | `ef5a4c` | the cartridge; errors, and what cannot be undone |
| `green` | `38b764` | done, ready, on |
| `blue` | `41a6f6` | information, network |
| `orange`, `purple` | `f08a3c`, `5c48b0` | plastic of cartridges, pictures; never a meaning |

- Three shades for something with volume: light on the left and on top, dark on the right and at the bottom. Red: `ff9a86`, `ef5a4c`, `a82c34`.
- The name FABLECART: cream `ffe8b8`, down to `yellow` when it has steps, `white` edge, `night` shadow.
- **The four lights**: green, yellow, red, blue, in this order. They answer one by one in CHECK. Use them as a signature, once per screen at most.
- Buttons have their own colors, only inside their badge: A red, B yellow, X blue, Y green.
- Never a meaning by color alone: a word, a shape or a place says it too.

## Shapes

- Everything is drawn in 320x240 and shown at a whole zoom. No blur, no half transparency, no gradient other than steps of whole pixels.
- Panels: `night`, border of 1 pixel in `slate`, corners cut by 2 pixels. No rounded corner of another kind, no shadow.
- The cartridge of the icon is the only object: red or another plastic, never yellow (the selection would not show), narrow top, dark frame around its label. A game is always shown as its cover, 4:3, or as a cartridge.
- Grid of 4 pixels. At least 8 pixels between the content and the edge of the screen.
- Behind a menu that opens during a game, the picture of the game stays, stopped and darker.
- On the web and in diagrams: same colors, same cut or small corners (8 pixels at most), system letters for long text.

## Layout of the menus

LIST, chosen by the user on 2026-12-30 among three: the words in a column on the left, one big picture of what is selected on the right. During a game, the column is
a panel on the left side, and the picture of the game stays visible beside it. A new screen follows the same plan before another one is invented.

## Letters

- The font of the console. Zoom 2 for titles and for everything that is chosen, zoom 1 for details. The name FABLECART has its own letters, only for the start and the banner.
- Capitals in the menus. One line per idea, 26 characters at zoom 2 on the whole width.

## Selection and buttons

- One thing is selected, always visible: a bar of `yellow` with `ink` text in a list, a frame of 2 pixels of `yellow` around a picture. It never blinks.
- The gamepad does everything: cross to move, **A** to accept, **B** to go back. The mouse does it too: point, click, right click to go back.
- The last line of the screen tells the buttons that do something here, with their badges. A badge has the name of the button on what the player holds (X on a keyboard, CIRCLE on a PlayStation), and the color of the button of the console. Nothing else goes there.
- The first thing selected is what the player most likely wants: the last game, Continue, the newest state.
- What cannot be undone asks first, with the safe answer selected.

## Movement and sound

- 6 to 10 frames, fast then slow. A press is never lost because something moves.
- The sounds are the voice of CHECK: short square waves with a little echo, on the notes D, F#, G, A. Move: one quiet note. Accept: two notes up. Back: two notes down. Error: one low note.
- No music in the menus.

## Words

- English in the console, simple and short: a verb for what acts (`SAVE`, `RESTART`), a noun for a place (`OPTIONS`).
- A message says what happened, then what to do: `THE GAME STOPPED` / `YOUR PROGRESS IS SAFE. A: RESTART`.
- No technical word for a player: a "state", not a "snapshot"; never "cartridge error" alone. The details for the author go below, smaller.
- No exclamation mark, no joke in an error.

## Check before showing it

Look at the picture at its real size, then at zoom 3. Can you tell in one second what is selected, and how to go back? Is there one color too many, one word too many? Compare with the
icon and with CHECK side by side: is it the same console?
