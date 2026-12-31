// Every function of the console, called at least once: a page for each part, with what the game can verify by itself.
// What only an eye or an ear can tell is on the page, and compared from one host to another by the tests.
import {
  WINDOW, button, buttonName, buttonPressed, captureMouse, clear, color, cursor, drawTo, floor, frame, getTile, image, imageSize, language, load, loadImage, loadPixels, loadSample, loadSounds,
  loadSprites, loadWav, log, mapCells, mixPalettes, mouse, planeBitmap, planeColors, planeOff, planeTiles, playMusic, playSound, random, readModel, rect, save, scroll,
  scrollLine, setColor, setMap, setTile, showMap, sprite, stopMusic, stopSound, text, transform, tuneSound, unloadSprites, usePalette, watch,
} from "cart-sdk";
import type { Button, Origin, Player } from "cart-sdk";
import { blocks, draw, drawCube, drawModel, drawModelImage, height, landscape, load as loadLand, look, project, scale, screenX, screenY } from "voxel";

export interface Page {
  title: string;
  start(): void;
  play(turn: number): void;
}

/** Images made by the game: far from the numbers that sprite files take first. */
const MADE = 900, HEIGHTS = 910, COLORS = 911, PIECES = 912;

export const answers: { name: string; good: boolean }[] = [];

/** Notes whether the console gave the expected answer. Playing the pages again replaces the first answers. */
function expect(name: string, good: boolean): void {
  const known = answers.find((answer) => answer.name === name);
  if (known) known.good = good;
  else answers.push({ name, good });
  if (!good) log(`wrong answer: ${name}`);
}

const pictures: Page = {
  title: "PICTURES",
  start() {
    planeBitmap(0);
    loadImage(MADE, ["6666", "6776", "6..6"]);
    loadPixels(MADE + 1, 16, 16, Array.from({ length: 256 }, (_, i) => color("water") + ((i % 16) + (i >> 4))));
    const made = imageSize(MADE), robot = imageSize("robot");
    expect("loadImage", made.width === 4 && made.height === 3);
    expect("imageSize", robot.width === 16 && robot.height === 16);
    expect("image", image("robot", 1) === image("robot") + 1 && image("robot.still") === image("robot"));
    loadSprites("small.sprites.txt");
    const guest = image("guest");
    expect("loadSprites", guest >= 0 && imageSize("guest").width === 8);
    unloadSprites("small.sprites.txt");
    expect("unloadSprites", imageSize(guest).width === 0);
  },
  play(turn) {
    clear(color("night"));
    text("FLIP", 20, 26, color("dim"));
    [{}, { flipX: true }, { flipY: true }, { flipX: true, flipY: true }].forEach((flip, i) => sprite("arrow", 60 + i * 20, 24, flip));
    text("COLORS", 180, 26, color("dim"));
    sprite("robot.still", 220, 20);
    sprite("robot.still", 244, 20, { colors: "painted" });
    sprite(MADE, 276, 26);
    sprite(MADE + 1, 290, 20);
    text("ORIGIN: THE CROSS STAYS IN PLACE", 20, 50, color("dim"));
    const origins: Origin[] = ["topleft", "top", "topright", "left", "center", "right", "bottomleft", "bottom", "bottomright", [4, 12]];
    origins.forEach((origin, i) => {
      const x = 30 + i * 29;
      sprite("robot.still", x, 82, { origin, angle: turn * 3 });
      rect(x - 2, 82, 5, 1, color("red"));
      rect(x, 80, 1, 5, color("red"));
    });
    text("ZOOM", 20, 116, color("dim"));
    [0.5, 1, 1.5, 2, 3, 4].forEach((zoom, i) => sprite("robot.walk", 60 + i * 42 + zoom * 6, 182, { zoom, origin: "bottom", since: i * 4 }));
  },
};

