import { frame, loadSounds, playSound } from "cart-sdk";

export function init(): void {
  loadSounds("sounds.txt");
}

export function update(): void {
  if (frame() === 5) playSound("lood");
}
