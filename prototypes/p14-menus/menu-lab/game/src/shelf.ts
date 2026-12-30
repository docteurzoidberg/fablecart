/** SHELF: the cartridges are the first thing seen, and the menus of a game stay at the bottom of its picture. */
import { buttonPressed, playSound, rect, text } from "cart-sdk";
import type { Layout } from "./layout.ts";
import { GAMES, focus, game, items, model, accept, say, start } from "./model.ts";
import { C, SIZES, box, cartSize, cartridge, eased, empty, footer, frame, gamePicture, lights, middle, over, repeated, state, tab, takeClick, clicked, wide, zone } from "./ui.ts";

const BOARD = 148;
let at = 0;

function choose(index: number): void {
  const next = Math.max(0, Math.min(GAMES.length - 1, index));
  if (next !== focus("games") || model.low) playSound("move");
  model.focus.games = next;
  model.low = false;
}

export const shelf: Layout = {
  columns: (screen) => (screen === "save" || screen === "load" ? 5 : 4),

  input() {
    if (model.screen !== "main") return false;
    if (model.low) {
      if (!buttonPressed("up")) return false;
      choose(focus("games"));
      return true;
    }
    if (repeated("left")) choose(focus("games") - 1);
    else if (repeated("right")) choose(focus("games") + 1);
    else if (buttonPressed("a")) start(focus("games"));
    else if (buttonPressed("down")) {
      model.low = true;
      playSound("move");
    }
    return true;
  },

  main() {
    empty();
    const chosen = focus("games");
    at += (chosen - at) * 0.32;
    if (Math.abs(chosen - at) < 0.01) at = chosen;
    lights(8, 9);
    text(`${chosen + 1} OF ${GAMES.length}`, 312 - wide(`${chosen + 1} OF ${GAMES.length}`, 1), 10, C.mist);
    GAMES.forEach((one, i) => {
      const far = i - at;
      if (Math.abs(far) > 2) return;
      const near = Math.abs(far) < 0.5;
      const size = near ? "c" : "m";
      const [width, height] = cartSize(size);
      const x = Math.round(160 + far * 136 - width / 2);
      const y = BOARD - height;
      if (x > 320 || x < -width) return;
      cartridge(one, size, x, y);
      if (i === chosen && near && !model.low) frame(x + 8, y + 18, ...SIZES.c, C.yellow);
      if (over(x, y, width, height) && clicked()) {
        takeClick();
        if (i === chosen) start(i);
        else choose(i);
      }
    });
    rect(0, BOARD, 320, 2, C.slate);
    rect(0, BOARD + 2, 320, 4, C.night);
    const one = GAMES[chosen]!;
    text(one.title, middle(one.title, 160), 164, C.white, { zoom: 2 });
    const detail = `BY ${one.author}   ${one.players === 1 ? "1 PLAYER" : `1 TO ${one.players} PLAYERS`}   PLAYED: ${one.played}`;
    text(detail, middle(detail, 160, 1), 179, C.mist);
    const labels = ["FOLDER", "ONLINE", "OPTIONS", "QUIT"];
    labels.forEach((label, i) => {
      const act = () => {
        model.low = true;
        if (i === 0) say("HERE, YOU CHOOSE ANOTHER FOLDER");
        else accept();
      };
      if (over(8 + i * 76, 196, 76, 18) && !model.low && clicked()) model.low = true;
      tab(i, label, 8 + i * 76, 196, 76, model.low && focus() === i, act);
    });
    footer([["A", model.low ? "ACCEPT" : "PLAY"]], 0);
  },

  games: () => shelf.main(),

  pause() {
    gamePicture(game(), true);
    const height = 62;
    const y = Math.round(226 - height * eased());
    box(0, y, 320, height + 4, C.night, C.slate);
    text(game().title, 12, y + 7, C.mist);
    text("PAUSED", 308 - wide("PAUSED", 1), y + 7, C.mist);
    items().forEach((item, i) => tab(i, item.label, 6 + (i % 4) * 77, y + 17 + Math.floor(i / 4) * 21, 77));
    footer([["A", "ACCEPT"], ["B", "CONTINUE"]], 0);
  },

  states(title) {
    gamePicture(game(), true);
    const height = 86;
    const y = Math.round(226 - height * eased());
    box(0, y, 320, height + 4, C.night, C.slate);
    text(title, 12, y + 7, C.white, { zoom: 2 });
    const chosen = model.states[focus()]!;
    const told = chosen.picture ? chosen.date : "NOTHING HERE YET";
    text(told, 308 - wide(told, 1), y + 10, C.mist);
    model.states.forEach((one, i) => {
      const x = 12 + i * 60;
      state(one, "s", x, y + 23);
      zone(i, x, y + 21, 56, 60);
      if (i === focus()) {
        frame(x, y + 23, 56, 42, C.yellow);
        box(x - 2, y + 68, 60, 11, C.yellow);
      }
      const name = one.name === "AUTO" ? "AUTO" : `STATE ${one.name}`;
      text(name, middle(name, x + 28, 1), y + 71, i === focus() ? C.ink : C.white);
    });
    footer([["A", title], ["B", "BACK"]], 0);
  },
};
