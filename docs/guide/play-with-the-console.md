**English** · [Français](play-with-the-console.fr.md)

# Play with the console

With the console, games open in their own window, and those that you already have work without a connection. [Install it](install.md) first.

## Open the console

```bash
fablecart play
```

If this command is unknown, type the full path given in [Install the console](install.md#by-hand) instead.

<img src="../images/console-menu.png" alt="The menu of the console: OPEN, ONLINE, OPTIONS, QUIT. On the right, the list of the games, with the cover of the one that is chosen" width="100%">

After a short animation, its menu offers:

- **OPEN**: your games, with their covers, the last one played first. They are those of the folder where you typed the command, and those taken from the site. From `fablecart-studio`, you see all the games that you made;
- **ONLINE**: the games of the site. A downloads the one that you choose and starts it. It then stays in OPEN, even without a connection;
- **OPTIONS**: full screen, volume, pictures a second (**FPS**: 30 saves the battery, the game keeps its speed), language of the games that have several, start animation (**BOOTSPLASH**).
  **CONTROLS** shows each button on the keyboard and on your gamepad, and sets the ones that open the menu during a game;
- **QUIT**: close the console.

The buttons are [the same as online](play-a-game.md#the-buttons).

## A file from a friend

A game is a **cartridge**: a single `.wasm` file that holds everything. Give its name to the command:

```bash
fablecart play ~/Downloads/lantern-keep.wasm
```

Your files are safe: a cartridge can only call the console. The README explains [what protects you](../../README.md#play-a-game-from-someone-you-do-not-know).

## During the game

Escape, or START and SELECT held for a second, stops the game and opens its **menu**: continue, save the game where you are (SAVE), go back to it (LOAD), begin again, change the options, or leave.

<img src="../images/game-menu.png" alt="A game, then its menu open over it: CONTINUE, SAVE, LOAD, RESTART, OPTIONS, MAIN MENU" width="100%">

When you leave, the game is also saved by itself, under the name AUTO. A game started from the menu of the console brings you back to it.

Your progress is kept with the console, not in the browser: the two do not mix.

## In the browser

```bash
fablecart play ~/Downloads/lantern-keep.wasm --browser
```

The console prints an address, `url`: open it in your browser. The game can only be seen from your computer. Ctrl+C in the terminal stops the console. It also does this on a
computer that cannot open a window.

## If it does not work

| What you see | What to try |
|---|---|
| "THE SITE DOES NOT ANSWER" | check your connection, then A to try again. The games that you downloaded are in OPEN |
| "THE GAME STOPPED" | the game has a defect: a key starts it again, Escape leaves it. Send the message to its author |
| "not a cartridge" | this file is not a game, or it was damaged on the way |
