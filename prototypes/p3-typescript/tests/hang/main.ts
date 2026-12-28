import { frame } from "cart-sdk";

export function init(): void {}

export function update(): void {
  while (frame() === 10) {}
}
