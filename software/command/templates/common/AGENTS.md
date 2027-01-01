# Making a game for the console

You write a game for a small virtual console, test it without a window, look at the pictures, and fix it. The player
describes the game and then plays it: they do not write code. Everything you need is in this folder.

    game/            everything that makes the game
      cart.txt       title, author, descriptions, players, languages, fps, mouse, debug, icon, cover
      sprites.txt    describes the pictures: palettes, sheets, animations, maps, models made of cubes, textures
      sounds.txt     sounds and songs
      assets/sheets/ the drawings: characters, objects, tiles, letters
      assets/maps/   the levels
      assets/models/ objects made of cubes, if any
      src/           the code
    tests/           optional: TESTS.md, written by you or the player, and the recorded games that it uses
    sdk/             the functions of the console, to read, and its reference sheets in sdk/docs/
    out/             trials: reports, pictures, recorded games. Nothing to keep
    dist/            the game to publish, one file

Paths inside `sprites.txt` and `cart.txt`, and those given to the functions of the console, start from `game/`. The folders of
`assets/` are habits, not rules: add others for what does not fit in them.

## The machine

- Screen of 320x240 pixels, 60 frames per second (or 30, see "Load"), 256 palette colors. Color 0 is transparent everywhere.
- Five planes, back to front: 0, 1, 2, 3, then WINDOW, which never scrolls (score, dialogs). A plane is a bitmap that keeps
  its content, or a map of tiles (256x256 cells at most) that repeats endlessly. Planes scroll, turn, zoom, or lie down as a floor in perspective.
- Sprites: any image of 1x1 to 256x256, 512 per frame, turned, zoomed or flipped. A sprite lasts one frame: ask for it again
  on every update. `priority` is the plane just behind it. With the same priority, the last one asked for is in front.
- 16 voices of sound, samples, one echo, and songs written as text.
- 12 buttons, those of a Super Nintendo gamepad, for 1 to 4 players. Player 1 can use the keyboard: arrows, X for A, C for B, S for X, D for Y,
  E for L, R for R, Enter for START, right Shift for SELECT. **Never write the name of a button or of a key in a text**: ask the console for the one that this
  player reads, see "The names of the buttons".
- **L and R are extras: the game must be playable to its end without them.** Some gamepads lack them, and small ones make them hard to reach. Give them a shortcut, such as the next weapon or a quick turn, and
  always another button or a menu that does the same. Check it with a trial that never presses them.
- A mouse for player 1, in games that announce it: see "The mouse" below.
- The player can pause every game, with Escape, with START and SELECT held together, or by leaving the window. The game does not know it, and has nothing to do. A pause of its own is only useful for a menu.
- A save of 64 KB, which stays with the player from one game to the next.
- No clock, no files, no network.
- Random numbers come from the console: `random(6)` gives 0 to 5, and a player has other numbers in each game. There is no need to write a generator, except for
  what must be the same in every game, such as a landscape that is computed instead of drawn.
- Your trials always have the same random numbers, so the same buttons give exactly the same game. Also try others, with `--press "seed 2; 30 a"` or the line
  `seed 2` in a file of `--inputs`, and check that none of them makes the game impossible.

### Where every detail is

This guide is enough to begin. **Before using a part of the console for the first time, and when something does not do what you expect, open its sheet**: do not guess a
limit, and do not look for it on the web.

| You want to | Read |
|---|---|
| know how to call a function | the description of the functions in `sdk/`, see "This game is in" below |
| draw: planes, scrolling, floor in perspective, sprites, priorities | `sdk/docs/video.md` |
| write `sprites.txt`: sheets, animations, fonts, palettes, maps, models | `sdk/docs/pictures.md` |
| make sounds and songs | "Sounds and songs" below, then `sdk/docs/sound.md` for the limits |
| use buttons, gamepads or the mouse, or write a file of `--inputs` | `sdk/docs/input.md` |
| make a game lighter: what each thing costs, what happens above 100 percent | "Load" below, then `sdk/docs/cpu.md` |
| keep the progress of the player, or know the size of the memories | `sdk/docs/memory.md` |
| fill in `cart.txt`, or know what the published file holds | `sdk/docs/cartridge.md` |
| translate the game, or use a library such as `voxel` | `sdk/docs/languages.md` |
| understand a command, a report or a warning | `sdk/docs/agent-tools.md` |
| know what going back in time keeps | `sdk/docs/save-states.md` |
| know what your game keeps on later consoles | `sdk/docs/contract.md` |
| explain the window, its menus or its safety to the player | `sdk/docs/window.md` |

