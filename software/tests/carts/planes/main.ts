// Demo of the planes and sprites. ENTER goes to the next scene.
import { WINDOW, buttonPressed, clear, drawTo, rect, text } from "cart-sdk";
import { BLACK, WHITE, YELLOW, loadArt } from "./art.ts";
import * as fly from "./fly.ts";
import * as race from "./race.ts";
import * as walk from "./walk.ts";
import { buildWorld } from "./world.ts";

const SCENES = [
  { title: "1/3 SCROLLING", ...walk },
  { title: "2/3 ROTATION AND ZOOM", ...fly },
  { title: "3/3 FLOOR", ...race },
];
let current = 0;

export function init(): void {
  loadArt();
  buildWorld();
  for (const scene of SCENES) scene.build();
  SCENES[current]!.enter();
}

export function update(): void {
  if (buttonPressed("start")) {
    current = (current + 1) % SCENES.length;
    SCENES[current]!.enter();
  }
  const scene = SCENES[current]!;
  const help = scene.update();
  drawTo(WINDOW);
  clear(0);
  rect(0, 0, 320, 16, BLACK);
  text(scene.title, 4, 2, YELLOW);
  text("ENTER: NEXT", 272, 2, WHITE);
  text(help, 4, 9, WHITE);
}
