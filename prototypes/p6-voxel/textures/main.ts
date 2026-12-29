// The balloon flight again, over cubes covered with the textures of sprites.txt. C shows them or not.
import { WINDOW, button, buttonPressed, clear, drawTo, frame, loadImage, loadSprites, planeBitmap, rect, setColor, sprite, text, unloadSprites } from "cart-sdk";
import { blocks, draw, height, landscape, project, scale, screenX, screenY } from "voxel";

const LAND = 1, BALLOON = 0, PLANE = 1, SKY = 100;
const BLACK = 1, WHITE = 2, RED = 3, YELLOW = 4;
const balloons: { x: number; y: number; taken: boolean }[] = [];
let x = 128, y = 128, z = 60, angle = 0, tilt = 0, lean = 0, score = 0, textured = true;

const radians = (degrees: number) => (degrees * Math.PI) / 180;

export function init(): void {
  [0x101018, 0xffffff, 0xd83a4a, 0xffd24a, 0xa02030].forEach((rgb, i) => setColor(BLACK + i, rgb));
  loadImage(BALLOON, ["..3333..", ".332333.", "33233335", "33233335", "33333355", ".333355.", "..3355..", "...55...", "...11...", "...44..."]);
  loadImage(PLANE, [
    "...........22...........", "...........22...........", "..........2222..........", "2222222222222222222222222".slice(1), "3333333332222223333333333".slice(1),
    ".........222222.........", "..........2222..........", ".......3333333333.......",
  ]);
  for (let line = 0; line < 240; line++) {
    const step = Math.min(31, line >> 2);
    setColor(SKY + step, ((70 + step * 5) << 16) | ((130 + step * 3) << 8) | (215 + step));
    rect(0, line, 320, 1, SKY + step);
  }
  loadSprites("sprites.txt");
  landscape(7, 40);
  blocks(4);
  planeBitmap(LAND);
  for (let i = 0; i < 12; i++) {
    const turn = radians(i * 30);
    balloons.push({ x: 128 + Math.sin(turn) * (60 + (i % 3) * 25), y: 128 - Math.cos(turn) * (60 + (i % 3) * 25), taken: false });
  }
}

export function update(): void {
  if (buttonPressed("b")) {
    textured = !textured;
    if (textured) loadSprites("sprites.txt");
    else unloadSprites("sprites.txt");
  }
  const turn = Number(button("right")) - Number(button("left"));
  const climb = Number(button("down")) - Number(button("up"));
  lean += (turn - lean) * 0.1;
  tilt += (climb - tilt) * 0.1;
  angle += lean * 1.5;
  const speed = button("a") ? 1.2 : 0.6;
  x += Math.sin(radians(angle)) * speed;
  y -= Math.cos(radians(angle)) * speed;
  z = Math.min(90, Math.max(height(x, y) + 6, z + tilt * 0.6));

  drawTo(LAND);
  draw(x, y, z, angle, 90 + tilt * 30, 220);

  for (const balloon of balloons) {
    if (balloon.taken) continue;
    const top = height(balloon.x, balloon.y) + 14 + Math.sin(frame() / 30 + balloon.x) * 2;
    if (!project(balloon.x, balloon.y, top)) continue;
    const size = scale();
    if (size > 8 && Math.abs(screenX() - 160) < 90 && Math.abs(screenY() - 140) < 90) {
      balloon.taken = true;
      score++;
    } else sprite(BALLOON, screenX() - 4, screenY() - 5, { priority: LAND, zoom: size * 0.8 });
  }
  sprite(PLANE, 148, 150 - tilt * 10, { angle: lean * 25, zoom: 1.5 });

  drawTo(WINDOW);
  clear(0);
  rect(0, 0, 320, 9, BLACK);
  text(`BALLOONS ${score}/${balloons.length}`, 4, 2, YELLOW);
  text(`ALTITUDE ${Math.round(z)}`, 90, 2, WHITE);
  text(`X FASTER  C ${textured ? "PLAIN" : "TEXTURES"}`, 236, 2, score === balloons.length ? RED : WHITE);
}
