// Speed of TypeScript: the same kind of trials as `src/lib.rs`, for what only a script does.
// `build.sh` writes `trials.ts` from a list.
import { frame, random } from "cart-sdk";
import { trialFrames, trials } from "./trials.ts";

interface Thing {
  x: number;
  y: number;
  vx: number;
  vy: number;
}

const things: Thing[] = Array.from({ length: 1000 }, () => ({ x: random(320), y: random(240), vx: random(5) - 2, vy: random(5) - 2 }));
const numbers: number[] = Array.from({ length: 4096 }, () => random(4096));
const bytes = new Uint8Array(65536).map((_, i) => i * 7);
let kept = 0;

const step = (x: number): number => (x + 1) & 0xffff;

const work: Record<string, (times: number) => void> = {
  ts_empty() {},
  ts_loop(times) {
    let x = kept;
    for (let i = 0; i < times; i++) x = (x + i * 3) & 0xffff;
    kept = x;
  },
  ts_floats(times) {
    let x = 1.5;
    for (let i = 0; i < times; i++) x = (x + i) * 0.5;
    kept = Math.floor(x) & 0xffff;
  },
  ts_calls(times) {
    let x = kept;
    for (let i = 0; i < times; i++) x = step(x);
    kept = x;
  },
  ts_numbers(times) {
    let x = 0;
    for (let i = 0; i < times; i++) x = numbers[(x + i) & 4095];
    kept = x;
  },
  ts_bytes(times) {
    let x = 0;
    for (let i = 0; i < times; i++) x = (x + bytes[(i * 257) & 0xffff]) & 0xffff;
    kept = x;
  },
  ts_objects(times) {
    for (let i = 0; i < times; i++) {
      const thing = things[i % 1000];
      thing.x += thing.vx;
      thing.y += thing.vy;
      if (thing.x < 0 || thing.x > 320) thing.vx = -thing.vx;
      if (thing.y < 0 || thing.y > 240) thing.vy = -thing.vy;
    }
  },
  ts_new_objects(times) {
    const made: Thing[] = [];
    for (let i = 0; i < times; i++) made.push({ x: i, y: i, vx: 1, vy: 1 });
    kept = made.length;
  },
  ts_text(times) {
    let length = 0;
    for (let i = 0; i < times; i++) length += `score ${i}`.length;
    kept = length;
  },
};

export function init(): void {}

export function update(): void {
  const trial = trials[Math.floor(frame() / trialFrames)];
  if (trial) work[trial.name](trial.times);
}
