// Runs the core and the cartridge away from the page, so that a stuck
// cartridge never freezes it. "busy" and "idle" surround every call into the
// cartridge: the page uses them as a watchdog.
import { loadConsole, WIDTH, HEIGHT } from "./console.js";

const FRAME = 1000 / 60;
// Players 1 and 2, then 3 and 4.
let buttons = [0, 0];
let giveSave;
const playerSave = new Promise((resolve) => (giveSave = resolve));

/** `held` is given in a real game: the frame, and its buttons. */
const guarded = async (place, call, held) => {
  postMessage({ type: "busy", place, held });
  const result = await call();
  postMessage({ type: "idle" });
  return result;
};

async function start({ core, cart, script, frames, canvas, state, saveAt, speaker }) {
  const onLog = (text) => postMessage({ type: "log", text });
  const onSave = (bytes) => postMessage({ type: "save", bytes });
  const console_ = await guarded("loading", () => loadConsole(core, cart, onLog, onSave));
  // The page knows where the save of this game is.
  postMessage({ type: "card", card: console_.card });
  const save = await playerSave;
  await guarded("init", () => console_.init(save));
  const context = canvas.getContext("2d");
  const show = () => context.putImageData(new ImageData(console_.pixels(), WIDTH, HEIGHT), 0, 0);

  if (frames > 0) {
    // Test mode: scheduled inputs, no pacing, one hash per frame.
    console_.loadScript(script);
    const hashes = [];
    const replayed = [];
    const timing = {};
    let saved;
    if (state) await guarded("loading the state", () => console_.load(state));
    const first = console_.frameNumber;
    let slowest = 0;
    let busy = 0;
    const started = performance.now();
    for (let frame = first; frame < frames; frame++) {
      if (frame === saveAt) {
        const begin = performance.now();
        saved = console_.save();
        timing.save = performance.now() - begin;
      }
      const begin = performance.now();
      await guarded(`update, frame ${frame}`, () => console_.frame(console_.scriptButtons(frame)));
      const spent = performance.now() - begin;
      slowest = Math.max(slowest, spent);
      busy += spent;
      hashes.push(console_.hash());
    }
    const total = performance.now() - started;
    if (saved) {
      // Goes back in time and plays the same inputs again.
      const begin = performance.now();
      await guarded("loading the state", () => console_.load(saved));
      timing.load = performance.now() - begin;
      for (let frame = saveAt; frame < frames; frame++) {
        await guarded(`replay, frame ${frame}`, () => console_.frame(console_.scriptButtons(frame)));
        replayed.push(console_.hash());
      }
    }
    show();
    postMessage({ type: "done", hashes, replayed, saved, timing, total, slowest, average: busy / hashes.length });
    return;
  }

  let next = performance.now();
  const loop = async () => {
    const now = performance.now();
    if (now - next > 250) next = now; // the tab was hidden: do not catch up
    let ran = false;
    while (next <= now) {
      const held = { frame: console_.frameNumber, buttons };
      await guarded(`update, frame ${held.frame}`, () => console_.frame(held.buttons), held);
      const sound = console_.sound();
      speaker?.postMessage(sound, [sound.buffer]);
      next += FRAME;
      ran = true;
    }
    if (ran) show();
    requestAnimationFrame(() => loop().catch(fail));
  };
  await loop();
}

const fail = (error) => postMessage({ type: "error", message: String(error.message ?? error) });

onmessage = ({ data }) => {
  if (data.type === "start") start(data).catch(fail);
  if (data.type === "saved") giveSave(data.bytes);
  if (data.type === "buttons") buttons = data.buttons;
};
