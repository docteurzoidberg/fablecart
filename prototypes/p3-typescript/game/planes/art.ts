// Palette, images, and a helper that cuts a drawing into tiles.
import { loadImage, loadPixels, rect, setColor } from "cart-sdk";

export const BLACK = 1, WHITE = 2, RED = 3, YELLOW = 5, GREEN = 7, NAVY = 9, GRAY = 14, DARK = 15;
const SKY = 64, SKY_COLORS = 48;
const COLORS = [
  0x000000, 0x1a1c2c, 0xf4f4f4, 0xb13e53, 0xef7d57, 0xffcd75, 0xa7f070, 0x38b764, 0x257179, 0x29366f, 0x3b5dc9, 0x41a6f6,
  0x73eff7, 0x94b0c2, 0x566c86, 0x333c57, 0x5d275d, 0x8a4f2d, 0x1f6f50, 0xd8b878, 0x5b3320, 0x7a6f9b, 0x575084, 0x2c9a56,
];

export const WALK = 0, JUMP = 2, COIN = 3, BIRD = 4, CAR = 6, PLANE = 7, SHADOW = 8, TREE_TOP = 9, TREE = 10;
let nextTile = 32;
const known = new Map<string, number>();

/** Draws `pixel(x, y)` with tiles, sharing the identical ones. Returns the cells for setMap. */
export function paint(columns: number, rows: number, size: 8 | 16, pixel: (x: number, y: number) => number): number[] {
  const cells: number[] = [];
  for (let row = 0; row < rows; row++) {
    for (let column = 0; column < columns; column++) {
      const pixels: number[] = [];
      for (let i = 0; i < size * size; i++) pixels.push(pixel(column * size + (i % size), row * size + Math.floor(i / size)));
      cells.push(tile(size, pixels));
    }
  }
  return cells;
}

/** Image number of a tile, or -1 when it is fully transparent. */
export function tile(size: 8 | 16, pixels: number[]): number {
  if (pixels.every((color) => color === 0)) return -1;
  const key = pixels.join();
  let image = known.get(key);
  if (image === undefined) {
    image = nextTile++;
    loadPixels(image, size, size, pixels);
    known.set(key, image);
  }
  return image;
}

/** Fills the bitmap plane 0 with a vertical gradient, down to the line `bottom`. */
export function drawSky(top: number, low: number, bottom: number): void {
  const mix = (shift: number, t: number) => Math.round(((top >> shift) & 255) * (1 - t) + ((low >> shift) & 255) * t) << shift;
  for (let i = 0; i < SKY_COLORS; i++) {
    const t = i / (SKY_COLORS - 1);
    setColor(SKY + i, mix(16, t) | mix(8, t) | mix(0, t));
  }
  for (let y = 0; y < 240; y++) rect(0, y, 320, 1, SKY + Math.min(SKY_COLORS - 1, Math.floor((y / bottom) * SKY_COLORS)));
}

/** Mountains that repeat every 512 pixels, in a plane of 32x15 tiles of 16 pixels. */
export function mountains(base: number): number[] {
  const wave = (x: number, turns: number, phase: number) => Math.sin((x / 512) * Math.PI * 2 * turns + phase);
  const far = Array.from({ length: 512 }, (_, x) => base - 52 - 20 * wave(x, 3, 0) - 12 * wave(x, 7, 1) - 3 * wave(x, 23, 2));
  const near = Array.from({ length: 512 }, (_, x) => base - 18 - 12 * wave(x, 4, 2) - 6 * wave(x, 11, 0));
  return paint(32, 15, 16, (x, y) => {
    if (y >= near[x]!) return 22;
    if (y < far[x]!) return 0;
    return y < Math.min(far[x]! + 9, base - 66 + ((x * 5) % 7)) ? WHITE : 21;
  });
}

export function loadArt(): void {
  COLORS.forEach((rgb, index) => setColor(index, rgb));
  const head = [
    "................", ".....33333......", "....3333333.....", "....hh555.......", "....h5515.......", "....h55555......",
    ".....5555.......", "....aaaaa.......", "...aa5aa5a......", "...55aaaa5......", "....aaaaaa......",
  ];
  loadImage(WALK, [...head, "....aa..aa......", "...aa...aa......", "...hh....hh.....", "...hhh...hhh....", "................"]);
  loadImage(WALK + 1, [...head, ".....aaaa.......", ".....aaa........", "......aa........", ".....hhh........", "................"]);
  loadImage(JUMP, [...head, "...aaa..aaa.....", "..hh......hh....", "..h........h....", "................", "................"]);
  loadImage(COIN, ["..5555..", ".552255.", "55255545", "55255545", "55255545", "55255545", ".554455.", "..5555.."]);
  loadImage(BIRD, ["1......1", "11....11", ".11..11.", "..1111..", "...11..."]);
  loadImage(BIRD + 1, ["........", "...11...", "..1111..", ".11..11.", "11....11"]);
  loadImage(CAR, [
    "......333333333333......", ".....33bbbbbbbbbb33.....", "....33bbccbbbbbbbb33....", "...333bbbbbbbbbbbb333...",
    "..33333333333333333333..", ".3333333333333333333333.", ".3553333333333333335533.", ".3553333222222233335533.",
    ".3333333222222233333333.", ".ffffffffffffffffffffff.", ".1111..............1111.", ".1111..............1111.",
  ]);
  const ship = [
    ".......22.......", ".......22.......", "......2bb2......", "......2bb2......", "......2222......", ".....d2222d.....",
    "...dd222222dd...", ".dd2222222222dd.", "d22222233222222d", "3322222332222233", "......2222......", "......2222......",
    ".....d2222d.....", "....33222233....", ".......22.......", "................",
  ];
  loadImage(PLANE, ship.map((row) => row.replace(/2/g, "5").replace(/d/g, "4")));
  loadImage(SHADOW, ship.map((row) => row.replace(/[^.]/g, "f")));
  const round = (rim: number) => Array.from({ length: 256 }, (_, i) => {
    const [x, y] = [(i % 16) - 7.5, Math.floor(i / 16) - 7.5];
    const distance = Math.hypot(x, y);
    if (distance > 7.6) return 0;
    return distance > 6 ? rim : Math.hypot(x + 2, y + 2) < 2.5 ? 6 : GREEN;
  });
  loadPixels(TREE_TOP, 16, 16, round(18));
  loadImage(TREE, [
    ".......77.......", "......7667......", ".....776677.....", "....77667777....", "....7777777i....", "...776777777i...",
    "..77667777777i..", "..7777777777ii..", ".776777777777ii.", ".7777777777iiii.", "..iiiiiiiiiiii..", ".......hh.......",
    ".......hk.......", ".......hk.......", ".......hk.......", "......hhkk......",
  ]);
}
