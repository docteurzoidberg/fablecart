import { playSound } from "cart-sdk";

export function init(): void {}

export function update(): void {
  playSound("loud", { note: "H4" });
}
