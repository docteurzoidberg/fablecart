// Sound: twelve effects to play, and two songs whose notes go by. Everything that is heard is written in sounds.txt.
import {
  WINDOW, button, buttonPressed, clear, color, drawTo, frame, loadSounds, loadSprites, loadWav, playMusic, playSound, rect, stopMusic, stopSound, text,
  tuneSound, usePalette, watch,
} from "cart-sdk";
import { SONGS, type Note } from "./score.ts";

const SOUNDS = ["coin", "jump", "shoot", "hit", "explosion", "power", "alarm", "laser", "organ", "pluck", "snare", "engine"];
const PLAYLIST = ["theme", "calm", ""];
const COLUMNS = 4;
/** The song goes through a window of this size, from right to left. A note is heard when it reaches the line. */
const ROLL = { x: 8, y: 116, width: 304, height: 98 }, LINE = 64, STEP = 8;

let chosen = 0;
let song = 0, songStart = 0;
let engine = 0, speed = 0;
const light = SOUNDS.map(() => 0);

export function init(): void {
  loadSprites("sprites.txt");
  usePalette("room");
  ["kick", "snare", "pluck"].forEach((name, sample) => loadWav(sample, `assets/sounds/${name}.wav`));
  loadSounds("sounds.txt");
  startSong();
}

function startSong(): void {
  songStart = frame();
  if (PLAYLIST[song]) playMusic(PLAYLIST[song]!);
  else stopMusic();
}

function choose(): void {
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
  // One sound, tuned while the button is held.
  speed = Math.min(1, speed + 0.01);
  if (button("a") && name === "engine") {
    tuneSound(engine, { note: 33 + speed * 24 });
    light[chosen] = 12;
  } else {
    stopSound(engine);
    engine = speed = 0;
  }
}

function drawPads(): void {
  SOUNDS.forEach((name, index) => {
    const x = 10 + (index % COLUMNS) * 76, y = 26 + Math.floor(index / COLUMNS) * 27;
    const lit = light[index]! > 0;
    if (index === chosen) rect(x - 2, y - 2, 76, 26, color("frame"));
    rect(x, y, 72, 22, color(lit ? "lit" : "pad"));
    text(name.toUpperCase(), x + 36 - name.length * 2, y + 9, color(lit ? "black" : "ink"));
    light[index] = Math.max(0, light[index]! - 1);
  });
}

function drawRoll(): void {
  rect(ROLL.x, ROLL.y, ROLL.width, ROLL.height, color("roll"));
  const playing = SONGS[PLAYLIST[song]!];
  if (!playing) return text("SILENCE. C STARTS THE SONGS AGAIN.", 92, ROLL.y + 46, color("dim"));

  // 4 steps per beat.
  const now = ((frame() - songStart) * playing.tempo * 4) / 3600;
  const lane = ROLL.height / playing.tracks.length;
  playing.tracks.forEach((track, index) => {
    const top = ROLL.y + index * lane, bright = color(`t${index}`);
    if (index) rect(ROLL.x, top, ROLL.width, 1, color("line"));
    const pitches = track.notes.map((note) => note[2]);
    const low = Math.min(...pitches), range = Math.max(1, Math.max(...pitches) - low);
    let heard = false;
    const show = ([step, length, note]: Note, turn: number) => {
      const from = LINE + (step + turn * playing.steps - now) * STEP, to = from + length * STEP - 1;
      const left = Math.max(ROLL.x, from), right = Math.min(ROLL.x + ROLL.width, to);
      if (turn < 0 || right <= left) return;
      const current = from <= LINE && to > LINE;
      heard ||= current;
      const y = top + 2 + (1 - (note - low) / range) * (lane - 6);
      rect(left, y, right - left, 3, current ? color("ink") : from > LINE ? bright + 1 : bright);
    };
    const turn = Math.floor(now / playing.steps);
    for (const note of track.notes) for (const t of [turn - 1, turn, turn + 1]) show(note, t);
    rect(ROLL.x, top + 1, 32, lane - 1, color(heard ? "pad" : "roll"));
    text(track.name.toUpperCase(), ROLL.x + 3, top + lane / 2 - 2, heard ? bright : color("dim"));
  });
  rect(LINE, ROLL.y, 1, ROLL.height, color("frame"));
}

export function update(): void {
  choose();
  play();
  if (buttonPressed("b")) {
    song = (song + 1) % PLAYLIST.length;
    startSong();
  }
  clear(color("black"));
  drawPads();
  drawRoll();
  drawTo(WINDOW);
  clear(0);
  text("SOUND ROOM", 8, 5, color("lit"), { zoom: 2 });
  text(`SONG: ${(PLAYLIST[song] || "none").toUpperCase()}`, 260, 8, color("ink"));
  text("ARROWS: CHOOSE    X: PLAY (HOLD FOR THE ENGINE)    C: NEXT SONG", 34, 225, color("dim"));
  watch("song", song);
  watch("chosen", chosen);
}
