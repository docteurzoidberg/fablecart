import { WINDOW, clear, drawTo, playSound, rect, setColor, text } from "cart-sdk";
import { letter, letterColors, letterX, NAME } from "./logo.ts";

const HIT = 24;
const PIP = 42;
const DING = 48;
const DOCKED = 132;
const NAME_Y = 60;
export const length = 160;

/** The cartridge goes into the console, which answers. */
export function insert(t: number): void {
  if (t === 0) {
    setColor(1, 0x1a1636);
    setColor(2, 0x2a2454);
    setColor(3, 0xe9e4d8); // shell of the console
    setColor(4, 0xb9b1a3);
    setColor(5, 0x857c72);
    setColor(6, 0x120f26); // slot
    setColor(7, 0x4b4f63); // cartridge
    setColor(8, 0x6b7188);
    setColor(9, 0x34374a);
    setColor(10, 0xff6b5e);
    setColor(11, 0xffd34d);
    setColor(12, 0x541f2c); // light, off
    setColor(13, 0xffffff);
    letterColors(0xffe89a, 0xff7a5e, 0xfff8dc, 0x0d0a20);
    playSound("fall");
  }
  if (t === HIT) {
    playSound("click");
    playSound("clack");
    playSound("thump");
  }
  if (t === PIP) playSound("pip", { note: "E5" });
  if (t === DING) {
    playSound("ding", { note: "B6" });
    playSound("ding", { note: "E6", volume: 45 });
    playSound("glint", { note: "B7" });
  }
  setColor(12, t < PIP ? 0x541f2c : t < DING ? 0xff9a3d : 0x5dff9b);

  const since = t - HIT;
  const shake = since >= 0 && since < 10 ? Math.round(Math.cos(since * 2.4) * (10 - since) * 0.5) : 0;
  drawTo(0);
  clear(1);
  // Rays behind the name once the console is awake.
  if (t >= DING) {
    const wide = Math.min(150, (t - DING) * 12);
    for (let i = 0; i < 5; i++) rect(160 - wide + i * 8, NAME_Y - 8 + i * 9, (wide - i * 8) * 2, 5, 2);
  }
  drawTo(WINDOW);
  clear(0);
  const fall = Math.min(1, t / HIT);
  cartridge(112, Math.round(-90 + (DOCKED + 90) * fall * fall) + shake);
  shell(shake);
  if (since >= 0 && since < 12) {
    for (const side of [-1, 1]) {
      for (let i = 0; i < 4; i++) rect(160 + side * (54 + since * (3 + i)), 176 - since * i + ((since * since) >> 4), 3, 3, i % 2 ? 11 : 13);
    }
  }
  // The letters jump out of the slot, one after the other.
  for (let i = 0; i < NAME.length; i++) {
    const age = t - PIP - i * 1.5;
    if (age < 0) continue;
    const part = Math.min(1, age / 14);
    const back = 1 + 2.2 * (part - 1) ** 3 + 1.2 * (part - 1) ** 2;
    const x = 150 + (letterX(i) - 150) * part;
    letter(i, Math.round(x), Math.round(150 + (NAME_Y - 150) * back), Math.max(0.2, part));
  }
  if (t > DING + 14) text("BIOS 0.1   16384 KB   CARTRIDGE OK", 92, 230, 5);
}

function cartridge(x: number, y: number): void {
  rect(x, y, 96, 80, 7);
  rect(x, y, 96, 3, 8);
  rect(x, y, 3, 80, 8);
  rect(x + 93, y, 3, 80, 9);
  for (let i = 0; i < 4; i++) rect(x + 8, y + 7 + i * 4, 80, 2, 9);
  rect(x + 12, y + 26, 72, 40, 11);
  rect(x + 12, y + 44, 72, 22, 10);
  rect(x + 40, y + 32, 16, 28, 13);
  rect(x + 46, y + 38, 10, 5, 10);
  rect(x + 46, y + 48, 10, 12, 10);
}

function shell(shake: number): void {
  const y = 182 + shake;
  rect(40, y, 240, 58, 3);
  rect(40, y, 240, 3, 13);
  rect(40, y + 42, 240, 16, 4);
  rect(104, y - 4, 112, 12, 4);
  rect(108, y, 104, 5, 6);
  for (let i = 0; i < 6; i++) rect(56 + i * 7, y + 18, 3, 16, 5);
  rect(244, y + 20, 18, 8, 12);
}