/** Four pictures of the same map: straight, in waves, turned, then lying as a floor. */
const planes: Page = {
  title: "PLANES",
  start() {
    const size = showMap(1, "level");
    expect("showMap", size.columns === 20 && size.rows === 15);
    const starts = mapCells("level", "S");
    expect("mapCells", starts.length === 3 && starts[0]!.column === 2 && starts[0]!.row === 4);
    planeTiles(2, 32, 32, 16);
    setMap(2, Array.from({ length: 32 * 32 }, (_, i) => (((i % 32) + (i >> 5)) % 4 === 0 ? image("blocks", 2) : -1)));
    expect("setMap", getTile(2, 0, 0) === image("blocks", 2) && getTile(2, 1, 0) === -1);
    setTile(2, 1, 0, image("blocks", 3), { flipX: true });
    expect("setTile", getTile(2, 1, 0) === image("blocks", 3));
    expect("getTile", getTile(2, 32, 0) === -1);
    planeOff(0);
  },
  play(turn) {
    const part = Math.floor(turn / 45) % 4;
    planeColors(1, part === 1 ? "painted" : undefined);
    if (part < 2) {
      scroll(2, turn / 2, turn / 4);
      scroll(1, turn, 0);
      for (let line = 0; line < 240; line++) scrollLine(1, line, part === 1 ? Math.sin((line + turn * 2) / 12) * 6 : 0);
    } else if (part === 2) {
      transform(1, 160, 120, turn * 4, 0.6 + (turn % 45) / 45);
      transform(2, 256, 256, -turn * 2, 1);
    } else {
      planeColors(1);
      floor(1, 160, 120 - turn, turn, 40, 80);
      planeOff(2);
    }
    sprite("robot.walk", 150, 100, { priority: part === 0 ? 1 : 3 });
    drawTo(WINDOW);
    text(["SCROLL", "SCROLL EACH LINE, OTHER COLORS", "TURN AND ZOOM", "FLOOR"][part]!, 4, 16, color("white"));
  },
};

const colors: Page = {
  title: "COLORS AND TEXT",
  start() {
    planeBitmap(0);
    expect("color", color("steel") === 80 && color("water") === 100);
  },
  play(turn) {
    if (turn < 60) usePalette(turn < 30 ? "day" : "dusk");
    else mixPalettes("dusk", "day", Math.min(1, (turn - 60) / 60));
    // An entry that no palette names.
    setColor(200, ((turn * 2) & 0xff) << 8 | 0x400040);
    clear(color("back"));
    for (let i = 0; i < 56; i++) rect(20 + i * 5, 20, 5, 24, color("water") + i);
    for (let i = 0; i < 16; i++) rect(20 + i * 10, 48, 10, 12, color("steel") + i);
    rect(190, 48, 110, 12, 200);
    text("BENCHMARK", 20, 72, -1, "title");
    text("BENCHMARK", 20, 88, -1, { font: "title", zoom: 3, colors: "painted" });
    text("The quick brown fox: 0123456789 +-/=%", 20, 124, color("white"));
    text("\u00c9t\u00e9, na\u00efve, gar\u00e7on, \u00dcber, ma\u00f1ana", 20, 138, color("yellow"));
    text("BIG", 20, 152, color("green"), { zoom: 4 });
  },
};

let held = 0;

const sounds: Page = {
  title: "SOUND",
  start() {
    planeBitmap(0);
    loadSounds("sounds.txt");
    loadWav(0, "assets/sounds/drum.wav");
    loadSample(1, 8000, Array.from({ length: 1600 }, (_, i) => Math.sin(i / 3) * (1 - i / 1600) * 0.5));
    playMusic("theme");
    held = playSound("hold", { volume: 60 });
    expect("playSound", held !== 0);
  },
  play(turn) {
    tuneSound(held, { note: 57 + turn / 15, pan: Math.sin(turn / 20) * 100 });
    if (turn % 30 === 0) playSound("drum");
    if (turn === 45 || turn === 105) playSound("buzz", { note: "C5", pan: -60 });
    if (turn === 140) stopSound(held);
    if (turn === 150) stopMusic();
    clear(color("back"));
    const lines = ["A SONG, UNTIL IT STOPS", "A SOUND THAT RISES AND GOES FROM LEFT TO RIGHT", "A DRUM, FROM A FILE", "A BELL, COMPUTED"];
    const lit = [turn < 150, turn < 140, turn % 30 < 8, (turn >= 45 && turn < 60) || (turn >= 105 && turn < 120)];
    lines.forEach((line, i) => {
      sprite("spark", 40, 48 + i * 24, { zoom: lit[i] ? 1.5 : 0.75, origin: "center" });
      text(line, 56, 46 + i * 24, color(lit[i] ? "white" : "dim"));
    });
  },
};

const BUTTONS: readonly Button[] = ["left", "right", "up", "down", "a", "b", "x", "y", "l", "r", "start", "select"];
let presses = 0;