Their last column says what exists: ✓ works, ◐ and ○ do not exist yet. Their tables "Contract functions" have the names inside the console, such as `sprite_full`: in the code of the
game, use those of `sdk/`, which are simpler.

{{LANGUAGE}}
## Commands

The command of the console is `fablecart`. Call it from this folder, always by its full path:

    {{FABLECART}} run --frames 600 --press "30 a; 60-120 right" --shots 40,90,150,300

builds the game, plays 600 frames with these buttons, and prints a JSON report:

- `error`: with the file and line, when the game failed. `warnings`: mistakes that only show as something missing (an image never
  loaded, drawing on the wrong plane), sounds that are cut or too loud, pictures that never change. Fix them all, or know why.
- `sheet`: one PNG with all the pictures of `--shots`. **Look at it**: only the pictures tell whether the game is readable
  and good looking. `shots` has them one by one. The picture of frame 40 is the one drawn when `frame()` is 40.
- `watched`: how every value given to `watch(name, value)` changed. In its `timeline`, `30=1 70=2` means 1 from frame 30 and 2 from frame 70.
- `log`: the first 200 messages that the game wrote with `log(...)`, which needs `debug=yes` in `game/cart.txt`; all of them are in `out/reports/log.txt`. `sprites`: the busiest frame. `sound`: details in
  `out/reports/sound.txt`, one line per note and effect. `load`: see "Load" below.

Each run replaces `out/reports/` and the pictures of `out/shots/`: copy what you want to keep. `fablecart test` writes elsewhere, in one
folder per test: `out/tests/01-solo-victory/`.

The report has the same keys when the game does not compile or fails: read `ok`, then `step` (build or run) and `error`.

`--press` holds buttons during frames: `30 a` for one frame, `60-120 right+a` for a range, `60-120 right+2:left` for player 2. Rules add up. A run of ten seconds
of game takes about a second, and five minutes of game rarely more than a minute: run often, with different buttons. As runs repeat
exactly, a bug seen at frame 412 is there again at frame 412 until you fix it.

    {{FABLECART}} build      checks the game and makes dist/TITLE.wasm, the only file to publish
    {{FABLECART}} test       runs the tests of tests/TESTS.md, if you wrote some
    {{FABLECART}} play       opens the game to the player in a window, and answers when they close it: run it in the background.
                             Without a window, or with --browser: prints an address, until stopped
    {{FABLECART}}            lists every option

If it is not there, this game comes from another computer: ask the player where Fablecart is installed.

### Replay the games of the player

While `play` is running, every game played, in the window or in the browser, is recorded in `out/played/1.inputs`, `2.inputs`, and so on: the last number is
the latest. The first line of the file is the command that replays it. When the player says "it froze when I took the bridge", or
"this is too hard", do not guess: replay their game, look at the pictures of that moment, and fix it. A recording is only exact
with the game that was played: replay it before changing the code.

### Prove that a long game can be won

Buttons written by hand stop working at the first change. Write a small robot in the game instead, behind a constant that is off: it reads
the state of the game and chooses the buttons that the rest of the game sees. Run with it, watch the score and the lives, then
turn the constant off again. To keep a victory as a test, set `debug=yes`, and when the buttons of the robot change, `log` those that it held until now as a finished rule, such as
`120-184 right+a`. Keep these lines of `out/reports/log.txt`, without the `frame N: ` that begins each one: they are a file for `--inputs`. `#` starts a comment in these files.

The robot works too, so a run with it can be reported too heavy, with a long log. Only judge the load when you play its recording, with the robot off.

