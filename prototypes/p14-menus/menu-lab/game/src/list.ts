/** LIST: words on the left, a big picture of what is selected on the right. */
import { text } from "cart-sdk";
import type { Layout } from "./layout.ts";
import { GAMES, type Game, focus, game, items, model } from "./model.ts";
import { C, box, cover, eased, empty, footer, frame, gamePicture, header, lights, line, state, wide } from "./ui.ts";

const RIGHT = 152;

function about(one: Game, y: number): void {
  text(`BY ${one.author}`, RIGHT, y, C.mist);
  text(one.players === 1 ? "1 PLAYER" : `1 TO ${one.players} PLAYERS`, RIGHT, y + 9, C.mist);
  text(`PLAYED: ${one.played}`, RIGHT, y + 18, C.mist);
  if (one.mine) text("YOURS, WITH ITS TOOLS", RIGHT, y + 27, C.green);
}

export const list: Layout = {
  columns: () => 1,

  main() {
    empty();
    text("FABLECART", 16, 41, C.white, { zoom: 2 });
    lights(16, 56);
    items().forEach((item, i) => line(i, item.label, 8, 76 + i * 22, 132));
    const last = GAMES[0]!;
    text("LAST GAME", RIGHT, 32, C.mist);
    cover(last, "l", RIGHT, 41);
    frame(RIGHT, 41, 160, 120, C.slate, 1);
    text(last.title, RIGHT, 168, C.white, { zoom: 2 });
    text(`PLAYED: ${last.played}`, RIGHT, 183, C.mist);
    footer([["A", "ACCEPT"]], 1);
  },

  games() {
    empty();
    header("OPEN", `${focus() + 1} OF ${GAMES.length}`);
    GAMES.forEach((one, i) => line(i, one.title, 8, 28 + i * 20, 132));
    const one = GAMES[focus()]!;
    cover(one, "l", RIGHT, 29);
    frame(RIGHT, 29, 160, 120, C.slate, 1);
    about(one, 157);
    footer([["A", "PLAY"], ["B", "BACK"]], 1);
  },

  pause() {
    gamePicture(game(), true);
    const x = Math.round(-130 + 130 * eased());
    box(x - 4, 8, 120, 212, C.night, C.slate);
    text(game().title, x + 14, 18, C.mist);
    items().forEach((item, i) => line(i, item.label, x + 6, 32 + i * 22, 100));
    footer([["A", "ACCEPT"], ["B", "CONTINUE"]], 1);
  },

  states(title) {
    gamePicture(game(), true);
    box(-4, 8, 120, 212, C.night, C.slate);
    text(title, 14, 16, C.white, { zoom: 2 });
    model.states.forEach((one, i) => line(i, one.name === "AUTO" ? "AUTO" : `STATE ${one.name}`, 6, 38 + i * 22, 100));
    const one = model.states[focus()]!;
    box(126, 34, 180, 160, C.night, C.slate);
    state(one, "l", 136, 44);
    const told = one.picture ? one.date : "NOTHING HERE YET";
    text(told, 136, 172, C.white, { zoom: 2 });
    if (one.name === "AUTO") text("WRITTEN WHEN YOU LEAVE", 296 - wide("WRITTEN WHEN YOU LEAVE", 1), 186, C.mist);
    footer([["A", title], ["B", "BACK"]], 1);
  },
};
