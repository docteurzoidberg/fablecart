// The speed: five scenes that work like complete games do, each one filled with things up to a chosen load (see amounts.ts).
import {
  WINDOW, clear, color, drawTo, floor, image, planeBitmap, planeTiles, playSound, rect, scroll, scrollLine, setMap, sprite, text,
} from "cart-sdk";
import { blocks, draw, drawCube, drawModel, height, project, scale, screenX, screenY } from "voxel";

const COLUMNS = 64, ROWS = 64, CELL = 16;
const EARTH = 0, GRASS = 1, DARK = 2, LIGHT = 3;

interface Thing {
  x: number;
  y: number;
  vx: number;
  vy: number;
  hit: number;
}

export interface Scene {
  /** What it looks like. */
  title: string;
  start(count: number): void;
  play(turn: number): void;
}

let seed = 1;
/** The same numbers each time that a scene starts, whatever came before. */
function chance(limit: number): number {
  seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff;
  return (seed >> 8) % limit;
}

let things: Thing[] = [];
let shots: Thing[] = [];
let score = 0;

function make(count: number, width: number, height: number): Thing[] {
  return Array.from({ length: count }, () => ({ x: chance(width), y: chance(height), vx: (chance(5) - 2) / 2 || 1, vy: (chance(5) - 2) / 2 || 1, hit: 0 }));
}

/** The line of scores that most games have. */
function scores(turn: number): void {
  drawTo(WINDOW);
  clear(0);
  rect(0, 0, 320, 10, color("back"));
  text(`SCORE ${score}`, 4, 3, color("white"));
  text(`TIME ${Math.floor(turn / 60)}`, 284, 3, color("white"));
  drawTo(0);
}

/** A scene always starts in the same way. */
export function begin(scene: Scene, count: number): void {
  seed = 1;
  score = 0;
  scene.start(count);
}

const cells = (kind: (column: number, row: number) => number): number[] => Array.from({ length: COLUMNS * ROWS }, (_, i) => kind(i % COLUMNS, Math.floor(i / COLUMNS)));
/** The kind of each cell, or -1. */
const walls = cells((column, row) => (row % 5 === 4 && (column + row * 3) % 11 < 7 ? GRASS : -1));
const hills = cells((column, row) => ((column * 5 + row * 3) % 7 < 2 ? DARK : -1));
const pictures = (kinds: readonly number[]): number[] => kinds.map((kind) => (kind < 0 ? -1 : image("blocks", kind)));
const solid = (x: number, y: number): boolean => walls[((y >> 4) & (ROWS - 1)) * COLUMNS + ((x >> 4) & (COLUMNS - 1))] >= 0;

/** Two scrolling maps, and characters that fall, walk on the ground, turn at the walls and meet the shots of the player. */
const platforms: Scene = {
  title: "CHARACTERS ON SCROLLING MAPS",
  start(count) {
    planeTiles(0, COLUMNS, ROWS, CELL);
    setMap(0, pictures(hills));
    planeTiles(1, COLUMNS, ROWS, CELL);
    setMap(1, pictures(walls));
    things = make(count, 640, 400);
    shots = make(12, 320, 240);
  },
  play(turn) {
    const camera = turn;
    scroll(0, camera / 2, 0);
    scroll(1, camera, 0);
    for (let line = 200; line < 240; line++) scrollLine(0, line, Math.sin((turn + line) / 9) * 4);
    for (const shot of shots) {
      shot.x += 4;
      if (shot.x > camera + 320) shot.x = camera;
      sprite("spark", shot.x - camera, shot.y);
    }
    for (const thing of things) {
      thing.vy = Math.min(4, thing.vy + 0.25);
      if (solid(thing.x + 8, thing.y + 16 + thing.vy)) thing.vy = thing.hit > 0 ? -4 : 0;
      if (solid(thing.x + (thing.vx > 0 ? 16 : 0), thing.y + 8)) thing.vx = -thing.vx;
      thing.x += thing.vx;
      thing.y += thing.vy;
      if (thing.y > 400) thing.y = 0;
      for (const shot of shots) {
        if (Math.abs(shot.x - thing.x) < 12 && Math.abs(shot.y - thing.y) < 12) {
          thing.hit = 20;
          score++;
        }
      }
      if (thing.hit > 0) thing.hit--;
      const x = thing.x - camera;
      if (x > -16 && x < 320) sprite("robot.walk", x, thing.y, { flipX: thing.vx < 0, colors: thing.hit > 0 ? "painted" : undefined });
    }
    if (turn % 20 === 0) playSound("shot");
    scores(turn);
  },
};

/** Many small things that move alone, sorted in a grid to find those that touch each other. */
const swarm: Scene = {
  title: "MANY SMALL THINGS THAT MEET",
  start(count) {
    planeTiles(0, COLUMNS, ROWS, CELL);
    setMap(0, pictures(hills));
    things = make(count, 312, 232);
  },
  play(turn) {
    scroll(0, 0, -turn * 2);
    const grid = new Map<number, Thing[]>();
    for (const thing of things) {
      thing.x += thing.vx;
      thing.y += thing.vy;
      if (thing.x < 0 || thing.x > 312) thing.vx = -thing.vx;
      if (thing.y < 0 || thing.y > 232) thing.vy = -thing.vy;
      const place = (thing.y >> 4) * 20 + (thing.x >> 4);
      // Those of this cell, then of the cells already filled around it.
      for (const near of [place, place - 1, place - 20, place - 21]) {
        for (const other of grid.get(near) ?? []) {
          if (Math.hypot(other.x - thing.x, other.y - thing.y) >= 6) continue;
          [thing.vx, other.vx] = [other.vx, thing.vx];
          score++;
        }
      }
      const others = grid.get(place);
      if (others) others.push(thing);
      else grid.set(place, [thing]);
      sprite("spark", thing.x, thing.y);
    }
    if (turn % 10 === 0) playSound("shot", { pan: (turn % 200) - 100 });
    scores(turn);
  },
};