An `update` whose work would last more than 2 seconds on a small computer is stopped, at the same place everywhere; `init` has 10 seconds. In `load`, 2 seconds are
a frame at 12000 percent (6000 with `fps=30`): a `heaviest_percent` of several thousand is close to it. A robot that searches its way must spread its search over several frames.

### Keep tests

Optional: worth it for a long game, for one that will change again, or when the player asks. Describe them in `tests/TESTS.md`, because whoever
changes the game next, maybe you, will not remember what was tried. One title per test:

    ## Solo victory
    - Checks: one player can finish the six levels
    - Run: fablecart run --inputs tests/solo_victory.inputs --frames 7150
    - Expect: ending = 1
    - Expect: lost max = 0
    - Look: the last picture shows the castle at dawn

    ## By ear
    - Checks: the music does not cover the effects

`fablecart test` runs them all in the order of the file, and `fablecart test solo` those with this word in their title. `Expect` compares a value given to
`watch`: its last one, or its `min`, `max`, `first` or number of `changes`, with `=`, `!=`, `<`, `<=`, `>` or `>=`. Put one whenever you can, and prefer
results to exact frames, which move at the first change. `Look` is a sentence, for what you must see yourself. When the file exists, read it before
changing the game, and keep it up to date.

The player can write in this file too, or ask you for a test. Their tests are often a title and a sentence, without `Run`: the answer lists them in
`without_run`. Complete those that a run can prove, with `Run` and `Expect` lines, and keep their words. The others are for a person: sound, real
gamepad, difficulty. Tell the player which ones are left to them.

## How to work

1. Get something on the screen and run it, then add one thing at a time. The game of this folder already runs.
2. Put `watch` on what matters: score, lives, position, state of the game. Then prove with `--press` that the game can be started,
   won, lost and started again. A rule that no run has shown is a rule that may not work.
3. Look at the sheet after every visual change. Check that sprites stand out from the background, that texts are not cut and
   that nothing overlaps.
4. Think of the player: a title screen that shows the buttons, by the names that the console gives, a rising difficulty, a clear reaction to every action (sound,
   flash, movement), a quick restart. The first seconds must be easy.
5. When it is finished, run the whole game once more without warnings, and tell the player how to play and that
   `fablecart play` starts it. Then offer once to translate it: see "The languages".

## Pictures

Draw in files, not in the code: the console cuts the sheets, plays the animations and lays out the maps. `game/sprites.txt` describes
everything, one line per thing. `#` at the beginning of a word starts a comment.

    #                   0      1      2      3      4     (color numbers: 0 to 9, then a = 10, b = 11...)
    palette day         000000 1a1c2c f4f4f4 38b764 b13e53
    palette day         navy=65:16203a 2c3e66 gold=70:ffe05a    # 2c3e66 is entry 66
    palette night       from=day tint=60688a gold=fff0a0
    colors  blue        0 1 2 5 6
    colors  gold        0 2=gold
    colors  hurt        all=2

    sheet hero          file=assets/sheets/hero.txt   size=16x16
    anim  hero.walk     frames=0-3  speed=8
    anim  hero.land     frames=5,6  speed=6  loop=no
    image hero.jump     frame=4

    sheet castle        file=assets/sheets/castle.txt  size=16x16
    image castle.stone  frame=0
    tiles castle        "#"=0 "="=1 "o"=2 "L"=3 "S"=.
    map   hall          file=assets/maps/hall.txt      sheet=castle
    map   tower         file=assets/maps/tower.txt     sheet=castle

    sheet hud           file=assets/sheets/hud.png
    image hud.heart     at=0,0  size=7x6
    image hud.phone     at=8,0  size=12x16

    font  title         file=assets/sheets/title.txt   size=8x8  chars="ABC!"

- `sheet`: a file cut into images of the same size, numbered from 0, row by row. In a text file, each character is a pixel: `.` is
  transparent, `0`-`9` then `a`-`z` are the colors 0 to 35. Put the images one under the other, with a comment between them. A PNG file works
  too: a color takes the entry that it has in the palettes, otherwise a free one, so name in a palette those that the code or the night must change.
  One file can be cut twice, for example into tiles of 16x16 and quarters of 8x8.
