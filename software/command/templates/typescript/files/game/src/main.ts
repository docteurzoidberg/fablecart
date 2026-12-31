// A starting point: something to move, a sound, a value to watch. Replace it with the game.
import { WINDOW, button, buttonName, buttonPressed, clear, drawTo, frame, loadSounds, loadSprites, playSound, rect, sprite, text, usePalette, watch } from "cart-sdk";

const GROUND = 200;

// The feet of the hero.
let x = 160;
let y = GROUND;
let speed = 0;
let left = false;
let jumps = 0;
let jumpedAt = 0;

export function init(): void {
  loadSprites("sprites.txt");
  loadSounds("sounds.txt");
  usePalette("day");
  // The background keeps its content: it is painted once.
  clear(5);
  rect(0, GROUND, 320, 40, 6);
  rect(0, GROUND, 320, 4, 3);
}

export function update(): void {
  const direction = Number(button("right")) - Number(button("left"));
  if (direction !== 0) left = direction < 0;
  x = Math.min(312, Math.max(8, x + direction * 2));
  if (buttonPressed("a") && y === GROUND) {
    speed = -4;
    jumps++;
    jumpedAt = frame();
    playSound("jump");
  }
  speed += 0.2;
  y = Math.min(GROUND, y + speed);

  const picture = y < GROUND ? "hero.jump" : direction !== 0 ? "hero.walk" : "hero";
  sprite(picture, x, y, { origin: "bottom", flipX: left, since: jumpedAt });
  drawTo(WINDOW);
  clear(0);
  text(`Jumps: ${jumps}`, 4, 4, 1);
  // The names that this player reads: keys, or buttons of their gamepad.
  const help = `${buttonName("cross")}: move   ${buttonName("a")}: jump`;
  text(help, 160 - help.length * 2, 120, 1);

  watch("x", x);
  watch("jumps", jumps);
}
