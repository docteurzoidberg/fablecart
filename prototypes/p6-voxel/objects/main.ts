// Objects made of cubes over a landscape: they turn, hide behind hills, flash and burst.
import { WINDOW, buttonPressed, clear, color, drawTo, frame, loadSprites, planeBitmap, random, rect, setColor, text, usePalette, watch } from "cart-sdk";
import { blocks, draw, drawCube, drawModel, height, landscape } from "voxel";

const LAND = 1;
type Piece = { x: number; y: number; z: number; dx: number; dy: number; dz: number; color: number };
// Of the pieces of an explosion.
let metals: number[] = [];
let pieces: Piece[] = [];
let hit = -1000;

export function init(): void {
  loadSprites("sprites.txt");
  usePalette("day");
  for (let line = 0; line < 240; line++) {
    setColor(200 + (line >> 3), 0x5aa0e0 + (line >> 3) * 0x040200);
    rect(0, line, 320, 1, 200 + (line >> 3));
  }
  landscape(7, 40);
  blocks(4);
  planeBitmap(LAND);
  metals = ["white", "red", "grey", "cyan", "orange"].map(color);
}

export function update(): void {
  const t = frame();
  if (buttonPressed("a")) {
    hit = t;
    for (let i = 0; i < 90; i++) {
      const push = () => random(200) / 100 - 1;
      pieces.push({ x: 128, y: 60, z: 52, dx: push() * 0.7, dy: push() * 0.7, dz: push() * 0.7 + 0.5, color: metals[i % 5]! });
    }
  }
  drawTo(LAND);
  draw(128, 128, 62, 0, 100, 240);
  for (let i = 0; i < 24; i++) {
    const x = 60 + ((i * 53) % 137), y = 30 + ((i * 31) % 80);
    drawModel("tree", x, y, height(x, y) + 3.5, { angle: i * 40 });
  }
  if (t - hit > 6 && t - hit < 120) {
    for (const p of pieces) drawCube((p.x += p.dx), (p.y += p.dy), (p.z += p.dz -= 0.03), 1.2, p.color);
  } else {
    pieces = t - hit > 6 ? [] : pieces;
    const flash = t - hit <= 6 ? color("light") : 0;
    drawModel("ship", 128, 60, 52, { size: 2.4, angle: t * 2, pitch: Math.sin(t / 30) * 20, roll: Math.sin(t / 20) * 30, flash });
  }
  // Goes through the hills, behind what is in front of it.
  drawModel("ship", 128 + Math.sin(t / 50) * 70, 40, 38, { size: 2, angle: 90 + Math.cos(t / 50) * 60 });
  // One that flies next to the camera, far from the start of the map.
  drawModel("ship", 128 + 14, 128 - 40, 50, { roll: Math.sin(t / 25) * 40 });
  watch("pieces", pieces.length);
  drawTo(WINDOW);
  clear(0);
  text("X: HIT", 4, 4, 156);
}