- `sheet` without `size=`: images of any size in one file. In a PNG file, each `image` line says where its own is, with `at=` and `size=`. In a
  text file, an empty line or a comment separates them, and `frame=` gives their number.
- Colors above 35 have no character: draw with small numbers, and show the image with a `colors` list, for one sprite or for a whole plane.
- `anim`: named after its sheet, then its own name, which is what `sprite` takes: `"hero.walk"`. `speed` is in images per second. For an animation
  that plays once, give the frame when it started as `since`.
- `image`: a name for one image. Prefer names to numbers in the code: `"hero.jump"` as a sprite, `castle.stone` as a tile.
- `tiles`: the image of each character, for all the maps of a sheet: a number, or a name such as `"D"=castle.door`. `"S"=.` is an empty cell, as
  `.` always is.
- `map`: a text file with one character per tile, without comments. Tiles are 8x8 or 16x16. The file is the drawing of the level: also put in it where the
  player, the enemies and the objects start, with characters of their own, and ask for their cells with mapCells / map_cells. Such a mark
  shows the tile that you choose: the wall behind a lantern, or nothing. Never write positions of a level in the code.
- `palette`: the colors of the screen. A long one goes on with another line of the same name, and so does `tiles`: colors
  follow each other, and `65=` or `navy=65:` moves to another entry. What no line gives keeps its starting color. `navy` is then the same entry in every
  palette, and can be written in `colors` and
  `materials` lines, and `color("navy")` gives its number to the code. `80=shades(e83c3c)` computes 8 shades of a color, from dark to light, in entries 80
  to 87. `from=` starts from another palette, and `tint=` multiplies its colors: a night in one line. The colors of the texts and of the score are tinted too: to keep them, give them again
  on the line, as `gold` above. Changing the palette changes the whole
  picture at once; mixPalettes / mix_palettes stops anywhere between two of them, for a fade or a sunset.
- `colors`: the same image in other colors, for one sprite or one plane. The first number replaces color 0, the second one color 1, and so
  on; `17=8` only changes color 17, and what is not given stays as it is; `all=` paints everything in one color. Enemies of several kinds and a flash when something is hit need no other image.
- `font`: for titles and big numbers; every character has the same width. `text` can enlarge it and give it other colors, with the options `font`,
  `zoom` and `colors`. The usual font needs nothing, and can be enlarged too.

A long game can have several files, such as `level2.sprites.txt`, loaded and freed when needed. All of them are checked by `build`, and each
name can only be used once per kind.

By default a sprite is placed by its top left corner. `origin` chooses another point of the image: topleft, top, topright, left,
center, right, bottomleft, bottom, bottomright, or a pixel. It is the point that you place, and it stays there when the sprite turns, grows
or flips. `bottom` is right for whoever walks on a floor, `center` for a ship or a ball. With an odd size, `center` is the pixel in the middle; with an even
one, the pixel just after the middle. Images placed at the same point move together, whatever their sizes.

imageSize / image_size gives the size of an image, by its name: no need to write it again in the code. Pictures are loaded by the game: call
loadSprites / load_sprites first, before asking for a name, a map or its cells.

- 16x16 is a good size for a character. Color 0 is transparent: for black, set another entry to black.
- 12 to 20 colors chosen together look better than the starting ones. Give each material a dark, a middle and a light shade, and keep
  the background darker or paler than the sprites.
- Paint a fixed background once, when the game starts. WINDOW keeps its content: clear it with 0 before writing the score again.
- The usual font has capitals, small letters, the accents of western Europe, digits and `. : ; - ! ¡ ? ¿ / , + ( ) ' " « » … %`. A
  character is 4 pixels wide: 80 per line. Accents go 2 pixels above `y`, tails 1 pixel below: put lines 9 pixels apart.
  Capitals are easier to read for scores and short messages.
- `clear`, `rect` and `text` draw on plane 0 at the start of each frame, or on the bitmap plane chosen with drawTo / draw_to.
- Images computed by the game are still possible with loadImage / load_image. Give them numbers from 0: sheets take the last ones. At most
  1024 images, and 4 MB, at the same time.

### Models made of cubes

