// The pace of the page on several screens, without a browser: node pace.mjs
import { Pace } from "../web/pace.js";

let failed = 0;
const check = (name, good, detail) => {
  console.log(`${good ? "PASS" : "FAIL"} ${name}${good ? "" : `: ${detail}`}`);
  if (!good) failed++;
};
const play = (rate, pictures, shake) => {
  const pace = new Pace();
  let before = 0;
  return Array.from({ length: pictures }, (_, i) => {
    const at = shake(((i + 1) * 1000) / rate, i);
    const ready = pace.frames(at - before);
    before = at;
    return ready;
  });
};
const sum = (list) => list.reduce((a, b) => a + b, 0);
const SHAKES = { exact: (t) => t, late: (t, i) => t + (i % 7) * 0.4, "rounded to 1 ms": (t) => Math.round(t) };

for (const [name, shake] of Object.entries(SHAKES)) {
  for (const rate of [59.9, 60, 60.2]) {
    const uneven = play(rate, 6000, shake).slice(100).filter((n) => n !== 1).length;
    check(`${rate} Hz, ${name}: one frame for each picture`, uneven === 0, `${uneven} pictures without a new frame, or with two`);
  }
  for (const rate of [30, 50, 59, 75, 120, 144]) {
    const frames = sum(play(rate, rate * 100, shake));
    check(`${rate} Hz, ${name}: the game keeps its speed`, Math.abs(frames - 6000) <= 10, `${frames} frames in 100 s`);
  }
}
const pace = new Pace();
check("a long stop is not caught up", pace.frames(10_000) === 4 && pace.frames(1) === 0, "too many frames");
process.exit(failed ? 1 : 0);
