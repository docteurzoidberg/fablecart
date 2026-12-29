**English** · [Français](input.fr.md)

# Input

| Item | Value | State |
|---|---|---|
| Buttons | 12, those of the Super Nintendo: left 0, right 1, up 2, down 3, A 4, B 5, START 6, SELECT 7, X 8, Y 9, L 10, R 11 | ✓ |
| Players | 1 to 4, each with their buttons; more than one is announced in [cart.txt](cartridge.md) | ✓ |
| Keyboard of player 1 | arrows, X for A, C for B, S for X, D for Y, E for L, R for R, Enter for START, right Shift for SELECT | ✓ |
| Reading | only once, at the start of the frame: the state does not change during `update` | ✓ |
| Gamepads | those of the browser, buttons at the same places as on the console; the left stick is also the cross | ✓ |
| Who plays with what | with fewer gamepads than players, the keyboard is player 1 and the gamepads are the next ones; otherwise the first gamepad is player 1 | ✓ |
| Mouse and keyboard read by the game | planned | ◐ |
| Touch and sticks | later | ◐ |

## Scripted inputs

One rule per line, to replay a game without a player (✓). Rules that overlap add up:

```text
# first-last frame, then buttons; a single number for a single frame
20-60 right
30-32 right+a
70 a
90-120 right+2:left+2:a   # 2: is player 2
```

`console play` writes the same rules from what the player does (✓): the game is then replayed exactly, without them. A line
`save BASE64` holds the save that the player had at the start.

## Contract functions

| Function | Role |
|---|---|
| `button(button)` | 1 as long as the button is held; 16 more for the number of a button of player 2, 32 for player 3, 48 for player 4 |
| `button_pressed(button)` | 1 only on the frame when it goes down |
