**English** · [Français](input.fr.md)

# Input

| Item | Value | State |
|---|---|---|
| Buttons | 8: left 0, right 1, up 2, down 3, A 4, B 5, START 6, SELECT 7 | ✓ 1 player |
| Keyboard of the player | arrows, X for A, C for B, Enter for START, right Shift for SELECT | ✓ |
| Reading | only once, at the start of the frame: the state does not change during `update` | ✓ |
| Gamepads | directional pad and 8 buttons, 4 players | ◐ |
| Mouse and keyboard read by the game | planned | ◐ |
| Touch and sticks | later | ◐ |

The directional pad is counted here among the 8 buttons. The study (D11) says "directional pad + 8 buttons": 4 buttons are
therefore missing, to be added with the gamepads.

## Scripted inputs

One rule per line, to replay a game without a player (✓). Rules that overlap add up:

```text
# first-last frame, then buttons; a single number for a single frame
20-60 right
30-32 right+a
70 a
```

`console play` writes the same rules from what the player does (✓): the game is then replayed exactly, without them.

## Contract functions

| Function | Role |
|---|---|
| `button(button)` | 1 as long as the button is held |
| `button_pressed(button)` | 1 only on the frame when it goes down |
