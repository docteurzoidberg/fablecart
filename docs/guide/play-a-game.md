**English** · [Français](play-a-game.fr.md)

# Play a game

A Fablecart game is a **cartridge**: a single `.wasm` file that holds everything. It is played in a browser, with nothing to install, or in a window of the console.

## A game online

Open the [page of the demos](https://docteurzoidberg.github.io/fablecart/) and click on a game. It starts at once.

## The buttons

The console has twelve buttons. Each game says what it uses them for; under the picture, the page reminds you of the keys.

<img src="../images/buttons.svg" alt="Keyboard: arrows, X for A, C for B, S for X, D for Y, E for L, R for R, Enter for START, right Shift for SELECT. Gamepad: A on the right, B at the bottom, X at the top, Y on the left, L and R on the sides." width="100%">

- **Gamepad**: plug it in, then press one of its buttons, or the browser does not see it. The left stick works like the cross. The letters written on
  the buttons change from one brand to another: a recent game gives you those of your gamepad; with an older one, trust the place of the buttons.
- **Several players**: with fewer gamepads than players, the keyboard is player 1 and the gamepads are the next ones.
- **Mouse**: some games use it. If the game holds it, click on the picture to begin, and press Escape to get it back: the game pauses.
- **Pause**: Escape, the "Pause" button under the picture, or START and SELECT held for a second. The game also stops by itself when you go to another window. A key or a click starts it
  again, exactly where it was.
- **Full screen**: the button is under the picture. Escape leaves it, and pauses the game.

## Your progress

If the game keeps your progress, it stays **in this browser, on this computer**. A private window forgets it when it closes, and clearing the data of the site clears it too.

## A file from a friend

You need the console: [install it](install.md) first. Then:

```bash
fablecart play ~/Downloads/lantern-keep.wasm
```

If this command is unknown, type the full path given in [Install the console](install.md#install-it) instead.

- The game opens in its **window**. The buttons are the same. Escape, or START and SELECT held for a second, stops the game and opens its **menu**: continue, save the game where you
  are (SAVE), go back to it (LOAD), begin again, or leave. When you leave, the state AUTO is written by itself. Your progress is kept with the
  console, not in the browser: the two do not mix.
- **Without the name of a file**, `fablecart play` opens the menu of the console: the list of the games of your folder, with their covers, the last one played first. Leaving a game brings you back to the list.
  **ONLINE**, in the same place, shows the games of the site: A downloads the one that you choose and starts it. It then stays on your computer, in OPEN, even without a connection.
  **OPTIONS**, also in the menu during a game, sets the full screen, the volume, the pictures a second (**FPS**: 30 saves the battery, the game keeps its speed), the language of the games that have several, and the start animation (**BOOTSPLASH**). **CONTROLS** shows each button on the keyboard and on your gamepad, and sets the ones that open the menu during a game.
- **With `--browser`** at the end of the command, or on a computer that cannot open a window, it prints an address, `url`: open it in your browser. The game can only be seen from your computer. Ctrl+C in
  the terminal stops the console.

Your files are safe: a cartridge can only call the console. The README explains [what protects you](../../README.md#play-a-game-from-someone-you-do-not-know).

## If it does not work

| What you see | What to try |
|---|---|
| "THE SITE DOES NOT ANSWER" | check your connection, then A to try again. The games that you downloaded are in OPEN |
| "PAUSED" | the game is waiting: click on the picture or press a key |
| No sound | press a key or click: browsers wait for you to do something before they play a sound |
| The keys do nothing | click once in the page: after you type an address, the keyboard can stay in the bar of the browser |
| The gamepad does nothing | press one of its buttons, then look under the picture to see if it is announced |
| "A file of this page could not be loaded" | reload the page, or turn off your ad blocker for this site |
| "cartridge error" or "timeout" | the game has stopped: reload the page, and send the message to its author |
| "THE GAME STOPPED", in the window | the same thing: a key starts the game again, Escape leaves it |
| "not a cartridge" | this file is not a game, or it was damaged on the way |
