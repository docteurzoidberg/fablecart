// The island: 1024x1024 pixels, used by the flight and by the race.
import { getTile, planeTiles, setMap, type Plane } from "cart-sdk";
import { tile } from "./art.ts";

export const WORLD = 1024;
export interface Point {
  x: number;
  y: number;
}

/** Distance from the center of the island to the middle of the road. */
const roadRadius = (angle: number) => 290 + 60 * Math.sin(3 * angle) + 35 * Math.cos(2 * angle);
export const roadPoint = (angle: number): Point => ({
  x: 512 + Math.cos(angle) * roadRadius(angle),
  y: 512 + Math.sin(angle) * roadRadius(angle),
});

let cells: number[] = [];
let road = new Set<number>();
export const trees: Point[] = [];

export function buildWorld(): void {
  const speckled = (color: number, dot: number, step: number) =>
    tile(8, Array.from({ length: 64 }, (_, i) => ((i * 37) % 64) % step === 0 ? dot : color));
  const striped = (a: number, b: number) => tile(8, Array.from({ length: 64 }, (_, i) => (((i % 8) + (i >> 3)) & 4 ? a : b)));
  const grass = [speckled(7, 23, 9), speckled(23, 7, 11)] as const;
  const water = speckled(10, 11, 21), shallow = speckled(11, 12, 13), sand = speckled(19, 5, 13);
  const asphalt = speckled(14, 13, 32), line = speckled(2, 13, 32), curb = striped(3, 2);
  road = new Set([asphalt, line, curb]);
  cells = [];
  for (let i = 0; i < 128 * 128; i++) {
    const [column, row] = [i % 128, i >> 7];
    const [x, y] = [column * 8 + 4 - 512, row * 8 + 4 - 512];
    const angle = Math.atan2(y, x), distance = Math.hypot(x, y);
    const offset = Math.abs(distance - roadRadius(angle));
    const shore = 445 + 18 * Math.sin(5 * angle) + 10 * Math.cos(9 * angle);
    const lake = 90 + 25 * Math.sin(2 * angle) + 12 * Math.cos(5 * angle);
    if (offset < 4 && Math.floor(angle * 40) % 2 === 0) cells.push(line);
    else if (offset < 26) cells.push(asphalt);
    else if (offset < 33) cells.push(curb);
    else if (distance > shore + 22 || distance < lake - 14) cells.push(water);
    else if (distance > shore + 6 || distance < lake) cells.push(shallow);
    else if (distance > shore - 14 || distance < lake + 12) cells.push(sand);
    else cells.push(grass[((column >> 2) + (row >> 2)) & 1]!);
  }
  // Trees stand on both sides of the road.
  for (let i = 0; i < 90; i++) {
    const angle = (i / 90) * Math.PI * 2;
    const side = roadRadius(angle) + (i % 2 ? 58 : -58) + ((i * 29) % 17);
    trees.push({ x: 512 + Math.cos(angle) * side, y: 512 + Math.sin(angle) * side });
  }
}

export function showWorld(plane: Plane): void {
  planeTiles(plane, 128, 128, 8);
  setMap(plane, cells);
}

const wrap = (value: number) => ((value % WORLD) + WORLD) % WORLD;
export const onRoad = (plane: Plane, p: Point) => road.has(getTile(plane, wrap(p.x) >> 3, wrap(p.y) >> 3));
export const moved = (p: Point, angle: number, distance: number): Point => ({
  x: wrap(p.x + Math.sin(radians(angle)) * distance),
  y: wrap(p.y - Math.cos(radians(angle)) * distance),
});
export const radians = (degrees: number) => (degrees * Math.PI) / 180;

/** Position of `p` seen by a camera: `ahead` of it and to its `right`, in map pixels. */
export function seenFrom(camera: Point, angle: number, p: Point): { ahead: number; right: number } {
  const near = (delta: number) => wrap(delta + WORLD / 2) - WORLD / 2;
  const [dx, dy] = [near(p.x - camera.x), near(p.y - camera.y)];
  const [sin, cos] = [Math.sin(radians(angle)), Math.cos(radians(angle))];
  return { ahead: dx * sin - dy * cos, right: dx * cos + dy * sin };
}
