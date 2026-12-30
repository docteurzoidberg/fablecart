import { loadPixels, setColor, sprite } from "cart-sdk";

/** Letters of the name, 7 by 8 blocks. */
const LETTERS: Record<string, readonly string[]> = {
  F: ["#######", "#######", "##.....", "#####..", "#####..", "##.....", "##.....", "##....."],
  A: [".#####.", "#######", "##...##", "##...##", "#######", "#######", "##...##", "##...##"],
  B: ["######.", "#######", "##...##", "######.", "######.", "##...##", "#######", "######."],
  L: ["##.....", "##.....", "##.....", "##.....", "##.....", "##.....", "#######", "#######"],
  E: ["#######", "#######", "##.....", "#####..", "#####..", "##.....", "#######", "#######"],
  C: [".######", "#######", "##.....", "##.....", "##.....", "##.....", "#######", ".######"],
  R: ["######.", "#######", "##...##", "##...##", "######.", "##.##..", "##..##.", "##...##"],
  T: ["#######", "#######", "..###..", "..###..", "..###..", "..###..", "..###..", "..###.."],
};
export const NAME = "FABLECART";
const BLOCK = 3;
/** Pixels between two letters, and size of one. */
export const STEP = 23;
export const HEIGHT = 8 * BLOCK;
const LEFT = Math.floor((320 - (NAME.length * STEP - 2)) / 2);

/** Colors 16 to 23 go down the letter, 24 is its light edge and 25 its shadow. */
const RAMP = 16;
const EDGE = 24;
const SHADOW = 25;

export function loadLetters(): void {
  [...NAME].forEach((letter, index) => {
    const rows = LETTERS[letter]!;
    const full = (x: number, y: number) => rows[Math.floor(y / BLOCK)]?.[Math.floor(x / BLOCK)] === "#" && x >= 0 && y >= 0;
    const width = 7 * BLOCK + 2;
    const height = HEIGHT + 2;
    const pixels: number[] = [];
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        if (full(x, y)) pixels.push(!full(x, y - 1) || !full(x - 1, y) ? EDGE : RAMP + Math.floor(y / BLOCK));
        else pixels.push(full(x - 2, y - 2) || full(x - 1, y - 1) ? SHADOW : 0);
      }
    }
    loadPixels(index, width, height, pixels);
  });
}

export function letterX(index: number): number {
  return LEFT + index * STEP;
}

export function letter(index: number, x: number, y: number, zoom = 1): void {
  sprite(index, x, y, { zoom, origin: "topleft" });
}

export function name(y: number, letters = NAME.length): void {
  for (let i = 0; i < letters; i++) letter(i, letterX(i), y);
}

/** A mix of two colors, a part of 0 being the first. */
export function mix(from: number, to: number, part: number): number {
  const p = Math.max(0, Math.min(1, part));
  const channel = (shift: number) => Math.round(((from >> shift) & 255) * (1 - p) + ((to >> shift) & 255) * p) << shift;
  return channel(16) | channel(8) | channel(0);
}

/** Colors of the letters, seen through `part` of a color behind them. */
export function letterColors(top: number, bottom: number, edge: number, shadow: number, behind = 0, part = 0): void {
  for (let i = 0; i < 8; i++) setColor(RAMP + i, mix(mix(top, bottom, i / 7), behind, part));
  setColor(EDGE, mix(edge, behind, part));
  setColor(SHADOW, mix(shadow, behind, part));
}
