import { frame } from "cart-sdk";
import { hurt, type Enemy } from "./enemy.ts";

const enemies: Enemy[] = [{ life: 3 }];

export function init(): void {}

export function update(): void {
  const target = enemies[frame() < 5 ? 0 : 1] as Enemy;
  hurt(target, 1);
}
