# Making a game for the console

You write a game for a small virtual console, test it without a window, look at the pictures, and fix it. The player
describes the game and then plays it: they do not write code. Everything you need is in this folder.

## The machine

- Screen of 320x240 pixels, 60 frames per second, 256 palette colors. Color 0 is transparent everywhere.
- Five planes, back to front: 0, 1, 2, 3, then WINDOW, which never scrolls (score, dialogs). A plane is a bitmap that keeps
  its content, or a map of tiles (256x256 cells at most) that repeats endlessly. Planes scroll, turn, zoom, or lie down as a floor in perspective.
- Sprites: any image of 1x1 to 256x256, 512 per frame, turned, zoomed or flipped. A sprite lasts one frame: ask for it again
  on every update. `priority` is the plane just behind it. With the same priority, the last one asked for is in front.
- 16 voices of sound, samples, one echo, and songs written as text.
- Player's keys: arrows, X for A, C for B, Enter for START, right Shift for SELECT.
- No clock, no files, no network. The same buttons always give exactly the same game, random numbers included.

{{LANGUAGE}}
## Commands

    ./console run --frames 600 --press "30 a; 60-120 right" --shots 40,90,150,300

builds the game, plays 600 frames with these buttons, and prints a JSON report:

- `error`: with the file and line, when the game failed. `warnings`: mistakes that only show as something missing (an image never
  loaded, drawing on the wrong plane), sounds that are cut or too loud, pictures that never change. Fix them all, or know why.
- `sheet`: one PNG with all the pictures of `--shots`. **Look at it**: only the pictures tell whether the game is readable
  and good looking. `shots` has them one by one. The picture of frame 40 is the one drawn when `frame()` is 40.
- `watched`: how every value given to `watch(name, value)` changed. In its `timeline`, `30=1 70=2` means 1 from frame 30 and 2 from frame 70.
- `log`: the first 200 messages of the game, all of them are in `out/log.txt`. `sprites`: the busiest frame. `sound`: details in
  `out/sound.txt`, one line per note and effect. `speed`: see "Speed" below.

The report has the same keys when the game does not compile or fails: read `ok`, then `step` (build or run) and `error`.

`--press` holds buttons during frames: `30 a` for one frame, `60-120 right+a` for a range. Rules add up. A run of ten seconds
of game takes about a second, and five minutes of game rarely more than a minute: run often, with different buttons. As runs repeat
exactly, a bug seen at frame 412 is there again at frame 412 until you fix it.

    ./console build      only checks and builds
    ./console play       serves the game to the player and prints its address, until stopped
    ./console            lists every option

### Replay the games of the player

While `play` is running, every game played in the browser is recorded in `out/played/1.inputs`, `2.inputs`, and so on: the last number is
the latest. The first line of the file is the command that replays it. When the player says "it froze when I took the bridge", or
"this is too hard", do not guess: replay their game, look at the pictures of that moment, and fix it. A recording is only exact
with the game that was played: replay it before changing the code.

### Prove that a long game can be won

Buttons written by hand stop working at the first change. Write a small robot in the game instead, behind a constant that is off: it reads
the state of the game and chooses the buttons that the rest of the game sees. Run with it, watch the score and the lives, then
turn the constant off again. To keep a victory as a test, `log` the buttons of the robot when they change, and turn `out/log.txt` into
rules for `--inputs`.

## How to work

1. Get something on the screen and run it, then add one thing at a time. The game of this folder already runs.
2. Put `watch` on what matters: score, lives, position, state of the game. Then prove with `--press` that the game can be started,
   won, lost and started again. A rule that no run has shown is a rule that may not work.
3. Look at the sheet after every visual change. Check that sprites stand out from the background, that texts are not cut and
   that nothing overlaps.
4. Think of the player: a title screen that shows the keys, a rising difficulty, a clear reaction to every action (sound,
   flash, movement), a quick restart. The first seconds must be easy.
5. When it is finished, run the whole game once more without warnings, and tell the player how to play and that
   `./console play` starts it.

## Pictures

- Images are written as text: each character is a pixel, `.` is transparent, `0`-`9` then `a`-`z` are palette colors 0 to 35.
  All rows have the same length. 16x16 is a good size for a character. Color 0 is transparent too: for black, set another entry
  to black.
- Set your own palette first: 12 to 20 colors chosen together look better than the default ones. Give each material a dark, a
  middle and a light shade, and keep the background darker or paler than the sprites.
