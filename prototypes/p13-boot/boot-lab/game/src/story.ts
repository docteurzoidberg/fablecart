import { WINDOW, clear, drawTo, playSound, rect, setColor, text, type Note } from "cart-sdk";
import { HEIGHT, letter, letterColors, letterX, NAME } from "./logo.ts";

const OPEN = 20;
const EVERY = 6;
const FLIGHT = 18;
const LAST = OPEN + (NAME.length - 1) * EVERY + FLIGHT;
const END = LAST + 12;
const NAME_Y = 70;
const BOOK_Y = 196;
const NOTES: readonly Note[] = ["C5", "D5", "E5", "G5", "A5", "C6", "D6", "E6", "G6"];
const SPARKS = [6, 7, 8, 9];
export const length = 190;

/** A book opens, and the name flies out of it: one letter, one note. */
export function story(t: number): void {
  if (t === 0) {
    setColor(1, 0x10142e);
    setColor(2, 0x1d2450);
    setColor(3, 0xfff3d6); // pages
    setColor(4, 0xd9c49a);
    setColor(5, 0x8c3b3b); // cover
    [0xffd86b, 0xff8f6b, 0x8fe0ff, 0xc79bff].forEach((rgb, i) => setColor(6 + i, rgb));
    setColor(10, 0xffffff);
    setColor(11, 0x7d86c0);
    letterColors(0xfff6d8, 0xffb84d, 0xffffff, 0x060814);
    playSound("page");
  }
  NOTES.forEach((note, i) => {
    if (t !== OPEN + i * EVERY + FLIGHT) return;
    const pan = -60 + i * 15;
    playSound("harp", { note, pan });
    playSound("string", { note: NOTES[Math.min(8, i + 2)]!, pan, volume: 60 });
  });
  if (t === END) {
    playSound("bell", { note: "C7", volume: 60 });
    playSound("bell", { note: "C5" });
    playSound("bell", { note: "G5", volume: 70 });
    playSound("bell", { note: "C4", volume: 80 });
    playSound("string", { note: "E7" });
  }
  drawTo(0);
  clear(1);
  for (let i = 0; i < 46; i++) {
    const [x, y] = [(i * 97 + 31) % 320, (i * 53 + 17) % 170];
    const light = (t + i * 11) % 60 < 8;
    rect(x, y, light ? 2 : 1, light ? 2 : 1, light || i % 5 === 0 ? 11 : 2);
  }
  drawTo(WINDOW);
  clear(0);
  book(Math.min(1, t / OPEN));
  for (let i = 0; i < NAME.length; i++) {
    const age = t - OPEN - i * EVERY;
    if (age < 0) continue;
    const part = Math.min(1, age / FLIGHT);
    const [x, y] = path(i, part);
    if (part < 1) {
      for (let s = 0; s < 7; s++) {
        const [sx, sy] = path(i, Math.max(0, part - s * 0.06));
        const size = Math.max(1, 5 - s);
        rect(Math.round(sx + 10), Math.round(sy + 12), size, size, s === 0 ? 10 : SPARKS[(i + s) % 4]!);
      }
      continue;
    }
    // Each letter lands with a small jump, and all of them jump together at the end.
    const landed = t - OPEN - i * EVERY - FLIGHT;
    const jump = landed < 10 ? Math.sin((landed / 10) * Math.PI) * 5 : 0;
    letter(i, x, Math.round(y - jump));
    if (landed < 8) {
      for (const [dx, dy] of [[-1, -1], [1, -1], [-1, 1], [1, 1]] as const) {
        rect(Math.round(x + 10 + dx * (8 + landed * 2)), Math.round(y + 12 + dy * (8 + landed * 2)), 2, 2, SPARKS[i % 4]!);
      }
    }
  }
  if (t >= END) {
    const wide = Math.min(207, (t - END) * 18);
    rect(letterX(0) + Math.floor((205 - wide) / 2), NAME_Y + HEIGHT + 8, wide, 2, 6);
  }
  if (t > END + 16) text("BIOS 0.1   16384 KB OK", 116, NAME_Y + HEIGHT + 18, 11);
}

/** From the middle of the book to the place of the letter, by the side. */
function path(index: number, part: number): readonly [number, number] {
  const ease = 1 - (1 - part) ** 2;
  const side = index % 2 ? 1 : -1;
  return [150 + (letterX(index) - 150) * ease + Math.sin(ease * Math.PI) * 26 * side, BOOK_Y - 20 + (NAME_Y - BOOK_Y + 20) * ease];
}

function book(open: number): void {
  const half = Math.round(12 + 62 * open);
  rect(160 - half - 4, BOOK_Y + 4, half * 2 + 8, 26, 5);
  for (const side of [-1, 1]) {
    for (let x = 0; x < half; x += 2) {
      // The pages bend towards the middle.
      const bend = Math.round(Math.sin((x / half) * Math.PI) * 7 * open);
      rect(side < 0 ? 158 - x : 160 + x, BOOK_Y - bend, 2, 26, x < 4 ? 4 : 3);
      if (x > 10 && x < half - 8) for (let line = 0; line < 3; line++) rect(side < 0 ? 158 - x : 160 + x, BOOK_Y - bend + 6 + line * 6, 2, 1, 4);
    }
  }
}
