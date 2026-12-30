import { WINDOW, buttonPressed, clear, cursor, drawTo, loadSounds, mouse, rect, setColor, text, type Button } from "cart-sdk";
import { check, checkBefore, length as checkLength } from "./check.ts";
import { cubes, length as cubesLength, loadCubes } from "./cubes.ts";
import { insert, length as insertLength } from "./insert.ts";
import { loadLetters } from "./logo.ts";
import { length as mixLength, mixed } from "./mixed.ts";
import { length as storyLength, story } from "./story.ts";

/** The ways to start the console, to compare. */
const STARTS = [
  { name: "1 CHECK", draw: check, length: checkLength },
  { name: "1 CHECK, FIRST COLORS", draw: checkBefore, length: checkLength },
  { name: "2 INSERT", draw: insert, length: insertLength },
  { name: "3 CUBES", draw: cubes, length: cubesLength },
  { name: "4 STORY", draw: story, length: storyLength },
  { name: "5 MIX", draw: mixed, length: mixLength },
];
const HELP = "CLICK LEFT OR RIGHT: CHANGE   MIDDLE: AGAIN";
const AGAIN: readonly Button[] = ["a", "b", "x", "y", "l", "r", "start", "select", "up", "down"];

let chosen = -1;
let t = 0;

export function init(): void {
  loadSounds("sounds.txt");
  loadLetters();
  loadCubes();
  setColor(250, 0x000000);
  setColor(251, 0xffffff);
  setColor(252, 0x9aa0b8);
}

export function update(): void {
  // The mouse does everything too: the sides of the picture change, its middle plays again.
  const click = buttonPressed("click");
  const side = click ? Math.floor(mouse().x / 107) - 1 : 0;
  const move = chosen < 0 ? 0 : Math.max(-1, Math.min(1, Number(buttonPressed("right")) - Number(buttonPressed("left")) + side));
  const again = click || AGAIN.some((name) => buttonPressed(name));
  if (chosen < 0) {
    if (!again && !buttonPressed("left") && !buttonPressed("right")) return welcome();
    chosen = 0;
    t = 0;
  } else if (move !== 0) {
    chosen = (chosen + move + STARTS.length) % STARTS.length;
    t = 0;
  } else if (again) {
    t = 0;
  }
  const start = STARTS[chosen]!;
  start.draw(t);
  // Nothing covers the animation before its end.
  if (t === 0) cursor(false);
  if (t === start.length) cursor();
  if (t >= start.length) {
    drawTo(WINDOW);
    rect(0, 0, 320, 11, 250);
    text(start.name, 6, 3, 251);
    text(HELP, 314 - HELP.length * 4, 3, 252);
  }
  t++;
}

function welcome(): void {
  drawTo(0);
  clear(250);
  drawTo(WINDOW);
  clear(0);
  text("BOOT LAB", 128, 84, 251, { zoom: 2 });
  text("SIX WAYS TO START THE CONSOLE, WITH SOUND", 78, 112, 252);
  text("CLICK HERE, OR PRESS ANY BUTTON", 98, 134, 251);
}
