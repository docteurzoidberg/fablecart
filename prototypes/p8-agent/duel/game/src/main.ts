// Two players on one screen, one gamepad each or one on the keyboard. The longest exchange is kept for the next time.
import {
  WINDOW, type Player, button, buttonPressed, clear, drawTo, load, loadSounds, loadSprites, playSound, random, rect, save, sprite, text, usePalette,
  watch,
} from "cart-sdk";

const REACH = 16;
const COLORS = [undefined, "red", "gold"];
const sides = [
  { player: 1 as Player, x: 16, y: 120, score: 0, colors: 0 },
  { player: 2 as Player, x: 304, y: 120, score: 0, colors: 1 },
];
const ball = { x: 160, y: 120, dx: 0, dy: 0 };
let exchange = 0;
let best = 0;

export function init(): void {
  loadSounds("sounds.txt");
  loadSprites("sprites.txt");
  usePalette("court");
  best = load<{ best: number }>()?.best ?? 0;
  for (let y = 4; y < 240; y += 16) rect(159, y, 2, 8, 8);
}

function serve(direction: number): void {
  Object.assign(ball, { x: 160, y: 120, dx: direction * 2, dy: (random(5) - 2) / 2 });
  exchange = 0;
}

function lost(side: (typeof sides)[number], other: (typeof sides)[number]): void {
  other.score++;
  playSound("out");
  Object.assign(ball, { x: 160, y: 120, dx: 0, dy: 0 });
  if (exchange > best) {
    best = exchange;
    save({ best });
  }
}

export function update(): void {
  for (const side of sides) {
    // L and R go faster.
    const speed = button("l", side.player) || button("r", side.player) ? 5 : 3;
    side.y += (Number(button("down", side.player)) - Number(button("up", side.player))) * speed;
    side.y = Math.max(REACH, Math.min(240 - REACH, side.y));
    if (buttonPressed("x", side.player) || buttonPressed("y", side.player)) side.colors = (side.colors + 1) % COLORS.length;
    if (ball.dx === 0 && buttonPressed("a", side.player)) serve(side.x < 160 ? 1 : -1);

    const near = Math.abs(ball.x - side.x) < 8 && Math.abs(ball.y - side.y) < REACH + 4;
    const coming = ball.dx < 0 === side.x < 160;
    if (ball.dx !== 0 && near && coming) {
      ball.dx = Math.max(-6, Math.min(6, -ball.dx * 1.05));
      ball.dy += (ball.y - side.y) / 8;
      exchange++;
      playSound("hit");
    }
  }
  ball.x += ball.dx;
  ball.y += ball.dy;
  if (ball.y < 4 || ball.y > 236) {
    ball.dy = Math.abs(ball.dy) * (ball.y < 4 ? 1 : -1);
    ball.y = ball.y < 4 ? 4 : 236;
  }
  if (ball.x < 0) lost(sides[0], sides[1]);
  if (ball.x > 320) lost(sides[1], sides[0]);

  for (const side of sides) sprite("paddle", side.x, side.y, { origin: "center", flipX: side.x > 160, colors: COLORS[side.colors] });
  sprite("ball.spin", ball.x, ball.y, { origin: "center" });
  drawTo(WINDOW);
  clear(0);
  text(`${sides[0].score}`, 140, 8, 1);
  text(`${sides[1].score}`, 178, 8, 1);
  text(`EXCHANGE ${exchange}   BEST ${best}`, 4, 230, 7);
  if (ball.dx === 0) text("A: SERVE   UP, DOWN: MOVE   L, R: FASTER   X: COLOR", 60, 60, 1);
  watch("exchange", exchange);
  watch("best", best);
  watch("score", sides[0].score * 100 + sides[1].score);
}
