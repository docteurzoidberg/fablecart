// Pictures described by files: sheets, animations, a font, palettes, color lists, named colors and maps.
// The Rust version shows exactly the same pictures.
import {
  WINDOW, button, buttonPressed, clear, color, drawTo, frame, getTile, image, imageSize, loadSounds, loadSprites, mapCells, mixPalettes, playSound,
  scroll, showMap, sprite, text, unloadSprites, usePalette, watch,
} from "cart-sdk";

const GROUND = 208;
const COLORS = [undefined, "blue", "green"];

let x = 40;
let y = GROUND;
let speedY = 0;
let left = false;
let jumpedAt = 0;
let moving = false;
let night = false;
// Parts of the night in the colors, out of 32.
let dark = 0;
let white = 0;
let cave = false;
let width = 0;
// Where the map has an S.
let slimes: number[] = [];

function enter(place: "village" | "cave"): void {
  cave = place === "cave";
  if (cave) loadSprites("cave.sprites.txt");
  const map = showMap(1, place);
  width = cave ? map.columns * 8 : map.columns * 16;
  if (!cave) unloadSprites("cave.sprites.txt");
  if (cave) usePalette("cave");
  else mixPalettes("day", "night", dark / 32);
  x = 40;
}

export function init(): void {
  loadSounds("sounds.txt");
  loadSprites("sprites.txt");
  loadSprites("cave.sprites.txt");
  slimes = mapCells("village", "S").map((cell) => cell.column * 16 + 8);
  white = color("white");
  enter("village");
}

export function update(): void {
  moving = button("left") || button("right");
  if (moving) {
    left = button("left");
    x = Math.max(8, Math.min(width - 8, x + (left ? -2 : 2)));
  }
  if (buttonPressed("a") && y === GROUND) {
    speedY = -5;
    jumpedAt = frame();
    playSound("jump");
  }
  speedY += y < GROUND || speedY < 0 ? 0.25 : 0;
  y = Math.min(GROUND, y + speedY);
  if (y === GROUND) speedY = 0;
  if (buttonPressed("b") && !cave) night = !night;
  if (!cave && dark !== (night ? 32 : 0)) {
    dark += night ? 1 : -1;
    mixPalettes("day", "night", dark / 32);
  }
  if (buttonPressed("start")) enter(cave ? "village" : "cave");

  const camera = Math.max(0, Math.min(width - 320, x - 160));
  clear(0);
  scroll(1, camera, 0);
  for (const [i, start] of cave ? [] : slimes.entries()) {
    const at = start + Math.abs((frame() % 200) - 100) / 2;
    const touched = Math.abs(at - x) < 14 && y > GROUND - 12;
    sprite("slime.move", at - camera, GROUND, { origin: "bottom", colors: touched ? "hurt" : COLORS[i], flipX: left });
  }
  const jumping = y < GROUND;
  const picture = jumping ? "hero.jump" : moving ? "hero.walk" : "hero";
  sprite(picture, x - camera, y, { origin: "bottom", flipX: left, since: jumpedAt });
  // The flower turns around its foot.
  if (!cave) sprite(image("village.flower"), 300, 40, { origin: "bottom", angle: frame() * 2, zoom: 2 });

  drawTo(WINDOW);
  clear(0);
  text(cave ? "CAVE" : night ? "NIGHT" : "DAY", 8, 8, -1, { font: "title", zoom: 2, colors: night ? undefined : "gold" });
  text(cave ? "UNDER THE VILLAGE" : "THE VILLAGE", 8, 28, white, { zoom: 2 });
  const heart = imageSize("hud.heart");
  for (let i = 0; i < 3; i++) sprite("hud.heart", 312 - (heart.width + 2) * i, 8, { origin: "topright", priority: WINDOW });
  sprite(night ? "hud.moon" : "hud.sun", 270, 13, { origin: "center", priority: WINDOW });
  sprite("signs.arrow", x - camera, y - 20 + (frame() % 32) / 8, { origin: "center", flipY: true });
  text("Arrows: walk   X: jump   C: day or night   Enter: cave", 8, 224, white);
  if (!cave && getTile(1, Math.floor(x / 16), 12) === image("village.flower")) {
    sprite("signs.bubble", x - camera + 8, y - 24, { origin: "bottomleft" });
    text("Ah!", x - camera + 11, y - 30, 1);
  }
  watch("x", x);
  watch("cave", cave);
}
