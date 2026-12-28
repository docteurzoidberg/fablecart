// A starting point: something to move, a sound, a value to watch. Replace it with the game.
import { WINDOW, button, buttonPressed, clear, drawTo, loadImage, loadSounds, playSound, rect, setColor, sprite, text, watch } from "cart-sdk";

const PALETTE = [0x000000, 0x1a1c2c, 0x5d275d, 0xb13e53, 0xef7d57, 0xffcd75, 0xf4f4f4, 0x38b764, 0x257179];
const HERO = 0;
const GROUND = 200;
// The hero is 8x8, zoomed twice around its center: it covers 4 more pixels on each side.
const FLOOR = GROUND - 12;

let x = 152;
let y = FLOOR;
let speed = 0;
let jumps = 0;

export function init(): void {
  PALETTE.forEach((rgb, index) => setColor(index, rgb));
  loadImage(HERO, [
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
  // The background keeps its content: it is painted once.
  clear(1);
  rect(0, GROUND, 320, 40, 8);
  rect(0, GROUND, 320, 2, 7);
}

export function update(): void {
  x += (Number(button("right")) - Number(button("left"))) * 2;
  x = Math.min(308, Math.max(4, x));
  if (buttonPressed("a") && y === FLOOR) {
    speed = -4;
    jumps++;
    playSound("jump");
  }
  speed += 0.2;
  y = Math.min(FLOOR, y + speed);

  sprite(HERO, x, y, { zoom: 2 });
  drawTo(WINDOW);
  clear(0);
  text(`JUMPS ${jumps}`, 4, 4, 6);
  text("ARROWS: MOVE   X: JUMP", 116, 120, 6);

  watch("x", x);
  watch("jumps", jumps);
}
