// Scene 3: the same island as a floor in perspective.
import { button, floor, planeOff, planeTiles, scroll, setMap, sprite } from "cart-sdk";
import { CAR, TREE, drawSky, mountains } from "./art.ts";
import { moved, onRoad, roadPoint, seenFrom, showWorld, trees, type Point } from "./world.ts";

const HORIZON = 96, HEIGHT = 40, BEHIND = 64;
let hills: number[] = [];
let car: Point = roadPoint(0), angle = 180, speed = 0, lean = 0;

export function build(): void {
  hills = mountains(HORIZON + 1);
}

export function enter(): void {
  drawSky(0x2f6fd0, 0xcfeaff, HORIZON);
  planeTiles(1, 32, 15, 16);
  setMap(1, hills);
  showWorld(2);
  planeOff(3);
  car = roadPoint(0);
  angle = 180;
  speed = 0;
}

export function update(): string {
  const turn = Number(button("right")) - Number(button("left"));
  const road = onRoad(2, car);
  const limit = road ? 3.6 : 1.2;
  if (button("a") || button("up")) speed = Math.min(Math.max(limit, speed - 0.1), speed + 0.04);
  else speed = Math.max(0, speed - (button("b") || button("down") ? 0.12 : 0.02));
  if (!road && speed > limit) speed -= 0.1;
  lean += (turn - lean) * 0.15;
  angle += lean * Math.min(1, speed) * 1.7;
  car = moved(car, angle, speed);

  const camera = moved(car, angle, -BEHIND);
  floor(2, camera.x, camera.y, angle, HEIGHT, HORIZON);
  // The mountains turn with the camera: 1024 pixels for a full turn.
  scroll(1, (angle / 360) * 1024, 0);

  // On the floor, a point `ahead` is on the line HORIZON + HEIGHT * 160 / ahead, at the scale 160 / ahead.
  trees
    .map((tree) => seenFrom(camera, angle, tree))
    .filter(({ ahead, right }) => ahead > 24 && ahead < 420 && Math.abs(right) < ahead + 30)
    .sort((a, b) => b.ahead - a.ahead)
    .forEach(({ ahead, right }) => {
      const zoom = 160 / ahead;
      const size = zoom * 1.6;
      sprite(TREE, 152 + right * zoom, HORIZON + HEIGHT * zoom - 8 * size - 8, { priority: 2, zoom: size });
    });
  const bump = road ? 0 : Math.sin(car.x + car.y) * speed;
  sprite(CAR, 148, HORIZON + (HEIGHT * 160) / BEHIND - 18 + bump, { angle: lean * 5, zoom: 1.8 });
  return `SPEED ${String(Math.round(speed * 60)).padStart(3)}   LEFT RIGHT TURN   X GO   C BRAKE`;
}
