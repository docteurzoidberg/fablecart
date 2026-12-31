**English** · [Français](README.fr.md)

<div align="center">

<a href="https://docteurzoidberg.github.io/fablecart/"><img src="docs/images/banner.png" alt="Fablecart" width="100%"></a>

### Tell a game. Play it.

**Fablecart is a fantasy console made for agents.**<br>
You describe the game you want, your LLM writes it, plays it, looks at it and fixes it.<br>
You never have to write a line of code.

![Status: prototype](https://img.shields.io/badge/status-prototype-ef7d57)
![Games in TypeScript and Rust](https://img.shields.io/badge/games-TypeScript%20%7C%20Rust-3178c6)
![Runs on WebAssembly](https://img.shields.io/badge/runs%20on-WebAssembly-654ff0)
[![License: MIT](https://img.shields.io/badge/license-MIT-38b764)](LICENSE)

**[Play the demos](https://docteurzoidberg.github.io/fablecart/)** ·
[Make a game with your agent](#make-a-game-with-your-agent) ·
[Choose a language](#choose-a-language) ·
[Without an agent](#without-an-agent) ·
[The machine](docs/spec/README.md) ·
[Architecture](#architecture) ·
[Roadmap](#roadmap)

</div>

> [!WARNING]
> **Prototype, work in progress.** Nothing is stable: the contract between the games and the console, the tools and the formats
> change without notice, and a game written today may not run tomorrow. The code in `prototypes/` is throwaway code.

## See it move

### Games

Complete games, written by agents alone. Click on one to play it.

<table>
  <tr>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-strike.wasm"><img src="docs/images/voxel-strike.gif" alt="A boss made of cubes explodes in front of the ship" width="260"></a></td>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/small-time.wasm"><img src="docs/images/small-time.gif" alt="A stolen red car crosses a bridge and reaches the garage" width="260"></a></td>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/lantern-keep.wasm"><img src="docs/images/lantern-keep.gif" alt="Two keepers light the lanterns of a library full of ghosts" width="260"></a></td>
  </tr>
  <tr>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-strike.wasm"><b>▶ Voxel Strike</b></a><br>Three stages and three bosses, in Rust</td>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/small-time.wasm"><b>▶ Small Time</b></a><br>A city, cars to steal and the police, in TypeScript</td>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/lantern-keep.wasm"><b>▶ Lantern Keep</b></a><br>Six levels to light up, alone or with a friend, in TypeScript</td>
  </tr>
</table>

What the agents were asked, and how long it took, is [further down](#does-it-work).

### Technical demos

Each one shows one ability of the console, and the last one checks them all. Their code is in [`demos/`](demos), one folder each.

<table>
  <tr>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-flight.wasm"><img src="docs/images/voxel-flight.gif" alt="A plane flies over a valley of textured cubes" width="260"></a></td>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/airship.wasm"><img src="docs/images/airship.gif" alt="An airship seen from the side, from above, then from behind" width="260"></a></td>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/living-colors.wasm"><img src="docs/images/living-colors.gif" alt="A village by a waterfall, from the evening to the morning" width="260"></a></td>
  </tr>
  <tr>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-flight.wasm"><b>▶ Voxel Flight</b></a><br><b>Voxel library</b>: cubes, textures, smooth ground</td>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/airship.wasm"><b>▶ Airship</b></a><br><b>Planes</b>: parallax, rotation, zoom, floor in perspective</td>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/living-colors.wasm"><b>▶ Living Colors</b></a><br><b>Palette</b>: 256 colors that change, on a picture painted once</td>
  </tr>
  <tr>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/swarm.wasm"><img src="docs/images/swarm.gif" alt="A galaxy of colored darts becomes a ball" width="260"></a></td>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/rock-shooter.wasm"><img src="docs/images/rock-shooter.gif" alt="A ship shoots at falling rocks" width="260"></a></td>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/sound-room.wasm"><img src="docs/images/sound-room.gif" alt="The notes of a song go by under twelve pads" width="260"></a></td>
  </tr>
  <tr>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/swarm.wasm"><b>▶ Swarm</b></a><br><b>Sprites</b>: 512 at once, turned, enlarged and recolored</td>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/rock-shooter.wasm"><b>▶ Rock Shooter</b></a><br><b>A whole game</b> in one short file, with a saved best score</td>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/sound-room.wasm"><b>▶ Sound Room</b></a><br><b>Sound</b>: 16 voices, waves, samples, echo, songs as text</td>
  </tr>
  <tr>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/benchmark.wasm"><img src="docs/images/benchmark.gif" alt="Robots walk on scrolling maps, then a flight over cubes" width="260"></a></td>
  </tr>
  <tr>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/benchmark.wasm"><b>▶ Benchmark</b></a><br><b>Everything</b>: each function checked, then the speed of this device</td>
  </tr>
</table>

These clips are real games, recorded by the console without a window.

## Make a game with your agent

> [!NOTE]
> **Not open yet.** Players will have their own repository, much lighter than this one: a guide for agents, examples, and an empty folder for your games. Your agent will
> download the console there by itself, with nothing to compile. What follows is what it will look like.

**1. Open your agent in the repository of the players**, and ask it to install Fablecart. It is done once, for all your games.

**2. Tell it your game**, the way you would tell a friend:

```text
Make a game where a cat steals fish on a market without being seen by the merchants.
```

That is all it needs. It starts from a game that already runs, with a guide written for it, and a single command to check, play and look at the game.

**3. Play, then ask for more:**

```text
Let me play.
The merchants are too fast. And add a dog that wakes up when I run.
Put some music, something sneaky.
```

<details>
<summary><b>Try it today</b>, on Linux, Windows or Mac</summary>

The console still changes: a game made today may need to be built again with a later version. Tell your agent:

```text
Download the latest console for this computer from
https://github.com/docteurzoidberg/fablecart/releases/latest
and check its fingerprint with SHA256SUMS. Decompress it, run "fablecart setup",
and ask me what it tells you to ask.
Then create a TypeScript game in ~/my-game with "fablecart new".
```

By hand, it is the same thing: [install the console](docs/guide/install.md). You can also [compile it yourself](software/README.md).

Then open your agent in `~/my-game`, and go on with step 2.

</details>

### What happens in between

<img src="docs/images/loop.svg" alt="You describe your game, your agent writes it, the console plays it alone and answers with pictures, sounds, values and errors until it works, then you play." width="100%">

An LLM writes code well, but it cannot see the screen, hear the sound or hold a gamepad. Fablecart gives it all three:

- **It plays without a window.** Ten seconds of game run in less than one, with scripted buttons.
- **It sees.** One sheet gathers the pictures of the moments it asked for.
- **It hears.** A report lists the notes, the effects, their level and what went wrong.
- **It goes back in time.** Same buttons, same pictures, everywhere: a bug can always be replayed.
- **It replays your game.** Yours is recorded while you play: say "it froze on the bridge", and it sees what you saw.
- **It understands its mistakes.** Every error gives the file, the line and the accepted values. Silent mistakes become warnings.

### Does it work?

Three trials so far, each with a fresh agent and the guide of the folder as its only documentation.

**First trial, in Rust.** The prompt, simplified:

```text
Make me a complete little voxel shooter: we follow the plane from behind, above a landscape
of cubes, and enemies come from the front. When they explode, their cubes fly everywhere.
```

Seventeen minutes later: three stages, three bosses, a title screen, music, and a game that can be won and lost.

**[▶ Play Voxel Strike live](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-strike.wasm)** · [its code](games/voxel-strike/game/src), written by agents alone

**Second trial, in TypeScript.** The prompt, simplified:

```text
Make me a complete little game in the spirit of the first crime games in an open city,
seen from above. Invent the names and the pictures.
```

About forty minutes later: a city of nine districts, eight jobs, eight models of cars to steal, and police cars that hunt you down.

**[▶ Play Small Time live](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/small-time.wasm)** · [its code](games/small-time/game/src), written by agents alone

**Third trial, in TypeScript.** The prompt, simplified:

```text
I want a platform game in a haunted castle: a little lantern keeper lights the lanterns of each
room while avoiding ghosts, with several levels, night outside and warm light inside. A friend
must be able to join me on the same screen, and I want my progress to be kept.
```

About twenty minutes later: six levels, a ghost king who blows the lanterns out, a second player who can join, and saved progress.

**[▶ Play Lantern Keep live](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/lantern-keep.wasm)** · [its code](games/lantern-keep/game/src), written by agents alone

So far, only Claude has been tried. Any agent that reads files, runs commands and looks at pictures should do.

## Choose a language

**TypeScript is the recommended way to write a game.** There is no compiler to install, not even Node: the console holds an engine that is already
compiled, and only adds your scripts to it.

| Language | To install besides the console | State |
|---|---|---|
| **TypeScript** (recommended) | nothing | ✓ |
| Rust | Rust and its WebAssembly target | ✓ |
| C, C++ | a C compiler for WebAssembly, such as `wasi-sdk` or `emsdk` | planned |
| Lua, Python | nothing | planned |

A game in Rust is really compiled on your computer. Choose it if you already know it, or if your game needs more speed:

```bash
rustup target add wasm32-unknown-unknown
```

A small Docker image with everything that Rust needs is planned, for those who do not want to install it. To play a game, a browser is enough.

## Without an agent

You can also write a game yourself: it is the same folder and the same command. [Install the console](docs/guide/install.md), then:

```bash
fablecart new ~/my-game --language typescript
```

If this command is unknown, type its full path, given in the same page. The next ones are typed from the folder of the game.

A whole game, in `game/src/main.ts`:

```ts
import { button, buttonPressed, clear, loadImage, loadSounds, playSound, sprite, watch } from "cart-sdk";

let x = 152;
let jumps = 0;

export function init(): void {
  loadImage(0, [
    "..5555..",
    ".555555.",
    ".516615.",
    ".555555.",
    "..4444..",
    ".444444.",
    "..3..3..",
    ".33..33.",
  ]);
  loadSounds("sounds.txt");
}

export function update(): void {
  if (button("right")) x += 2;
  if (buttonPressed("a")) {
    jumps++;
    playSound("jump");
  }
  clear(1);
  sprite(0, x, 116, { zoom: 2 });
  watch("x", x);
  watch("jumps", jumps);
}
```

Play it without a window with `fablecart run --frames 120 --press "30 a; 60-80 right; 70 a"`, and read the answer (excerpt):

```json
{
  "ok": true,
  "frames": 120,
  "warnings": [],
  "watched": { "jumps": { "first": 0, "last": 2, "timeline": "0=0 30=1 70=2" } },
  "sheet": "out/shots/sheet.png",
  "sound": { "peak_percent": 13.0, "played": ["sound \"jump\": 2 times"] },
  "load": { "average_percent": 3.8, "heaviest_percent": 4.0, "frames_over_100": 0 }
}
```

And with a mistake in the name of the sound:

```text
cartridge error in update, frame 30: TypeError: no sound is named "jmp", known sounds: jump
    at update (main.ts:24:5)
```

| Command | Effect |
|---|---|
| `fablecart build` | checks the game, and gives the line of every mistake |
| `fablecart run` | plays it without a window, and returns the report |
| `fablecart play` | opens it to you, in a window on Linux, in your browser elsewhere |

## The machine

| Part | What it offers |
|---|---|
| **Screen** | 320×240, 256 colors among 16.7 million, 60 frames per second |
| **Planes** | 4 scrolling planes, pictures or tile maps, with rotation, zoom and floor in perspective, and 1 fixed plane for the score |
| **Sprites** | 512 per frame, with rotation and zoom, in front of any plane |
| **Sound** | 16 voices, drawn or computed waves, samples, echo, music written as text |
| **Memory** | 16 MB for the game |
| **Cartridge** | a single `.wasm` file, with its images, its sounds and its libraries |
| **Languages** | TypeScript and Rust today; C, C++, Lua and Python next |
| **Libraries** | shared by every language; the first one draws voxel landscapes |

Every detail, with what is built and what is only planned: [reference sheets](docs/spec/README.md).

## Architecture

<img src="docs/images/architecture.svg" alt="The cartridge holds the game, its files and its libraries. It only reaches the core of the console, which gives its picture and its sound to a browser, to a program without a window or to a window." width="100%">

- **One core for everything.** The same Rust code runs in the browser, compiled to WebAssembly, and in the programs of the computer. It draws each picture and
  computes each sound itself, so that a game gives exactly the same result everywhere.
- **The cartridge holds all it needs**: the game, its images, its sounds, its libraries and, for TypeScript, the engine that runs it.
- **The rest only shows and listens**: it gives the buttons to the core sixty times per second, and takes back a picture and some sound.
- **The speed is the one of the console**, not the one of your computer. The core counts the work of each frame, with the same limit for everybody: a game that is smooth
  on a big computer does not become too heavy for a small one without a warning.

### Play a game from someone you do not know

A cartridge is a program, written by someone else or by their agent. The console does not trust it.

| Wall | What it does | State |
|---|---|---|
| **Closed list of functions** | a cartridge can only call the console: draw, play a sound, read the buttons. No function opens a file, the network or another program, and a cartridge that asks for anything else is refused before it starts | ✓ |
| **Limits** | its memory, its pictures, its sounds and its save are bounded, and a game that never gives the picture back is stopped | ✓ |
| **Closed process** | in the coming programs for Linux and Windows, the game runs apart, in a process that has no right on the computer. If a flaw let it through the first wall, it would still reach nothing | trial on Linux |

The trial plays the attacker: code put in the place of the game tries 13 ways out, such as reading a file, connecting or starting a program. Linux refuses all of
them, on a PC and on a small ARM computer. A game that crashes, hangs or answers nonsense does not close the window. In a browser, the
cartridge is also behind the walls of the browser itself.

> [!IMPORTANT]
> This protects you when you **play** a compiled cartridge, a `.wasm` file. **Compiling** the sources of someone else is another matter: a project in Rust can run
> its own code on your computer while it compiles. Read it first, as you would for any program.

## Find your way

| Folder | Content |
|---|---|
| [`docs/spec/`](docs/spec/README.md) | what the console is today, one sheet per part |
| `games/` | the complete games written by agents: their source, their pictures, their sounds and their tests |
| `demos/` | the seven demos of this page, with the same structure |
| [`software/`](software/README.md) | the code of the console, how to compile it and how to check it |
| [`prototypes/`](prototypes/README.md) | trial code of the study phase, that goes away little by little |
| `plans/` | working notebook, in French: decisions, steps, journal |
| `tools/` | `check.sh` checks everything, `build_site.py` makes the demo site, `build_images.py` the pictures of this page |
| `.claude/skills/` | working methods for the agents that develop the console |

The demo site is made with `python3 tools/build_site.py`, after `tools/check.sh`. It refuses to finish if a file reveals a path of
the computer that compiled it.

## Roadmap

- [x] Same console in the browser and without a window
- [x] Games in TypeScript and in Rust
- [x] Save states, planes, sprites, sound and music
- [x] Gamepads and mouse
- [x] Shared libraries, starting with voxel landscapes
- [x] A fresh agent makes a whole game from one sentence, in Rust and in TypeScript
- [x] The work of a game is counted and limited, so that it also plays on a small computer
- [x] Install, update and remove the console on Linux, Windows and Mac
- [ ] Fix what slowed the agents down
- [ ] The repository of the players, where an agent installs the console by itself
- [ ] A program with a window, without a browser: start animation, menus, and each game closed in its own process. Linux first, then Windows
- [ ] Specification v0, then a first real version
- [ ] Phones
- [ ] The website opens: publish your games there, and play those of others
- [ ] Tools to retouch the pictures and the music of a game yourself
- [ ] C, C++, Lua and Python

## License

[MIT](LICENSE). The software embedded in the demos is listed on the site, with its licenses.
