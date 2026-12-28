// Objects made of cubes over a landscape: they turn, hide behind hills, flash and burst.
import { WINDOW, buttonPressed, clear, drawTo, frame, loadImage, planeBitmap, random, rect, setColor, text, watch } from "cart-sdk";
import { blocks, draw, drawCube, drawModel, height, landscape, material } from "voxel";

const LAND = 1, SHIP = 10, TREE = 11, FLASH = 7;
type Piece = { x: number; y: number; z: number; dx: number; dy: number; dz: number; material: number };
const layers = [
  [".........", ".........", ".........", ".........", "....2....", "....2....", "....1...."],
  ["....1....", "...111...", "...141...", "..11411..", "..11111..", "1.11111.1", "2..535..2"],
  [".........", "...131...", "..13331..", "111333111", "111333111", "1.13331.1", "2..555..2"],
];
let pieces: Piece[] = [];
let hit = -1000;

export function init(): void {
  for (let line = 0; line < 240; line++) {
    setColor(200 + (line >> 3), 0x5aa0e0 + (line >> 3) * 0x040200);
    rect(0, line, 320, 1, 200 + (line >> 3));
  }
  landscape(7, 40);
  blocks(4);
  planeBitmap(LAND);
  [0xe8ecf4, 0xd83a4a, 0x7c8698, 0x46c8f0, 0xffa030, 0x3f9a4a, 0xffffff, 0x7a5030].forEach((rgb, i) => material(i + 1, 100 + i * 8, rgb));
  loadImage(SHIP, layers.flat());
  const ring = (r: number) => Array.from({ length: 7 }, (_, y) => Array.from({ length: 7 }, (_, x) => (Math.hypot(x - 3, y - 3) <= r ? "6" : ".")).join(""));
  const trunk = Array.from({ length: 7 }, (_, y) => (y === 3 ? "...8..." : "......."));
  loadImage(TREE, [ring(1), ring(2), ring(3.2), ring(3.2), ring(2), trunk, trunk].flat());
}

export function update(): void {
  const t = frame();
  if (buttonPressed("a")) {
    hit = t;
    for (let i = 0; i < 90; i++) {
      const push = () => random(200) / 100 - 1;
      pieces.push({ x: 128, y: 60, z: 52, dx: push() * 0.7, dy: push() * 0.7, dz: push() * 0.7 + 0.5, material: 1 + (i % 5) });
    }
  }
  drawTo(LAND);
  draw(128, 128, 62, 0, 100, 240);
  for (let i = 0; i < 24; i++) {
    const x = 60 + ((i * 53) % 137), y = 30 + ((i * 31) % 80);
    drawModel(TREE, 7, x, y, height(x, y) + 3.5, 1, i * 40, 0, 0, 0);
  }
  if (t - hit > 6 && t - hit < 120) {
    for (const p of pieces) drawCube((p.x += p.dx), (p.y += p.dy), (p.z += p.dz -= 0.03), 1.2, p.material);
  } else {
    pieces = t - hit > 6 ? [] : pieces;
    drawModel(SHIP, 3, 128, 60, 52, 2.4, t * 2, Math.sin(t / 30) * 20, Math.sin(t / 20) * 30, t - hit <= 6 ? FLASH : 0);
  }
  // Goes through the hills, behind what is in front of it.
  drawModel(SHIP, 3, 128 + Math.sin(t / 50) * 70, 40, 38, 2, 90 + Math.cos(t / 50) * 60, 0, 0, 0);
  // One that flies next to the camera, far from the start of the map.
  drawModel(SHIP, 3, 128 + 14, 128 - 40, 50, 1, 0, 0, Math.sin(t / 25) * 40, 0);
  watch("pieces", pieces.length);
  drawTo(WINDOW);
  clear(0);
  text("X: HIT", 4, 4, 156);
}
