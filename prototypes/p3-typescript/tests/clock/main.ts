// Draws everything that could leak real time or real randomness into a game.
import { clear, frame, rect, text } from "cart-sdk";

export function init(): void {
  console.log("log", 1, true);
}

export function update(): void {
  clear(0);
  text(`${Date.now()} ${new Date().getFullYear()} ${Math.random()}`, 4, 4, 255);
  const keys = Object.keys({ b: 1, a: 2, [Math.random()]: 3 });
  text(keys.join(" "), 4, 12, 255);
  // Not a leak, but both hosts must also read accents the same way.
  text("Été à Noël, garçon", 4, 24, 255);
  rect(Math.sin(frame()) * 100 + 150, Math.exp(frame() / 200) + 40, 9, 9, frame());
}