- Paint a fixed background once, when the game starts. WINDOW keeps its content: clear it with 0 before writing the score again.
- The font has capitals, small letters, the accents of western Europe, digits and `. : ; - ! ¡ ? ¿ / , + ( ) ' " « » … %`. A
  character is 4 pixels wide: 80 per line. Accents go 2 pixels above `y`, tails 1 pixel below: put lines 9 pixels apart.
  Capitals are easier to read for scores and short messages.
- `clear`, `rect` and `text` draw on plane 0 at the start of each frame, or on the bitmap plane chosen with drawTo / draw_to.

### A sprite on a map that scrolls, turns or zooms

`scroll`, `transform` and `floor` move planes, never sprites. With `scroll(plane, camX, camY)`, the point (x, y) of the map is on the screen at
(x - camX, y - camY). With `transform(plane, camX, camY, angle, zoom)`, where the camera is at the center of the screen:

    dx = x - camX    dy = y - camY
    screenX = 160 + (dx * cos(angle) + dy * sin(angle)) * zoom
    screenY = 120 + (dy * cos(angle) - dx * sin(angle)) * zoom

Take away half of the size of the image, since a sprite is placed by its top left corner, and give the sprite the same zoom.
Its angle on the screen is its angle on the map minus the one of the camera. Do not ask for sprites that are out of the screen.

## Speed

A frame has 16.7 ms on the computer of the player, which may be slower than this one. Aim for less than 4 ms on average and 8 ms at worst in
`speed`. Measured without a window, for one frame:

| What | Cost |
|---|---|
| 500 sprites of 16x16 | 0.2 ms, or 3 ms when they are turned or zoomed |
| 1000 `rect` of 16x16, or 100 lines of text | 0.2 ms |
| A whole landscape of the `voxel` library | 1 to 1.3 ms |
| 30 voxel models, 30 pixels wide, or one that fills the screen | 1.5 to 2 ms |
| 100,000 turns of a small loop in TypeScript | 5 ms (Rust: far less) |

Drawing is cheap, loops of the game are not, above all in TypeScript: compute heavy things once in `init`, look only at what is near
the camera, and spread long searches over several frames.

## Sounds and songs

One text describes all sounds, then all songs:

    echo delay=250 feedback=35 volume=50
    sound lead  wave=square duty=25 volume=50 decay=160 sustain=55 release=90 echo=30 length=hold
    sound bass  wave=triangle volume=70 decay=200 release=40
    sound kick  wave=triangle note=C3 slide=-250 volume=80 attack=0 decay=110 sustain=0
    sound hat   wave=noise note=B9 volume=25 attack=0 decay=35 sustain=0
    sound coin  wave=square notes=B5,E6 step=70 length=280 volume=55
    sound boom  wave=noise note=C5 slide=-60 length=250 decay=400 release=250 volume=74

    song theme tempo=132
    lead: C5 - E5 . G5! - - - A4 - - - G4 - - . | F4 - A4 - C5 - - - E5 - D5 - C5 - - -
    bass: C3 . C3 . C3 . C3 . A2 . A2 . A2 . A2 . | F2 . F2 . F2 . F2 . G2 . G2 . G2 . G2 .
    kick: x . . . x . . . x . . . x . . .
    hat:  . . x . . . x . . . x . . . x x

- Waves: square, triangle, saw, sine, noise, `shape=` with 32 digits from 0 to f, or `sample=NUMBER`.
- Settings and their values when missing: volume=70, pan=0 (-100 to 100), duty=50; attack=2, decay=100, release=60 (milliseconds),
  sustain=60 (percent); length=100 (milliseconds, or hold); note=C4, or notes=C4,E4 with step=60 (milliseconds each); slide=0
  (semitones per second); vibrato=0 (hundredths of a semitone), speed=6; echo=0 (percent); priority=5 (0 to 9, songs have 3).
- In a song, each word is one step: a note, `x` for the usual note of the sound, `-` to hold, `.` for silence, `!` after a note to
  make it louder. 4 steps per beat, 4 beats per bar, unless the song line says `steps=` or `beats=`. With `|`, the length of every
  bar is checked. Lines with the same name follow each other; a shorter track repeats; `lead#2:` is a second track of `lead`.
- Keep the volumes of a song between 25 and 70, so that the effects are heard.
- For a sound that lasts (an engine, the wind), start it once and tune it. Starting it on every frame takes all the voices.

## Traps

- `button` is true while held, `button_pressed` / `buttonPressed` only on the first frame: use the second one for menus, jumps and shots.
- Planes made of tiles ignore clear, rect and text. Making a plane again also forgets its scroll.
- The angle of a plane is the one of the camera; the angle of a sprite is the one of the picture. Both are in degrees, clockwise.
- Positions may be fractions: keep them in your state, they are rounded when drawing.
- Two fast objects can pass through each other between two frames: compare the distance they travel.
