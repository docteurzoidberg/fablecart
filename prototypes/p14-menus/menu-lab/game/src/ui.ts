/** The pieces of every screen, with the style of the skill console-style. */
import { WINDOW, button, buttonPressed, clear, color, drawTo, image, mouse, rect, sprite, text } from "cart-sdk";
import type { Button } from "cart-sdk";
import { type Game, type Plastic, type State, accept, focus, model, select } from "./model.ts";

const ALL = ["ink", "night", "slate", "mist", "white", "yellow", "red", "green", "blue", "orange", "purple"] as const;
export type Name = (typeof ALL)[number];
export const C = {} as Record<Name, number>;
const SHADE = {} as Record<Plastic, { light: number; mid: number; dark: number }>;

export function loadStyle(): void {
  for (const name of ALL) C[name] = color(name);
  for (const name of ["red", "green", "blue", "orange", "purple", "slate"] as const)
    SHADE[name] = { light: color(`${name}light`), mid: color(name), dark: color(`${name}dark`) };
}

export const wide = (message: string, zoom = 2): number => message.length * 4 * zoom - zoom;
export const middle = (message: string, x: number, zoom = 2): number => Math.round(x - wide(message, zoom) / 2);

/** Fast, then slow: 0 to 1 in some frames after the last change. */
export function eased(frames = 8): number {
  const part = Math.min(1, (model.now - model.changed) / frames);
  return 1 - (1 - part) ** 3;
}

/** A box with its corners cut by 2 pixels. */
export function box(x: number, y: number, width: number, height: number, fill: number, border = fill): void {
  rect(x + 2, y, width - 4, height, border);
  rect(x, y + 2, width, height - 4, border);
  rect(x + 1, y + 1, width - 2, height - 2, border);
  if (fill === border) return;
  rect(x + 2, y + 1, width - 4, height - 2, fill);
  rect(x + 1, y + 2, width - 2, height - 4, fill);
}

/** A frame around a picture, outside of it. */
export function frame(x: number, y: number, width: number, height: number, tint: number, thick = 2): void {
  rect(x - thick, y - thick, width + 2 * thick, thick, tint);
  rect(x - thick, y + height, width + 2 * thick, thick, tint);
  rect(x - thick, y, thick, height, tint);
  rect(x + width, y, thick, height, tint);
}

export type Size = "l" | "c" | "m" | "s";
export const SIZES: Record<Size, readonly [number, number]> = { l: [160, 120], c: [128, 96], m: [96, 72], s: [56, 42] };

export function picture(name: string, size: Size, x: number, y: number): void {
  const [width, height] = SIZES[size];
  if (x <= -width || x >= 320) return;
  // Behind the window, through a hole: a text can then go over the picture.
  rect(x, y, width, height, 0);
  sprite(image(`pictures.${name}-${size}`), x, y);
}

/** The cover of a game. Without one, its name on the color of its cartridge. */
export function cover(game: Game, size: Size, x: number, y: number): void {
  if (game.key) return picture(game.key, size, x, y);
  const [width, height] = SIZES[size];
  const { mid, dark, light } = SHADE[game.plastic];
  rect(x, y, width, height, mid);
  rect(x, y, width, 2, light);
  rect(x, y + height - 2, width, 2, dark);
  const zoom = size === "s" ? 1 : 2;
  game.title.split(" ").forEach((word, i, words) => text(word, middle(word, x + width / 2, zoom), y + height / 2 - words.length * 3.5 * zoom + i * 7 * zoom, C.white, { zoom }));
}

/** The cartridge of the icon, around the cover of a game. */
export function cartridge(game: Game, size: Size, x: number, y: number): void {
  const [width, height] = SIZES[size];
  const [w, h] = cartSize(size);
  const { mid, dark, light } = SHADE[game.plastic];
  rect(x + 4, y, w - 8, h, C.ink);
  rect(x, y + 4, w, h - 4, C.ink);
  rect(x + 6, y + 2, w - 12, h - 4, mid);
  rect(x + 2, y + 6, w - 4, h - 8, mid);
  rect(x + 6, y + 2, w - 12, 2, light);
  rect(x + 2, y + 6, 2, h - 8, light);
  rect(x + w - 4, y + 6, 2, h - 8, dark);
  rect(x + 2, y + h - 4, w - 4, 2, dark);
  for (const line of [7, 11]) rect(x + Math.round(w * 0.3), y + line, Math.round(w * 0.4), 2, dark);
  rect(x + 6, y + 16, width + 4, height + 4, C.ink);
  cover(game, size, x + 8, y + 18);
}
export const cartSize = (size: Size): readonly [number, number] => [SIZES[size][0] + 16, SIZES[size][1] + 26];

/** The four lights of the start, always in the same order. */
export function lights(x: number, y: number, size = 6, gap = 4): void {
  [C.green, C.yellow, C.red, C.blue].forEach((tint, i) => rect(x + i * (size + gap), y, size, size, tint));
}

