// Scene 2: planes that rotate and zoom, with sprites that follow them.
import { button, frame, planeOff, planeTiles, setMap, sprite, transform } from "cart-sdk";
import { PLANE, SHADOW, TREE_TOP, paint } from "./art.ts";
import { moved, roadPoint, seenFrom, showWorld, trees, type Point } from "./world.ts";

let clouds: number[] = [];
let ship: Point = roadPoint(1), angle = 20, zoom = 1.2;

export function build(): void {
  const puffs = [[40, 50, 22], [62, 44, 26], [88, 52, 20], [170, 190, 26], [196, 180, 30], [222, 194, 20], [200, 60, 16], [60, 170, 18]] as const;
  clouds = paint(16, 16, 16, (x, y) => {
    const depth = Math.max(...puffs.map(([cx, cy, radius]) => radius - Math.hypot(x - cx, (y - cy) * 1.4)));
    if (depth <= 0) return 0;
    // A checkerboard edge stands for transparency.
    if (depth < 6 && (x + y) % 2 === 0) return 0;
    return depth < 9 ? 13 : 2;
  });
}

export function enter(): void {
  showWorld(1);
  planeTiles(2, 16, 16, 16);
  setMap(2, clouds);
  planeOff(3);
}

export function update(): string {
  const turn = Number(button("right")) - Number(button("left"));
  angle += turn * 1.8;
  zoom = Math.min(3, Math.max(0.6, zoom * (1 + 0.02 * (Number(button("up")) - Number(button("down"))))));
  ship = moved(ship, angle, button("a") ? 4 : 1.6);
  transform(1, ship.x, ship.y, angle, zoom);
  transform(2, ship.x + frame() * 0.2, ship.y, angle, zoom * 1.8);

  // Trees keep their place on the map: under the clouds, turned and zoomed like it.
  for (const tree of trees) {
    const { ahead, right } = seenFrom(ship, angle, tree);
    if (Math.hypot(ahead, right) * zoom < 230) sprite(TREE_TOP, 152 + right * zoom, 112 - ahead * zoom, { priority: 1, angle: -angle, zoom });
  }
  sprite(SHADOW, 152 + 10 * zoom, 112 + 14 * zoom, { priority: 1, angle: turn * 8, zoom });
  sprite(PLANE, 152, 112, { priority: 2, angle: turn * 12, zoom: 2 });
  return "LEFT RIGHT TURN   UP DOWN ZOOM   X FASTER";
}
