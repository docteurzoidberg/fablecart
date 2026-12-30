import { WINDOW, clear, drawTo, playSound, rect, setColor, text, type Note } from "cart-sdk";
import { HEIGHT, letterColors, name } from "./logo.ts";

const LINES: readonly (readonly [string, Note, number])[] = [
  ["PROCESSOR", "D5", 40],
  ["PICTURE", "A5", 41],
  ["SOUND", "G5", 42],
  ["CARTRIDGE", "D6", 43],
];
const FIRST = 12;
const EVERY = 10;
const READY = FIRST + LINES.length * EVERY + 8;
const TOP = 92;
export const length = 150;

/** The checks of an old computer, where each answer is a note of the tune. */
export function check(t: number): void {
  if (t === 0) {
    setColor(1, 0x07100d);
    setColor(2, 0x8dffb4);
    setColor(3, 0x4b9a70);
    setColor(4, 0xffffff);
    [0x47e08a, 0xffd34d, 0xff6b5e, 0x5aa9ff].forEach((rgb, i) => setColor(40 + i, rgb));
    letterColors(0xf4fff8, 0x47e08a, 0xffffff, 0x123324);
  }
  LINES.forEach(([, note], i) => {
    if (t === FIRST + i * EVERY) playSound("check", { note });
  });
  if (t === READY) {
    for (const note of ["D5", "F#5", "A5", "D6"] as const) playSound("ready", { note });
    playSound("floor", { note: "D3" });
    playSound("floor", { note: "A3", volume: 60 });
  }
  drawTo(0);
  clear(1);
  drawTo(WINDOW);
  clear(0);
  if (t < READY) {
    text("FABLECART BIOS 0.1", 16, 16, 2, { zoom: 2 });
    text(`MEMORY ${String(Math.min(16384, Math.floor((t / (READY - 8)) * 16384))).padStart(5, "0")} KB`, 16, 40, 3, { zoom: 2 });
    LINES.forEach(([label, , color], i) => {
      const since = t - FIRST - i * EVERY;
      if (since < 0) return;
      const y = 72 + i * 22;
      text(label, 40, y, 2, { zoom: 2 });
      for (let x = 40 + label.length * 8 + 6; x < 236; x += 8) rect(x, y + 8, 2, 2, 3);
      text("OK", 244, y, since < 3 ? 4 : color, { zoom: 2 });
      rect(16, y - 2, 14, 14, since < 3 ? 4 : color);
    });
    if (Math.floor(t / 6) % 2 === 0) rect(16, 72 + LINES.length * 22, 8, 10, 2);
    return;
  }
  // The four lights leave their lines and become a bar under the name, which a line of light uncovers.
  const since = t - READY;
  const go = Math.min(1, since / 14);
  const ease = 1 - (1 - go) ** 3;
  LINES.forEach(([, , color], i) => {
    const x = 16 + (letterBar(i) - 16) * ease;
    const y = 70 + i * 22 + (TOP + HEIGHT + 14 - 70 - i * 22) * ease;
    rect(Math.round(x), Math.round(y), Math.round(14 + 35 * ease), Math.round(14 - 8 * ease), color);
  });
  const shown = Math.min(HEIGHT + 2, since * 3);
  name(TOP);
  if (shown < HEIGHT + 2) {
    rect(40, TOP + shown, 240, HEIGHT + 4 - shown, 1);
    rect(40, TOP + shown, 240, 2, 4);
  }
  if (since > 24) text("16384 KB OK", 138, TOP + HEIGHT + 34, 3);
}

function letterBar(index: number): number {
  return 56 + index * 53;
}
