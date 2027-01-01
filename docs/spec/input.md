**English** · [Français](input.fr.md)

# Input

| Item | Value | State |
|---|---|---|
| Buttons | 12, those of the Super Nintendo: left 0, right 1, up 2, down 3, A 4, B 5, START 6, SELECT 7, X 8, Y 9, L 10, R 11 | ✓ |
| Players | 1 to 4, each with their buttons; more than one is announced in [cart.txt](cartridge.md) | ✓ |
| Keyboard of player 1 | arrows, X for A, C for B, S for X, D for Y, E for L, R for R, Enter for START, right Shift for SELECT | ✓ |
| Reading | only once, at the start of the frame: the state does not change during `update` | ✓ |
| Gamepads | those that the browser or the window finds, buttons at the same places as on the console; the left stick is also the cross | ✓ |
| Who plays with what | with fewer gamepads than players, the keyboard is player 1 and the gamepads are the next ones; otherwise the first gamepad is player 1 | ✓ |
| Mouse | for player 1, in a game whose [cart.txt](cartridge.md) says `mouse=yes`: its place in pixels of the console, its movement, left button 12 and right button 13 | ✓ |
| Borders | the place stays on the screen; a movement that begins on the picture with a button held goes on outside of it | ✓ |
| Cursor | drawn by the console above everything: an arrow, or an image or animation chosen by the game; it is in the pictures of the agents | ✓ |
| Mouse held by the game | movement without any border and no cursor, to look around in first person; a page needs a click of the player, and Escape ends it | ✓ |
| Click shorter than a frame | seen by the game all the same, for one frame | ✓ |
| Pause | by the player, in every game: Escape, START and SELECT held for a second, or the button of the page; also when the page loses the keyboard, the mouse that it held or the whole screen. A key, a click or a button of a gamepad ends it, and the game does not see it. The game knows nothing of the pause, and a replay never stops | ✓ |
| Menu during a game | in the [window](window.md#menu-during-a-game), the pause opens a menu: states, options, leaving. The player chooses there which buttons open it; it also opens when another window comes in front | ✓ |
| Page inside a site | `view=site` shows the picture alone, `lang=fr` chooses the language of the texts for the players; described below | ✓ |
| Names of the buttons | those of what the player holds, for a game that writes them: keyboard (`X`, `ENTER`, `R SHIFT`), Xbox (`B`, `MENU`), PlayStation (`CIRCLE`, `OPTIONS`), Nintendo (`A`, `+`), or those of the console. In English, 8 characters at most. They follow what is plugged, even during a game; a gamepad comes before the keyboard. The menus of the window write them too, and OPTIONS, CONTROLS lists them | ✓ |
| Unknown gamepad | the names of the Xbox when it has the usual layout, those of the console otherwise | ✓ |
| Wheel, middle button, keyboard read by the game | later | ◐ |
| Controls on a touch screen | to be studied: a gamepad drawn on the screen | ◐ |

## Scripted inputs

One rule per line, to replay a game without a player (✓). Rules that overlap add up:

```text
# first-last frame, then buttons; a single number for a single frame
20-60 right
30-32 right+a
70 a
90-120 right+2:left+2:a   # 2: is player 2
```

Those of the mouse (✓). It stays where the last rule put it:

```text
20 mouse 46,37
20-25 click
40-80 mouse 46,37 to 200,90   # in a straight line
100-130 move 3,-1             # movement of each frame, for a game that holds the mouse
140-160 uncaptured            # the game asks for the mouse without getting it, as after Escape
```

What the player holds and reads, and where the random numbers start (✓). Without these lines, everybody has the names of the console, the first language of the game and the same numbers: a test gives the same pictures on every computer.

```text
language en-GB,fr             # from the start: the languages of the player, the preferred one first
0 device keyboard             # until the next one: gamepad, keyboard, xbox, playstation, playstation5 or nintendo
300 device 2:xbox             # player 2
seed 12345                    # from the start: other random numbers, from 0 (the usual ones) to 4294967295
```

Without a window, a game that asks for the mouse gets it on the next frame, except during `uncaptured`.

`fablecart play` writes the same rules from what the player does (✓): the game is then replayed exactly, without them. A line
`save BASE64` holds the save that the player had at the start.

## The page inside a site

A site opens the page that plays a game in a frame, from its own address. They then speak with `postMessage`, and only with the same origin (✓):

| Message | From | When |
|---|---|---|
| `{ from: "fablecart", state: "started" }` | the page | after the first picture of the game, once |
| `{ from: "fablecart", state: "stopped", message }` | the page | the game ended by a mistake, or could not start; 500 characters at most, once, and nothing afterwards |
| `{ from: "fablecart-site", action: "pause" }` | the site | pauses the game; only the player ends the pause |

With `view=site`, an error is only written in the page when the site could not hear it. A click on `#fullscreen` in the frame, during a click of the player, shows the picture on the whole screen. The page works under a strict
security policy: it has no script and no style written inside it.

## Contract functions

| Function | Role |
|---|---|
| `button(button)` | 1 as long as the button is held; 16 more for the number of a button of player 2, 32 for player 3, 48 for player 4 |
| `button_pressed(button)` | 1 only on the frame when it goes down |
| `button_name(button, text, text_len)` | writes the name that the player reads on this button, numbers as in `button`, and returns its length; 14 is the whole cross, `ARROWS` or `D-PAD` |
| `mouse(part)` | 0: x, 1: y, both -1 as long as the mouse has not moved; 2 and 3: movement since the last frame; 4: 1 when the game holds the mouse |
| `capture_mouse(on)` | asks to hold the mouse, or gives it back with 0 |
| `cursor(name, name_len, origin, origin_x, origin_y)` | an image or an animation as the cursor, until the next change; `origin` as in `sprite_full`; -1 when the name is unknown |
| `show_cursor(shown)` | 0 hides the cursor, 1 gives the arrow of the console |