For the `voxel` library, which shows landscapes and objects in relief. A model is a drawing per layer, seen from above:

    palette   day    red=80:shades(e83c3c) brass=88:shades(ffe048)
    materials ship   r=red y=brass
    materials foe    r=brass y=red
    model     plane  file=assets/models/plane.txt  size=5x4  materials=ship
    model     gift   file=assets/models/gift.txt   size=7x7  materials=ship  view=front  depth=3

- The file has the layers one under the other, from the top of the object to its bottom, with a comment or an empty line between them. The first
  row of a layer is the front. `.` is empty, each letter is a material. The number of layers is the one of the file.
- `materials`: the first of the 8 colors of each letter, from dark to light. The console chooses the shade of each face. `shades(...)` makes the 8 colors, or
  write them one by one. Give 8 entries of its own to each material: `build` warns when two of them overlap.
- With `view=front`, the file is one drawing of what one sees in front of the object, `depth` cubes thick: a sign, a gift, a letter.
- drawModel / draw_model shows it by its name, turned in any direction, with other materials for an enemy of another kind. readModel / read_model
  gives its cubes to the game, to break it into pieces. At most 128 cubes per side, 65536 in all.

The ground of a landscape can have textures, with nothing in the code: every ground cube of the color `grass` gets these two images.

    texture   grass  top=blocks.grass  side=blocks.turf

- `grass` is the first of 8 colors in a palette, such as `grass=56:shades(5fae45)`. The landscape that the library invents has its own colors: give their
  numbers the same names. 15 textures at most.
- Images are 4x4, 8x8 or 16x16. Without `side=`, the top is everywhere. A side twice as high has a second drawing, for the cubes below the first one: grass
  hanging over earth, then earth alone.
- Draw them as seen from above, with the 3 lightest shades of any material: the sides get darker by themselves.

### A sprite on a map that scrolls, turns or zooms

`scroll`, `transform` and `floor` move planes, never sprites. With `scroll(plane, camX, camY)`, the point (x, y) of the map is on the screen at
(x - camX, y - camY). With `transform(plane, camX, camY, angle, zoom)`, where the camera is at the center of the screen:

    dx = x - camX    dy = y - camY
    screenX = 160 + (dx * cos(angle) + dy * sin(angle)) * zoom
    screenY = 120 + (dy * cos(angle) - dx * sin(angle)) * zoom

Give the sprite the origin `center`, and the same zoom.
Its angle on the screen is its angle on the map minus the one of the camera. Do not ask for sprites that are out of the screen.

## The card, the players and the save

`game/cart.txt` tells the page and the site what they must know:

- `title`, `author`, `players`: fill them in, the page shows them. `dist/` names its file after the title. `author` is the name that the player wants to show, as everyone will read it: ask
  them, never take one from their computer. Until they answer, write `an agent`.
- `description.fr`, `description.en`...: one short sentence, 160 characters at most, that says what the player does, on one line for each language. Sites and menus show it: write it when the game
  is finished. **Begin with the language of the player**: a reader whose language is missing gets the first line. Then offer to add others, and show them your translations.
- `fps`: 60, or 30 for twice the work in each frame: see "Load". Everything that counts frames then goes half as fast, except `anim`, sounds and songs.
- `icon`: an image of the game, such as `hero:4` or `hero.jump`, or a PNG file of 256x256 at most. 16x16 to 64x64 is enough.
- `cover`: a PNG file of 320x240 that makes people want to play, `game/cover.png`. Nothing makes it for you. When the game is finished, **offer to make
  one**, and make it whenever you are asked: pick the best picture of `out/shots`, or have the game draw one on purpose, with its title and its characters: a scene
  added for one run, whose picture you copy from `out/shots`, then removed.
- `source`: with `hidden`, the published game holds compiled scripts, without comments or line numbers. With `open`, anyone can read its TypeScript. Ask
  before opening it: what is published cannot be taken back. Rust is always compiled. In both cases, comments are removed from every text file, and drawings, maps
  and models are compressed: not readable at first sight, but not secret. Trials keep everything in `out/game.wasm`.
