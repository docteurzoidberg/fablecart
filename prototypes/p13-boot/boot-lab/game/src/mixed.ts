import { WINDOW, clear, drawTo, playSound, rect, setColor, sprite, text, type Note } from "cart-sdk";
import { H, IMAGE, SIDE, TALL, W } from "./cubes.ts";
import { HEIGHT, letterColors, name } from "./logo.ts";

/** One color for each check, then for its cubes and its light under the name: top, left and right faces. */
const FACES = [[0x7dffb4, 0x2fc474, 0x1c7f4e], [0xffe88f, 0xf2b535, 0xae741a], [0xff9d92, 0xe8503f, 0x9e2c2a], [0x9ccbff, 0x3f86e8, 0x27509c]] as const;
const LINES: readonly (readonly [string, Note | undefined])[] = [["PROCESSOR", "D5"], ["PICTURE", "A5"], ["SOUND", "G5"], ["CARTRIDGE", undefined]];
const FIRST = 8;
const EVERY = 9;
/** The checks leave, their cubes come together, and the console answers. */
const GO = FIRST + 3 * EVERY + 7;
const HIT = GO + 28;
const LINE_Y = 72;
const LINE = 22;
const CUBE_Y = 74;
const NAME_Y = 150;
export const length = 200;

/** The checks play a tune without its end; their lights become cubes; the last one clicks into place with the last note. */
export function mixed(t: number): void {
  if (t === 0) {
    setColor(1, 0x07080f);
    setColor(2, 0xe8f0ff);
    setColor(3, 0x5a6484);
    setColor(4, 0xffffff);
    FACES.forEach((faces, kind) => faces.forEach((rgb, face) => setColor(30 + kind * 3 + face, rgb)));
    for (const [note, pan] of [["D2", -30], ["A2", 30], ["D3", 0]] as const) playSound("hum", { note, pan });
  }
  LINES.forEach(([, note], i) => {
    if (note && t === FIRST + i * EVERY) playSound("check", { note });
  });
  if (t === GO) playSound("rise", { volume: 60 });
  if (t === HIT) {
    for (const sound of ["click", "clack", "thump", "impact"]) playSound(sound, sound === "impact" ? { note: "D3", volume: 55 } : { volume: 80 });
    playSound("answer", { note: "D6" });
    for (const [note, pan] of [["D3", 0], ["A3", -40], ["F#4", 40], ["A4", -60], ["E5", 60]] as const) playSound("wide", { note, pan });
  }
  (["A6", "D7", "F#7"] as const).forEach((note, i) => {
    if (t === HIT + 10 + i * 6) playSound("shine", { note, pan: i % 2 ? 60 : -60 });
  });

  const since = t - HIT;
  const back = [0x5868a0, 0x3a4678, 0x272f58, 0x181d3c][Math.min(3, Math.max(0, since - 3) >> 1)]!;
  setColor(1, since < 0 ? 0x07080f : since < 3 ? 0xa9b8ec : back);
  letterColors(0xffffff, 0xa9bcff, 0xffffff, 0x070914, 0x181d3c, 1 - (since - 2) / 14);
  drawTo(0);
  clear(1);
  drawTo(WINDOW);
  clear(0);
  if (t < GO) return checks(t);
  pile(t);
  if (since < 0) return;
  if (since < 18) {
    const wide = since * 13;
    rect(160 - wide, 128, wide * 2, Math.max(1, 6 - (since >> 2)), 4);
  }
  if (since > 2) name(NAME_Y);
  const bar = Math.min(1, Math.max(0, (since - 8) / 12));
  FACES.forEach((_, kind) => rect(56 + kind * 53, NAME_Y + HEIGHT + 12, Math.round(49 * bar), 5, 31 + kind * 3));
  if (since > 34) text("BIOS 0.1   16384 KB OK", 116, NAME_Y + HEIGHT + 28, 3);
}

function checks(t: number): void {
  text("FABLECART BIOS 0.1", 16, 16, 2, { zoom: 2 });
  text(`MEMORY ${String(Math.min(16384, Math.floor((t / (GO - 6)) * 16384))).padStart(5, "0")} KB`, 16, 40, 3, { zoom: 2 });
  LINES.forEach(([label, note], i) => {
    const since = t - FIRST - i * EVERY;
    if (since < 0) return;
    const y = LINE_Y + i * LINE;
    const color = since < 3 ? 4 : 31 + i * 3;
    text(label, 40, y, 2, { zoom: 2 });
    for (let x = 40 + label.length * 8 + 6; x < 236; x += 8) rect(x, y + 8, 2, 2, 3);
    // The cartridge has no answer yet.
    if (note) text("OK", 244, y, color, { zoom: 2 });
    rect(16, y - 2, 14, 14, color);
  });
}

/** The cubes leave the light of their check, go around, and make one. */
function pile(t: number): void {
  const since = t - HIT;
  const jump = since >= 0 && since < 14 ? Math.sin((since / 14) * Math.PI) * 9 : 0;
  for (let z = 0; z < SIDE; z++) {
    for (let y = 0; y < SIDE; y++) {
      for (let x = 0; x < SIDE; x++) {
        const index = z * 9 + y * 3 + x;
        const last = index === SIDE ** 3 - 1;
        const kind = last ? 3 : (x + y + z) % 4;
        // The last cube falls from above, alone: it is the cartridge.
        const start = GO + (last ? 18 : index * 0.45);
        const part = Math.min(1, Math.max(0, (t - start) / (last ? HIT - start : 15)));
        const ease = last ? part * part : 1 - (1 - part) ** 2;
        const [toX, toY] = [160 + (x - y) * W, CUBE_Y + (x + y) * H - z * TALL - jump * (z - 1) * 0.6];
        const [fromX, fromY] = last ? [toX, -40] : [23, LINE_Y + 5 + kind * LINE];
        const around = last || part === 1 ? 0 : Math.sin(ease * Math.PI) * (40 + (index % 5) * 16) * (index % 2 ? 1 : -1);
        sprite(IMAGE + kind, fromX + (toX - fromX) * ease, fromY + (toY - fromY) * ease + around, { origin: "center", zoom: last ? 1 : 0.6 + 0.4 * ease });
      }
    }
  }
}
