// Sound room: every kind of sound, two songs, and a flash to judge the delay.
import { WINDOW, button, buttonPressed, clear, drawTo, loadSounds, loadWav, playMusic, playSound, rect, setColor, stopMusic, stopSound, text, tuneSound } from "cart-sdk";

const SOUNDS = ["coin", "jump", "shoot", "hit", "explosion", "power", "alarm", "laser", "organ", "pluck", "snare", "engine"];
const SONGS = ["theme", "calm", ""];
const COLUMNS = 4;
const [BACK, PAD, LIT, INK, DIM, FRAME] = [1, 2, 3, 4, 5, 6];

let chosen = 0;
let song = 0;
let engine = 0;
let speed = 0;
const light = SOUNDS.map(() => 0);

export function init(): void {
  [0x000000, 0x14182b, 0x2a3354, 0xffd166, 0xf4f4f4, 0x8790b0, 0xef476f].forEach((rgb, index) => setColor(index, rgb));
  ["kick.wav", "snare.wav", "pluck.wav"].forEach((file, sample) => loadWav(sample, file));
  loadSounds("sounds.txt");
  playMusic(SONGS[song]!);
}

function move(): void {
  const column = chosen % COLUMNS;
  if (buttonPressed("right")) chosen += column === COLUMNS - 1 ? 1 - COLUMNS : 1;
  if (buttonPressed("left")) chosen += column === 0 ? COLUMNS - 1 : -1;
  if (buttonPressed("down")) chosen = (chosen + COLUMNS) % SOUNDS.length;
  if (buttonPressed("up")) chosen = (chosen + SOUNDS.length - COLUMNS) % SOUNDS.length;
}

function play(): void {
  const name = SOUNDS[chosen]!;
  if (buttonPressed("a")) {
    light[chosen] = 12;
    const sound = playSound(name, { pan: ((chosen % COLUMNS) - 1.5) * 40 });
    if (name === "engine") engine = sound;
  }
  if (!engine) return;
  // The engine goes faster while the button is held.
  speed = Math.min(1, speed + 0.01);
  if (button("a") && name === "engine") {
    tuneSound(engine, { note: 33 + speed * 24 });
    light[chosen] = 12;
  } else {
    stopSound(engine);
    engine = speed = 0;
  }
}

function nextSong(): void {
  song = (song + 1) % SONGS.length;
  if (SONGS[song]) playMusic(SONGS[song]!);
  else stopMusic();
}

function draw(): void {
  clear(BACK);
  SOUNDS.forEach((name, index) => {
    const x = 16 + (index % COLUMNS) * 74;
    const y = 52 + Math.floor(index / COLUMNS) * 46;
    const lit = light[index]! > 0;
    if (index === chosen) rect(x - 2, y - 2, 70, 40, FRAME);
    rect(x, y, 66, 36, lit ? LIT : PAD);
    text(name.toUpperCase(), x + 33 - name.length * 2, y + 15, lit ? BACK : INK);
    light[index] = Math.max(0, light[index]! - 1);
  });
  drawTo(WINDOW);
  clear(0);
  text("SOUND ROOM", 140, 12, INK);
  text(`SONG: ${(SONGS[song] || "none").toUpperCase()}`, 16, 32, LIT);
  text("ARROWS: CHOOSE   X: PLAY (HOLD FOR THE ENGINE)   C: NEXT SONG", 38, 208, DIM);
}

export function update(): void {
  move();
  play();
  if (buttonPressed("b")) nextSong();
  draw();
}