- `category=demo`: only when the player asks for a demo, which shows an ability of the console. Without this line it is a game, and sites sort them.
- `id`: never change it, the saves of the players belong to it. A copy that becomes another game must lose its `id` line, and gets a new one.

- For two players or more, write `players=2`, and read the buttons of each player. With one gamepad, player 1 has the keyboard and player 2
  the gamepad: the page says who plays with what.
- `mouse=yes`: the game reads the mouse. Without this line, it has none.
- `debug=yes`: `log` writes its messages. Without this line it writes nothing, anywhere. Set it while you look for a mistake, then write `debug=no`
  before you publish: `fablecart build` warns you, because the browser of the players would receive the messages. `watch` never needs it.
- `save` replaces everything that the game kept, `load` gives it back, or nothing the first time. Keep what the player would hate to lose
  (best score, open levels), and save when it changes, not on every frame. Your next version will read the saves of this one.
- `run` starts without a save. `--end-save out/a.save` writes the one left by the game, and `--start-save out/a.save` starts from it: prove
  that the game finds its save again. A recording of the player holds the save that they had.

## The names of the buttons

One player presses X on a keyboard, another one B on an Xbox gamepad, CIRCLE on a PlayStation one: for the game it is always A. buttonName / button_name gives the name that
this player reads, and it changes when they plug a gamepad: ask for it in every frame that draws it, never once in a constant.

- It has 8 characters at most, such as `X`, `ENTER`, `R SHIFT`, `TRIANGLE` or `OPTIONS`: leave room, and center the text from its real length.
- There is also a name for the whole cross: `ARROWS` or `D-PAD`. With several players, each one has the names of what they hold: give the number of the player.
- Your trials have the names of the console, A, B, START and SELECT, on every computer. To see the others, add a rule to `--press` or to a file of `--inputs`:
  `0 device keyboard`, or `300 device 2:playstation` for player 2 from frame 300. The devices are `gamepad`, `keyboard`, `xbox`, `playstation`, `playstation5` and `nintendo`.
  Look at each screen that names a button with `keyboard` and with `playstation`, the longest ones.

## The languages

Write the first version in the language of the player, texts of the screen included. The usual font has the letters of western Europe only.

When the game is finished, offer **once** to translate it, and into which languages. If the player says yes:

- `languages=fr,en` in `game/cart.txt`: those that the game has, the first one for everybody who reads none of them. The title and the cover stay the same in all of them.
- `language()` answers one of this list, chosen by the console from the languages of the player. It is fixed when the game starts, and a state that is opened again
  keeps its own. The game does not ask for it on a screen of its own.
- Put all the texts in one file of the code, one table for each language with the same keys, so that a missing one is seen by the compiler. Do not build a
  sentence from pieces: their order changes from one language to another.
- `--language en` starts a run in this language, without it the first of the list. **Look at every screen in every language**: a translation is often a third longer than the first
  text, and is cut or covers something. Show your translations to the player, who may know better.

## The mouse

Only when the game needs it: with `mouse=yes` in `game/cart.txt`. Say on the screen what a click does, and keep the gamepad usable when it makes sense: some players
have no mouse.

- `mouse()` gives its place `x`, `y` in pixels of the screen, and its movement `dx`, `dy` since the last frame. As long as it has not moved, x and y are -1.
- Its buttons are `"click"` and `"rightclick"` (`Button::Click`, `Button::RightClick`), read like the others: held, or just pressed.
- The console draws the cursor above everything, and it is in your pictures. It is an arrow; `cursor` replaces it with an image or an animation of `sprites.txt`, such
  as a hand over a button or a sight, hides it, or gives the arrow back.
- To look around in first person, `captureMouse(true)` / `capture_mouse(true)`: no cursor and no border, only `dx` and `dy`. In a browser, the player must click first, and
  Escape takes the mouse back at any time: the page then pauses the game by itself. The game can still be without the mouse, at the start or when the browser refuses it. So when `mouse().captured` is
  false, wait and draw "PAUSED": the page tells the player to click, and this click is not given to the game. Free the mouse for a menu.

