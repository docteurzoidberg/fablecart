/** TILES: big squares with a drawing, and the games as a wall of covers. */
import { rect, text } from "cart-sdk";
import type { Layout } from "./layout.ts";
import { GAMES, focus, game, items, model } from "./model.ts";
import { C, box, cover, eased, empty, footer, frame, gamePicture, glyph, header, lights, middle, state, zone } from "./ui.ts";

function tile(index: number, id: string, label: string, x: number, y: number, width: number, height: number, zoom: number): void {
  zone(index, x, y, width, height);
  const chosen = focus() === index;
  box(x, y, width, height, chosen ? C.yellow : C.night, chosen ? C.yellow : C.slate);
  const high = 12 * zoom + 18;
  const top = Math.round(y + (height - high) / 2);
  glyph(id, Math.round(x + width / 2 - 6 * zoom), top, chosen ? "ink" : "white", zoom);
  text(label, middle(label, x + width / 2), top + 12 * zoom + 8, chosen ? C.ink : C.white, { zoom: 2 });
}

/** A picture with its name below. */
function named(index: number, name: string, x: number, y: number, draw: () => void): void {
  zone(index, x - 2, y - 2, 100, 90);
  draw();
  const chosen = focus() === index;
  if (chosen) {
    frame(x, y, 96, 72, C.yellow);
    box(x - 2, y + 73, 100, 12, C.yellow);
  }
  text(name, middle(name, x + 48, 1), y + 77, chosen ? C.ink : C.white);
}

export const tiles: Layout = {
  columns: (screen) => ({ main: 2, pause: 4 })[screen as string] ?? 3,

  main() {
    empty();
    header("FABLECART");
    lights(276, 10);
    items().forEach((item, i) => tile(i, item.id, item.label, 8 + (i % 2) * 156, 28 + Math.floor(i / 2) * 98, 148, 92, 3));
    footer([["A", "ACCEPT"]], 2);
  },

  games() {
    empty();
    header("OPEN", `${focus() + 1} OF ${GAMES.length}`);
    const first = Math.max(0, Math.floor(focus() / 3) - 1);
    GAMES.slice(first * 3, first * 3 + 6).forEach((one, i) => {
      const [x, y] = [8 + (i % 3) * 104, 30 + Math.floor(i / 3) * 96];
      named(first * 3 + i, one.title, x, y, () => cover(one, "m", x, y));
    });
    // Where this part is in the whole wall.
    const rows = Math.ceil(GAMES.length / 3);
    rect(316, 30, 2, 186, C.night);
    rect(316, 30 + Math.round((186 * first) / rows), 2, Math.round((186 * 2) / rows), C.mist);
    footer([["A", "PLAY"], ["B", "BACK"]], 2);
  },

  pause() {
    gamePicture(game(), true);
    const y = Math.round(64 + 12 * (1 - eased()));
    box(4, y, 312, 138, C.night, C.slate);
    text(game().title, 12, y + 7, C.mist);
    items().forEach((item, i) => tile(i, item.id, item.label, 9 + (i % 4) * 76, y + 18 + Math.floor(i / 4) * 58, 74, 55, 2));
    footer([["A", "ACCEPT"], ["B", "CONTINUE"]], 2);
  },

  states(title) {
    gamePicture(game(), true);
    box(0, 0, 320, 226, C.night, C.slate);
    header(title, game().title);
    model.states.forEach((one, i) => {
      const [x, y] = [8 + (i % 3) * 104, 30 + Math.floor(i / 3) * 96];
      named(i, one.picture ? `${one.name}   ${one.date}` : one.name, x, y, () => state(one, "m", x, y));
    });
    footer([["A", title], ["B", "BACK"]], 2);
  },
};
