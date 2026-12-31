// The language of the player, and the names of the buttons that each one holds.
import { buttonName, clear, language, log, text } from "cart-sdk";
import type { Player } from "cart-sdk";

const NAMES = ["cross", "up", "down", "left", "right", "a", "b", "x", "y", "l", "r", "start", "select"] as const;
const WORDS = { en: "PRESS", fr: "APPUIE SUR" };

export function init(): void {
  log(`language ${language()}`);
}

export function update(): void {
  clear(1);
  text(`${language()}: ${WORDS[language() as keyof typeof WORDS]} ${buttonName("a")}`, 8, 8, 12);
  for (const player of [1, 2] as readonly Player[]) {
    NAMES.forEach((name, i) => text(`${name}: ${buttonName(name, player)}`, player * 120 - 100, 30 + i * 12, 12));
  }
}
