// Mistakes on purpose: too loud at frame 10, too many voices at frame 100, then silence.
import { frame, loadSounds, playMusic, playSound, stopMusic, stopSound } from "cart-sdk";

const held: number[] = [];

export function init(): void {
  loadSounds("sounds.txt");
  playMusic("tick");
}

export function update(): void {
  if (frame() === 10) for (let i = 0; i < 4; i++) held.push(playSound("loud", { note: "C3" }));
  if (frame() === 100) {
    stopMusic();
    while (held.length < 16) held.push(playSound("loud", { note: "C3" }));
  }
  if (frame() === 110 && playSound("quiet") !== 0) throw new Error("a quiet sound took the place of a loud one");
  if (frame() === 120) playSound("boss", { note: 40.5 });
  if (frame() === 200) for (const sound of held) stopSound(sound);
}