In `--press` and in the files of `--inputs`:

    20 mouse 46,37                 place, kept until the next one
    20-25 click                    a button like the others
    40-80 mouse 46,37 to 200,90    moves in a straight line
    100-130 move 3,-1              movement of each frame, when the game holds the mouse
    140-160 uncaptured             the player pressed Escape: prove that the game pauses

Without a window, the mouse is given as soon as the game asks for it. `click` has no place: put the mouse first.

## Load

The computer of the player may be much slower than this one. The console counts the work of every frame, always the same for the same
buttons, and `load` compares it with what a small computer can do: **stay under 100 percent in every frame**, and aim for 70 on average.

**A game above 100 percent slows down, on every computer**, the fastest ones included. What a frame has too much is carried over: the next light frames pay
it back, and each time that a whole frame is owed, the game waits for one more turn. A single heavy frame among light ones is not seen, a game always at 150
percent runs at 40 frames a second. The picture and the buttons wait, the sound goes on.

- `seconds_lost`: how long the game waited because of its work. The report warns from 1 percent of its time, and `fablecart build` too.
- `average_percent`, `heaviest_percent` with its `heaviest_frame`, `frames_over_100`: a few heavy frames while a level loads are fine.
- `average` and `heaviest`: what costs the most, on average and in the heaviest frame. "code of the game" is your own code.
- Try the busiest moments of the game: a run that stays on the title proves nothing. `fablecart play --load` shows it to the player, under the picture.

What one frame costs, in percent:

| What | Load |
|---|---|
| 100 sprites of 16x16, or 10 of 64x64 | 2 |
| 100 sprites of 16x16, turned: the most at 45 degrees, and a large one costs as much as its surface | 8 to 15 |
| 100 sprites of 16x16, zoomed twice without turning | 8 |
| `clear`, or a `rect` over the whole screen | 0.2 |
| 10 lines of 40 characters | 3 to 4 |
| A plane of tiles, or a bitmap | 6.5, or 1.5 |
| A plane with `transform` or `floor` | 18 over the whole screen, less if it is hidden by its horizon |
| A whole landscape of the `voxel` library | 40 to 80 |
| 10,000 turns of a small loop in TypeScript | 30 to 60 |
| 10,000 turns of a small loop in Rust | 1 to 2 |

To make a game lighter, begin with the first line of `average`:

- **Code of the game**: compute heavy things once in `init`, look only at what is near the camera, spread long searches over several
  frames, and compare with everything only when something moves. In TypeScript, loops over pixels or cells are the usual cause, also when each turn only calls `rect` or `setTile`: the loop costs more than what it
  draws. To know what a function costs, do its work twice in a copy of the game: the difference is its cost.
- **Things that look at each other**: comparing each car with every car, or every person with every car, is often the heaviest part. Put them in
  squares of the map first, and only compare those of the same squares.
- **A long list to put in order** to take the few closest ones: look for these few only.
- **Turned sprites and planes**: draw the turned images once into a sheet; call `scroll` instead of `transform` when nothing turns and the zoom is 1.
- **Planes**: a plane costs the same when it is almost empty. Draw its content into another one, or hide it with `planeOff` while it shows nothing.
- **Voxel landscapes**: cubes of 2 cells or more with `blocks` cost less than a smooth ground, and a shorter `distance` helps a little.
- **A heavy frame from time to time**: cut its work into parts, one per frame.
- **Nothing left to remove**: `fps=30` in `game/cart.txt` gives twice the work to each frame, and `load` counts from there. Movements are less smooth: ask the
  player first, and double the speeds that count frames.

`speed` gives the time on this computer, which says nothing about others.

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
- Drawing on WINDOW does not hide the sprites whose `priority` is WINDOW, such as the hearts of the score: for a screen that closes, stop asking for them.
- Planes made of tiles ignore clear, rect and text. Making a plane again also forgets its scroll.
- The angle of a plane is the one of the camera; the angle of a sprite is the one of the picture. Both are in degrees, clockwise.
- Positions may be fractions: keep them in your state, they are rounded when drawing.
- A function that calls itself has a limit, a few hundred calls: to fill an area or to follow a path through a large map, write a loop with a list of the cells that are left.
- Two fast objects can pass through each other between two frames: compare the distance they travel.