const inputs: Page = {
  title: "BUTTONS AND MOUSE",
  start() {
    planeBitmap(0);
    cursor("arrow", { origin: "topleft" });
    const { x, y } = mouse();
    expect("buttonName", BUTTONS.every((name) => buttonName(name).length > 0 && buttonName(name).length <= 8) && buttonName("cross").length > 0);
    expect("language", ["en", "fr"].includes(language()));
    expect("mouse", (x === -1 && y === -1) || (x >= 0 && x < 320 && y >= 0 && y < 240));
  },
  play(turn) {
    clear(color("back"));
    for (const player of [1, 2, 3, 4] as readonly Player[]) {
      const y = 24 + player * 22;
      text(`PLAYER ${player}`, 12, y, color("white"));
      BUTTONS.forEach((name, i) => {
        rect(56 + i * 21, y - 4, 20, 13, color(button(name, player) ? "green" : "night"));
        text(buttonName(name, player).slice(0, 5), 58 + i * 21, y, color("dim"));
        if (buttonPressed(name, player)) presses++;
      });
    }
    const { x, y, dx, dy, captured } = mouse();
    if (buttonPressed("click")) presses++;
    // Only on request: a page that holds the mouse asks the player.
    if (buttonPressed("rightclick")) captureMouse(!captured);
    if (turn === 90) cursor();
    if (turn === 150) cursor(false);
    text(`MOUSE ${x},${y}  MOVES ${Math.round(dx)},${Math.round(dy)}  ${button("click") ? "CLICK" : ""}${captured ? "  HELD" : ""}`, 12, 150, color("white"));
    text(`${presses} PRESSES`, 12, 164, color("dim"));
    text("THE RIGHT BUTTON OF THE MOUSE HOLDS IT, OR FREES IT", 12, 178, color("dim"));
    text(language() === "fr" ? "CETTE LIGNE EST DANS LA LANGUE DU JOUEUR" : "THIS LINE IS IN THE LANGUAGE OF THE PLAYER", 12, 192, color("white"));
  },
};

interface Kept {
  runs: number;
}

let first = 0;

const memory: Page = {
  title: "MEMORY AND TIME",
  start() {
    planeBitmap(0);
    first = frame();
    const runs = (load<Kept>()?.runs ?? 0) + 1;
    save({ runs });
    expect("save, load", load<Kept>()?.runs === runs);
    const drawn = Array.from({ length: 200 }, () => random(6));
    expect("random", drawn.every((value) => value >= 0 && value < 6 && Number.isInteger(value)) && new Set(drawn).size === 6);
    watch("runs", runs);
  },
  play(turn) {
    if (turn === 1) expect("frame", frame() === first + 1);
    clear(color("back"));
    text(`THIS BENCHMARK WAS PLAYED ${load<Kept>()?.runs ?? 0} TIMES HERE`, 12, 40, color("white"));
    text(`FRAME ${frame()}`, 12, 54, color("dim"));
    for (let i = 0; i < 40; i++) rect(12 + i * 7, 140 - random(60), 6, 4, color("water") + i);
  },
};

const voxels: Page = {
  title: "LANDSCAPE LIBRARY",
  start() {
    planeBitmap(0);
    const model = readModel("drone");
    expect("readModel", model.width === 5 && model.depth === 4 && model.height === 2 && model.cubes.length === 40);
    loadPixels(PIECES, model.width, model.depth * model.height, model.cubes);
    // A landscape of the game, with a hill in the middle, then the invented one.
    const heights = new Array<number>(65536).fill(0), cover = new Array<number>(65536).fill(color("grass") + 7);
    const snow = color("snow") + 7, rock = color("rock") + 7;
    for (let y = -40; y < 40; y++) {
      for (let x = -40; x < 40; x++) {
        const high = Math.round(100 - Math.hypot(x, y) * 2.5), place = (y + 128) * 256 + x + 128;
        if (high <= 0) continue;
        heights[place] = high;
        cover[place] = high > 60 ? snow : rock;
      }
    }
    loadPixels(HEIGHTS, 256, 256, heights);
    loadPixels(COLORS, 256, 256, cover);
    blocks(0);
    loadLand(HEIGHTS, COLORS, 0.25);
    expect("voxel load, height", height(128, 128) > height(10, 10) + 10);
    look(128, 200, 20, 0, 100, 200);
    expect("project", project(128, 160, 20) === 1 && Math.abs(screenX() - 160) < 2 && Math.abs(screenY() - 100) < 2 && scale() > 3 && project(128, 240, 20) === 0);
  },
  play(turn) {
    if (turn === 60) {
      landscape(7, color("water"));
      usePalette("day");
    }
    if (turn === 120) blocks(8);
    const ground = turn < 60 ? 20 : 60;
    clear(color("back"));
    draw(128, 200, ground + 10, turn / 4, 100, 200);
    drawModel("drone", 120, 176, ground + 8, { size: 1, angle: turn * 3, pitch: 10 });
    drawModelImage(PIECES, 2, 136, 176, ground + 8, { angle: -turn * 3, flash: turn % 30 < 4 ? color("snow") : undefined });
    drawCube(128, 172, ground + 14, 2, color("flame"));
    text(["YOUR OWN MAP", "AN INVENTED ONE", "MADE OF CUBES"][Math.floor(turn / 60)] ?? "", 4, 16, color("white"));
  },
};

export const PAGES: readonly Page[] = [pictures, planes, colors, sounds, inputs, memory, voxels];
