// Benchmark: every function of the console, then the speed, with five scenes that hold nearly all the work a frame may contain.
// A game knows nothing about time: the computer that plays it counts the late pictures (prototypes/p10-speed).
import { WINDOW, buttonName, buttonPressed, clear, color, cursor, drawTo, frame, loadSounds, loadSprites, planeBitmap, planeOff, playMusic, rect, stopMusic, text, usePalette, watch } from "cart-sdk";
import { landscape } from "voxel";
import { AMOUNTS, LENGTH, WITH_PAGES } from "./amounts.ts";
import { PAGES, answers } from "./pages.ts";
import { SCENES, begin } from "./scenes.ts";

const PAGE_LENGTH = 180;

interface Part {
  title: string;
  length: number;
  scene: boolean;
  start(): void;
  play(turn: number): void;
}

const summary: Part = {
  title: "THE END",
  length: Infinity,
  scene: false,
  start: () => planeBitmap(0),
  play() {
    clear(color("back"));
    text("BENCHMARK", 52, 30, -1, { font: "title", zoom: 3 });
    const good = answers.filter((answer) => answer.good).length;
    text(`${good} GOOD ANSWERS OUT OF ${answers.length}`, 20, 70, color(good === answers.length ? "green" : "red"), { zoom: 2 });
    answers.forEach(({ name, good }, i) => text(`${good ? "OK   " : "WRONG"} ${name}`, 20 + Math.floor(i / 9) * 100, 94 + (i % 9) * 10, color(good ? "white" : "red")));
    text("WERE THE LAST FIVE SCENES SMOOTH? THEN THIS COMPUTER PLAYS EVERY GAME", 20, 196, color("yellow"));
    text("THAT STAYS UNDER A LOAD OF 100 PERCENT.", 20, 206, color("yellow"));
  },
};

const parts: Part[] = [
  ...(WITH_PAGES ? PAGES.map((page) => ({ ...page, length: PAGE_LENGTH, scene: false })) : []),
  ...AMOUNTS.map(({ name, count }) => {
    const scene = SCENES[name];
    return { title: scene.title, length: LENGTH, scene: true, start: () => begin(scene, count), play: (turn: number) => scene.play(turn) };
  }),
  summary,
];

let place = -1, since = 0;

function enter(next: number): void {
  place = next % parts.length;
  since = frame();
  for (const plane of [0, 1, 2, 3] as const) planeOff(plane);
  usePalette("day");
  cursor(false);
  stopMusic();
  if (parts[place]!.scene) playMusic("theme");
  parts[place]!.start();
}

export function init(): void {
  loadSprites("sprites.txt");
  loadSounds("sounds.txt");
  landscape(7, 100);
  usePalette("day");
}

export function update(): void {
  if (place < 0 || frame() - since >= parts[place]!.length || (buttonPressed("start") && frame() > since)) enter(place + 1);
  const part = parts[place]!;
  if (!part.scene) {
    drawTo(WINDOW);
    clear(0);
    drawTo(0);
  }
  part.play(frame() - since);
  drawTo(WINDOW);
  rect(0, 228, 320, 12, color("back"));
  text(`${place + 1}/${parts.length}  ${part.title}`, 4, 232, color("yellow"));
  const help = `${buttonName("start")}: ${place === parts.length - 1 ? "AGAIN" : "NEXT"}`;
  text(help, 316 - help.length * 4, 232, color("dim"));
  watch("part", place);
  watch("wrong answers", answers.filter((answer) => !answer.good).length);
  watch("answers", answers.length);
}