/** A road in perspective, with large pictures placed by their distance and drawn from the farthest to the nearest. */
const race: Scene = {
  title: "A ROAD, PICTURES OF ANY SIZE",
  start(count) {
    planeTiles(0, COLUMNS, ROWS, CELL);
    setMap(0, pictures(cells((column, row) => ((column + row) % 2 ? LIGHT : (column ^ row) % 8 === 0 ? EARTH : GRASS))));
    things = make(count, 1024, 1024);
  },
  play(turn) {
    const angle = turn / 4, radians = (angle * Math.PI) / 180, sin = Math.sin(radians), cos = Math.cos(radians);
    floor(0, 512, 512, angle, 40, 90);
    const seen: { x: number; y: number; zoom: number; far: number }[] = [];
    for (const thing of things) {
      thing.x = (thing.x + thing.vx + 1024) % 1024;
      thing.y = (thing.y + thing.vy + 1024) % 1024;
      const dx = thing.x - 512, dy = thing.y - 512;
      const far = dx * sin - dy * cos, side = dx * cos + dy * sin;
      if (far < 40 || Math.abs(side) > far) continue;
      const size = 160 / far;
      seen.push({ x: 160 + side * size, y: 90 + 40 * size, zoom: Math.min(1.5, size), far });
    }
    seen.sort((a, b) => b.far - a.far);
    for (const { x, y, zoom } of seen) sprite("robot.still", x, y, { origin: "bottom", zoom });
    sprite("robot.walk", 160, 232, { origin: "bottom", zoom: 4, angle: Math.sin(turn / 20) * 10 });
    scores(turn);
  },
};

/** A flight over a landscape made of cubes, with pieces of explosions and signs that the ground can hide. */
const flight: Scene = {
  title: "A LANDSCAPE MADE OF CUBES",
  start(count) {
    planeBitmap(0);
    blocks(8);
    things = make(count, 80, 80);
  },
  play(turn) {
    const y = 128 - (turn % 256);
    draw(128, y, 60, Math.sin(turn / 90) * 15, 90, 160);
    for (const thing of things) {
      thing.hit = (thing.hit + 1) % 60;
      const x = 88 + thing.x + thing.vx * thing.hit * 0.1, ahead = y - 60 - thing.y;
      drawCube(x, ahead, 45 + thing.hit * 0.4 - thing.hit * thing.hit * 0.01, 1, color("flame"));
    }
    for (let i = 0; i < 4; i++) drawModel("drone", 104 + i * 16, y - 60, 52 + Math.sin(turn / 15 + i) * 4, { size: 2, angle: turn, roll: 20 });
    for (let i = 0; i < 12; i++) {
      const x = 80 + i * 8, ahead = y - 40 - i * 5;
      if (project(x, ahead, height(x, ahead) + 6)) sprite("robot.still", screenX(), screenY(), { zoom: Math.min(3, scale() / 2), origin: "bottom" });
    }
    scores(turn);
  },
};

const WIDE = 40, HIGH = 28;
let queue: number[] = [];
/** Cells of the search visited in a frame. */
let steps = 0;
let distance: number[] = [];

/** A few characters on a map, that look for their way: mostly thinking, and little to draw. */
const paths: Scene = {
  title: "LOOKING FOR A WAY: MOSTLY THINKING",
  start(count) {
    planeBitmap(0);
    steps = count;
    queue = [];
    distance = [];
  },
  play(turn) {
    let next = 0;
    for (let step = 0; step < steps; step++) {
      if (next >= queue.length) {
        distance = new Array<number>(WIDE * HIGH).fill(-1);
        queue = [chance(WIDE * HIGH)];
        distance[queue[0]] = 0;
        next = 0;
        score++;
      }
      const cell = queue[next++], column = cell % WIDE;
      for (const other of [cell - WIDE, cell + WIDE, column > 0 ? cell - 1 : -1, column < WIDE - 1 ? cell + 1 : -1]) {
        if (other < 0 || other >= WIDE * HIGH || distance[other] >= 0 || (other * 7) % 5 === turn % 5) continue;
        distance[other] = distance[cell] + 1;
        queue.push(other);
      }
    }
    queue = queue.slice(next);
    clear(color("back"));
    for (let row = 0; row < HIGH; row++) {
      for (let column = 0; column < WIDE; column += 2) {
        const away = distance[row * WIDE + column] ?? -1;
        rect(column * 8, 14 + row * 8, 15, 7, away < 0 ? color("night") : color("water") + (away >> 3) % 40);
      }
    }
    scores(turn);
  },
};

export const SCENES = { platforms, swarm, race, flight, paths };
export type SceneName = keyof typeof SCENES;
