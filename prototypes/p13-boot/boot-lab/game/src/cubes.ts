import { WINDOW, clear, drawTo, loadPixels, playSound, rect, setColor, sprite, text } from "cart-sdk";
import { letterColors, name } from "./logo.ts";

export const SIDE = 3;
const HIT = 66;
export const IMAGE = 20;
/** Half the width of a cube, and half the height of its top. */
export const W = 12;
export const H = 6;
export const TALL = 13;
export const length = 200;

/** Three colors of the faces for each kind of cube. */
const KINDS = [[0x9a8cff, 0x5a48d8, 0x3a2aa0], [0xff8fa3, 0xe04868, 0x9c2348], [0xffe08a, 0xf0a53c, 0xb06a1c], [0x8ff0e0, 0x35b8b0, 0x1b7280]] as const;

export function loadCubes(): void {
  KINDS.forEach((_, kind) => {
    const pixels: number[] = [];
    const [top, left, right] = [30 + kind * 3, 31 + kind * 3, 32 + kind * 3];
    for (let y = 0; y < H * 2 + TALL; y++) {
      for (let x = 0; x < W * 2; x++) {
        const away = Math.abs(x + 0.5 - W) / 2;
        const inside = y + 0.5 >= away && y + 0.5 <= H * 2 + TALL - away;
        pixels.push(!inside ? 0 : y + 0.5 < H * 2 - away ? top : x < W ? left : right);
      }
    }
    loadPixels(IMAGE + kind, W * 2, H * 2 + TALL, pixels);
  });
}

/** Cubes come from the dark and make one. */
export function cubes(t: number): void {
  if (t === 0) {
    setColor(1, 0x05040c);
    setColor(2, 0xffffff);
    setColor(4, 0x6f68a8);
    KINDS.forEach((faces, kind) => faces.forEach((rgb, face) => setColor(30 + kind * 3 + face, rgb)));
    for (const [note, pan] of [["C2", -30], ["G2", 30], ["C3", 0]] as const) playSound("swell", { note, pan });
    playSound("rise");
  }
  if (t === HIT) {
    playSound("impact");
    playSound("burst");
    for (const [note, pan] of [["C3", 0], ["G3", -40], ["E4", 40], ["B4", -60], ["D5", 60]] as const) playSound("chord", { note, pan });
  }
  (["G6", "D7", "B6", "E7", "G7"] as const).forEach((note, i) => {
    if (t === HIT + 8 + i * 6) playSound("shine", { note, pan: i % 2 ? 60 : -60 });
  });

  const since = t - HIT;
  setColor(1, since < 0 ? 0x05040c : since < 4 ? 0xb8b0ff : [0x5a50a0, 0x3c3478, 0x2a2458, 0x1c1840][Math.min(3, (since - 4) >> 1)]!);
  letterColors(0xffffff, 0x9a8cff, 0xffffff, 0x0a0818, 0x1c1840, 1 - since / 24);
  drawTo(0);
  clear(1);
  drawTo(WINDOW);
  clear(0);
  // From the back to the front, and from the bottom to the top.
  for (let z = 0; z < SIDE; z++) {
    for (let y = 0; y < SIDE; y++) {
      for (let x = 0; x < SIDE; x++) {
        const index = z * 9 + y * 3 + x;
        const arrive = 24 + index * 1.5;
        const part = Math.min(1, Math.max(0, t / arrive));
        const left = (1 - part) ** 2;
        const angle = index * 2.4 + left * 5;
        const px = 160 + (x - y) * W + Math.cos(angle) * left * 260;
        const jump = since >= 0 && since < 16 ? Math.sin((since / 16) * Math.PI) * 10 : 0;
        const py = 74 + (x + y) * H - z * TALL + Math.sin(angle) * left * 200 - jump * (z - 1) * 0.6;
        sprite(IMAGE + ((x + y + z) % KINDS.length), px, py, { origin: "center", zoom: 1 + left * 1.6 });
      }
    }
  }
  if (since < 0) return;
  // A ring of light runs along the ground.
  if (since < 20) {
    const wide = since * 12;
    rect(160 - wide, 128, wide * 2, Math.max(1, 6 - (since >> 2)), 2);
  }
  if (since > 6) name(150);
  if (since > 40) text("BIOS 0.1   16384 KB OK", 116, 190, 4);
}
