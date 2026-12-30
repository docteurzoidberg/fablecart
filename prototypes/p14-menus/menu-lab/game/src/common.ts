/** Screens that are the same in the three layouts. */
import { rect, text } from "cart-sdk";
import { OPTIONS, change, focus, game, inGame, model } from "./model.ts";
import { C, box, empty, footer, gamePicture, glyph, header, middle, tab, wide, zone } from "./ui.ts";

function behind(): void {
  if (inGame()) gamePicture(game(), true);
  else empty();
}

export function options(layout: number): void {
  behind();
  if (inGame()) box(0, 0, 320, 226, C.night, C.slate);
  header("OPTIONS");
  OPTIONS.forEach((option, i) => {
    const y = 34 + i * 24;
    const chosen = focus() === i;
    zone(i, 8, y, 304, 18, () => change(1));
    if (chosen) box(8, y, 304, 18, C.yellow);
    const tint = chosen ? C.ink : C.white;
    text(option.label, 16, y + 5, tint, { zoom: 2 });
    if (option.values.length > 5) {
      for (let k = 1; k < option.values.length; k++) rect(214 + k * 8, y + 4, 6, 10, k <= option.value ? tint : chosen ? C.orange : C.slate);
      return;
    }
    const value = option.values[option.value]!;
    text(value, 302 - wide(value), y + 5, chosen ? C.ink : C.mist, { zoom: 2 });
  });
  footer([["LEFT RIGHT", "CHANGE"], ["B", "BACK"]], layout);
}

export function online(layout: number): void {
  empty();
  header("ONLINE");
  box(36, 62, 248, 104, C.night, C.slate);
  glyph("online", 142, 76, "white", 3);
  const title = "NOT OPEN YET";
  text(title, middle(title, 160), 124, C.white, { zoom: 2 });
  const line = "THE GAMES OF THE SITE WILL BE LISTED HERE.";
  text(line, middle(line, 160, 1), 144, C.mist);
  footer([["B", "BACK"]], layout);
}

export function ask(layout: number): void {
  gamePicture(game(), true);
  const { title, lines, answers, color, forced } = model.question!;
  const height = 62 + lines.length * 9;
  const y = Math.round(112 - height / 2);
  box(20, y, 280, height, C.night, C.slate);
  rect(30, y + 11, 6, 10, C[color]);
  text(title, 42, y + 11, C.white, { zoom: 2 });
  lines.forEach((line, i) => text(line, 42, y + 28 + i * 9, C.mist));
  const width = 86;
  answers.forEach((answer, i) => tab(i, answer.label, 292 - (answers.length - i) * width, y + height - 26, width));
  footer(forced ? [["A", "ACCEPT"]] : [["A", "ACCEPT"], ["B", "BACK"]], layout);
}