export function glyph(id: string, x: number, y: number, colors: "ink" | "white" | "yellow" | "slate" | "red", zoom = 1): void {
  sprite(`glyph.${id}`, x, y, { priority: WINDOW, colors, zoom, origin: "topleft" });
}

const BADGE: Record<string, Name> = { A: "red", B: "yellow", X: "blue", Y: "green" };
export const LAYOUTS = ["SHELF", "LIST", "TILES"] as const;

/** The last line: the buttons that do something here. On the right, what belongs to this workshop. */
export function footer(hints: readonly (readonly [string, string])[], layout: number): void {
  rect(0, 226, 320, 14, C.ink);
  let x = 8;
  for (const [name, label] of hints) {
    const width = wide(name, 1) + 6;
    box(x, 228, width, 10, BADGE[name] ? C[BADGE[name]!] : C.slate);
    text(name, x + 3, 231, BADGE[name] ? C.ink : C.white);
    x += width + 4;
    text(label, x, 231, C.mist);
    x += wide(label, 1) + 10;
  }
  const tag = `MOCKUP ${layout + 1}/3 ${LAYOUTS[layout]}  E R: CHANGE`;
  text(tag, 312 - wide(tag, 1), 231, C.mist);
}

export function header(title: string, detail = ""): void {
  text(title, 8, 8, C.white, { zoom: 2 });
  if (detail) text(detail, 312 - wide(detail, 1), 12, C.mist);
}

let last = { x: -1, y: -1 };
let point = { x: -1, y: -1, moved: false, click: false };
/** Once per frame, before the screens. */
export function readMouse(): void {
  const { x, y } = mouse();
  point = { x, y, moved: x !== last.x || y !== last.y, click: buttonPressed("click") };
  last = { x, y };
}
export const over = (x: number, y: number, width: number, height: number): boolean => point.x >= x && point.x < x + width && point.y >= y && point.y < y + height;

/** A place that the mouse selects by pointing at it, and accepts with a click. */
export function zone(index: number, x: number, y: number, width: number, height: number, act: () => void = accept): void {
  if (!over(x, y, width, height)) return;
  if (point.moved) select(index);
  if (!point.click) return;
  // One click acts once, even when the next screen has something at the same place.
  point.click = false;
  select(index, true);
  act();
}
export const clicked = (): boolean => point.click;
export function takeClick(): void {
  point.click = false;
}

/** A button of the cross, again and again while it is held. */
const held: Partial<Record<Button, number>> = {};
export function repeated(name: Button): boolean {
  if (!button(name)) {
    held[name] = 0;
    return false;
  }
  const since = (held[name] = (held[name] ?? 0) + 1);
  return buttonPressed(name) || (since > 22 && since % 6 === 0);
}

/** A line of a list: a yellow bar when it is selected. */
export function line(index: number, label: string, x: number, y: number, width: number, act?: () => void): void {
  zone(index, x, y, width, 18, act);
  const chosen = focus() === index;
  if (chosen) box(x, y, width, 18, C.yellow);
  text(label, x + 8, y + 5, chosen ? C.ink : C.white, { zoom: 2 });
}

/** The same with its label in the middle, for a row. */
export function tab(index: number, label: string, x: number, y: number, width: number, chosen = focus() === index, act?: () => void): void {
  zone(index, x, y, width, 18, act);
  if (chosen) box(x, y, width, 18, C.yellow);
  text(label, middle(label, x + width / 2), y + 5, chosen ? C.ink : C.white, { zoom: 2 });
}

/** A saved state: its picture, or an empty frame. */
export function state(one: State, size: Size, x: number, y: number): void {
  const [width, height] = SIZES[size];
  if (one.picture) picture(one.picture, size, x, y);
  else {
    rect(x, y, width, height, C.ink);
    text("FREE", middle("FREE", x + width / 2, 1), y + height / 2 - 2, C.mist);
  }
  if (!one.old) return;
  rect(x, y + height - 9, width, 9, C.red);
  const label = size === "s" ? "OLD GAME" : "OLDER VERSION";
  text(label, middle(label, x + width / 2, 1), y + height - 7, C.ink);
}

export function toast(): void {
  if (model.now >= model.toastEnd) return;
  const width = wide(model.toast, 1) + 20;
  const x = Math.round(160 - width / 2);
  drawTo(WINDOW);
  // At the top, where no menu has its buttons.
  box(x, 5, width, 15, C.white, C.ink);
  text(model.toast, x + 10, 10, C.ink);
}

export function empty(): void {
  drawTo(0);
  clear(C.ink);
  drawTo(WINDOW);
  clear(0);
}

/** The stopped game, behind its menu or alone. */
export function gamePicture(game: Game, dark: boolean): void {
  drawTo(0);
  clear(C.ink);
  drawTo(WINDOW);
  clear(0);
  if (!game.key) return;
  for (const half of [0, 1]) sprite(image(`pictures.${game.key}-${dark ? "dark" : "play"}${half}`), half * 160, 0, { priority: 0 });
}
