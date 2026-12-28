// Scene 1: four planes, line scrolling, and sprites between the planes.
import { button, buttonPressed, frame, getTile, planeTiles, scroll, scrollLine, setMap, setTile, sprite, type Plane } from "cart-sdk";
import { BIRD, COIN, JUMP, WALK, drawSky, mountains, paint, tile } from "./art.ts";

const WIDTH = 1024;
let level: number[] = [], front: number[] = [], hills: number[] = [];
let solid = new Set<number>();
let x = 40, y = 100, fall = 0, left = false, behind = false, coins: { x: number; y: number }[] = [];
export let score = 0;

export function build(): void {
  hills = mountains(190);
  const shade = (pick: (x: number, y: number) => number) => tile(16, Array.from({ length: 256 }, (_, i) => pick(i % 16, i >> 4)));
  const grass = shade((px, py) => (py < 4 + ((px * 5) % 3) ? (py === 0 ? 6 : 7) : (px * 7 + py * 3) % 11 === 0 ? 20 : 17));
  const dirt = shade((px, py) => ((px * 7 + py * 3) % 11 === 0 ? 20 : 17));
  const brick = shade((px, py) => (py % 8 === 7 || (px + (py < 8 ? 0 : 8)) % 16 === 15 ? 15 : py % 8 === 0 ? 13 : 14));
  const column = shade((px, py) => (px < 2 || px > 13 ? 0 : px < 5 ? 13 : px > 11 ? 15 : (px + py) % 9 === 0 ? 15 : 14));
  solid = new Set([grass, dirt, brick]);
  level = Array.from({ length: 64 * 15 }, (_, i) => {
    const [c, row] = [i % 64, Math.floor(i / 64)];
    const step = c % 32 > 22 && c % 32 < 28 ? 12 : 13;
    if (row >= step) return row === step ? grass : dirt;
    if (row === 9 && c % 16 >= 5 && c % 16 <= 8) return brick;
    if (row === 6 && c % 16 >= 10 && c % 16 <= 12) return brick;
    return c % 16 === 2 && row >= 7 ? column : -1;
  });
  // Leaves and water, in front of everything: 512 pixels wide.
  const bush = (px: number, center: number, radius: number) => Math.sqrt(Math.max(0, radius * radius - (px - center) ** 2));
  front = paint(32, 15, 16, (px, py) => {
    if (py >= 226) return py < 228 ? 12 : (px + py * 5) % 32 < 9 ? 11 : 10;
    const height = Math.max(bush(px, 90, 26), bush(px, 122, 34), bush(px, 150, 22), bush(px, 380, 30));
    if (py < 226 - height) return 0;
    return (px * 3 + py * 5) % 13 === 0 ? 7 : 18;
  });
}

export function enter(): void {
  drawSky(0x3b3f8f, 0xffb27a, 190);
  planeTiles(1, 32, 15, 16);
  setMap(1, hills);
  planeTiles(2, 64, 15, 16);
  setMap(2, level);
  planeTiles(3, 32, 15, 16);
  setMap(3, front);
  coins = Array.from({ length: 24 }, (_, i) => ({ x: 100 + i * 40, y: i % 2 ? 122 : 188 }));
  score = 0;
}

const blocked = (px: number, py: number) => solid.has(getTile(2, (((px % WIDTH) + WIDTH) % WIDTH) >> 4, Math.floor(py / 16)));

export function update(): string {
  const push = Number(button("right")) - Number(button("left"));
  if (push !== 0) left = push < 0;
  if (!blocked(x + 8 + push * 6, y + 12)) x += push * 2;
  const grounded = fall >= 0 && (blocked(x + 4, y + 16) || blocked(x + 11, y + 16));
  if (grounded) {
    y = Math.floor((y + 16) / 16) * 16 - 16;
    fall = buttonPressed("a") ? -6.2 : 0;
  } else fall = Math.min(6, fall + 0.28);
  y = Math.max(16, y + fall);
  if (buttonPressed("b")) behind = !behind;

  const camera = x - 152;
  scroll(1, camera * 0.25, 0);
  scroll(2, camera, 0);
  scroll(3, camera * 1.5, 0);
  for (let line = 226; line < 240; line++) scrollLine(3, line, Math.sin(frame() / 12 + line / 2) * (line - 222) * 0.6);

  // Seen through the scrolling, and repeated like the planes.
  const place = (px: number, speed: number) => ((((px - camera * speed + 32) % WIDTH) + WIDTH) % WIDTH) - 32;
  for (let i = 0; i < 6; i++) sprite(BIRD + ((frame() >> 3) + i) % 2, place(i * 170 - frame() * 0.7, 0.5), 50 + ((i * 37) % 60), { priority: 1 });
  const player = ((x % WIDTH) + WIDTH) % WIDTH;
  coins = coins.filter((coin) => {
    const taken = Math.abs(coin.x + 4 - player - 8) < 10 && Math.abs(coin.y + 4 - y - 8) < 12;
    if (taken) score++;
    else sprite(COIN, place(coin.x, 1), coin.y + Math.sin(frame() / 10 + coin.x) * 2, { priority: 2 });
    return !taken;
  });
  const image = !grounded ? JUMP : push !== 0 ? WALK + ((frame() >> 3) & 1) : WALK;
  sprite(image, 152, y, { flipX: left, priority: behind ? 1 : 2 });
  return `COINS ${score}/24   ARROWS MOVE  X JUMP  C GO ${behind ? "IN FRONT OF" : "BEHIND"} THE PLANE`;
}
