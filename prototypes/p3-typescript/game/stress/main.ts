// 512 moving, bouncing sprites (the limit), out of 1000 simulated ones.
import { clear, loadImage, random, sprite, text } from "cart-sdk";

interface Ball {
  x: number;
  y: number;
  vx: number;
  vy: number;
}

const balls: Ball[] = Array.from({ length: 1000 }, () => ({
  x: random(312),
  y: random(232),
  vx: (random(400) - 200) / 100,
  vy: (random(400) - 200) / 100,
}));

export function init(): void {
  loadImage(0, ["..zzzz..", ".zyyyyz.", "zyyyyyyz", "zyyyyyyz", "zyyyyyyz", "zyyyyyyz", ".zyyyyz.", "..zzzz.."]);
}

export function update(): void {
  clear(0);
  for (const ball of balls) {
    ball.x += ball.vx;
    ball.y += ball.vy;
    if (ball.x < 0 || ball.x > 312) ball.vx = -ball.vx;
    if (ball.y < 0 || ball.y > 232) ball.vy = -ball.vy;
    sprite(0, ball.x, ball.y);
  }
  text("1000 SPRITES", 4, 4, 255);
}
