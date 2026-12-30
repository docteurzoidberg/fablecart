/** Three ways to place the menus of the console, to compare: E and R change. Nothing here opens a real game. */
import { buttonPressed, loadSounds, loadSprites, usePalette, watch } from "cart-sdk";
import { ask, online, options } from "./common.ts";
import type { Layout } from "./layout.ts";
import { list } from "./list.ts";
import { accept, back, change, count, crash, focus, game, model, pause, select } from "./model.ts";
import { shelf } from "./shelf.ts";
import { tiles } from "./tiles.ts";
import { footer, gamePicture, loadStyle, readMouse, repeated, toast } from "./ui.ts";

const LAYOUTS: readonly Layout[] = [shelf, list, tiles];
// LIST is the one that was chosen.
let chosen = 1;

export function init(): void {
  loadSounds("sounds.txt");
  loadSprites("sprites.txt");
  loadSprites("pictures-sprites.txt");
  usePalette("style");
  loadStyle();
}

/** The next place in a direction, or the same one at an edge. A list goes round. */
function move(columns: number): void {
  const total = count();
  const at = focus();
  const [x, y] = [Number(repeated("right")) - Number(repeated("left")), Number(repeated("down")) - Number(repeated("up"))];
  if (columns === 1) {
    if (y !== 0) select((at + y + total) % total);
    return;
  }
  if (x !== 0 && at + x >= 0 && at + x < total && Math.floor((at + x) / columns) === Math.floor(at / columns)) select(at + x);
  else if (y > 0 && Math.floor(at / columns) < Math.floor((total - 1) / columns)) select(Math.min(total - 1, at + columns));
  else if (y < 0 && at >= columns) select(at - columns);
}

function buttons(layout: Layout): void {
  const { screen } = model;
  if (buttonPressed("b") || buttonPressed("rightclick")) return screen === "play" || (screen === "ask" && model.question!.forced) ? undefined : back();
  if (screen === "play") {
    if (buttonPressed("start") || buttonPressed("click")) pause();
    else if (buttonPressed("select")) crash();
    return;
  }
  if (screen === "pause" && buttonPressed("start")) return back();
  if (layout.input?.()) return;
  if (count() === 0) return;
  if (screen === "options") {
    const by = Number(repeated("right")) - Number(repeated("left"));
    if (by !== 0) return change(by);
  }
  const columns = screen === "options" ? 1 : screen === "ask" ? 9 : layout.columns(screen);
  move(columns);
  if (buttonPressed("a") || buttonPressed("start")) accept();
}

function draw(layout: Layout): void {
  switch (model.screen) {
    case "main": return layout.main();
    case "games": return layout.games();
    case "pause": return layout.pause();
    case "save": return layout.states("SAVE");
    case "load": return layout.states("LOAD");
    case "options": return options(chosen);
    case "online": return online(chosen);
    case "ask": return ask(chosen);
    case "play":
      gamePicture(game(), false);
      footer([["START", "MENU"], ["SELECT", "THE GAME STOPS"]], chosen);
  }
}

export function update(): void {
  model.now++;
  const by = Number(buttonPressed("r")) - Number(buttonPressed("l"));
  if (by !== 0) chosen = (chosen + by + LAYOUTS.length) % LAYOUTS.length;
  // The shelf has its games on the first screen.
  if (chosen === 0 && model.screen === "games") back();
  const layout = LAYOUTS[chosen]!;
  readMouse();
  buttons(layout);
  draw(layout);
  toast();
  watch("layout", chosen);
  watch("focus", focus());
}
