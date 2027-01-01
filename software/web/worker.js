// Runs the core and the cartridge away from the page, so that a stuck
// cartridge never freezes it. "busy" and "idle" surround every call into the
// cartridge: the page uses them as a watchdog.
import { loadConsole, madeWith, WIDTH, HEIGHT } from "./console.js";
import { Pace } from "./pace.js";

// Players 1 and 2, then 3 and 4.
let buttons = [0, 0];
// Buttons that went down since the last frame: a click can begin and end between two of them.
let tapped = [0, 0];
// Movements add up until a frame takes them.
let mouse = { x: -1, y: -1, dx: 0, dy: 0, held: false };
// What each player holds.
let devices = ["keyboard", "gamepad", "gamepad", "gamepad"];
let giveSave;
const playerSave = new Promise((resolve) => (giveSave = resolve));
// The player stopped the game for a moment: no frame is played, and the game does not know it.
let paused = false;

/** `held` is given in a real game: the frame, and what the player does. */
const guarded = async (place, call, held) => {
  postMessage({ type: "busy", place, held });
  const result = await call();
  postMessage({ type: "idle" });
  return result;
};

async function start({ core, cart, script, frames, canvas, state, saveAt, speaker, counted, live, load, languages }) {
  const onLog = (text) => postMessage({ type: "log", text });
  const onSave = (bytes) => postMessage({ type: "save", bytes });
  const console_ = await guarded("loading", () => loadConsole(core, cart, onLog, onSave, counted)).catch(async (error) => {
    const version = await madeWith(cart);
    throw version ? new Error(`${error.message ?? error} (made with Fablecart ${version})`) : error;
  });
  // The page knows where the save of this game is.
  postMessage({ type: "card", card: console_.card });
  const save = await playerSave;
  // A replay is the same for everybody: only its script says who plays.
  const replays = frames > 0 || live > 0;
  if (replays) console_.loadScript(script);
  const [seed] = crypto.getRandomValues(new Uint32Array(1));
  await guarded("init", () => console_.init(save, replays ? {} : { languages, devices, seed }));
  postMessage({ type: "conditions", language: console_.language, seed });
  const context = canvas.getContext("2d");
  const show = () => context.putImageData(new ImageData(console_.pixels(), WIDTH, HEIGHT), 0, 0);

  if (frames > 0) {
    // Test mode: scheduled inputs, no pacing, one hash per frame.
    const hashes = [];
    const points = [];
    const times = [];
    /** Turns of each frame: more than one when its work is above the limit. */
    const turns = [];
    const passTurns = () => {
      const waiting = console_.waiting();
      for (let i = 0; i < waiting; i++) console_.wait();
      return waiting + 1;
    };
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
      await guarded(`update, frame ${frame}`, () => console_.scriptFrame());
      // The hash needs the picture: drawing it is part of the time.
      hashes.push(console_.hash());
      const spent = performance.now() - begin;
      slowest = Math.max(slowest, spent);
      busy += spent;
      points.push(console_.points);
      turns.push(passTurns());
      times.push(spent);
    }
    const total = performance.now() - started;
    if (saved) {
      // Goes back in time and plays the same inputs again.
      const begin = performance.now();
      await guarded("loading the state", () => console_.load(saved));
      timing.load = performance.now() - begin;
      for (let frame = saveAt; frame < frames; frame++) {
        await guarded(`replay, frame ${frame}`, () => console_.scriptFrame());
        replayed.push(console_.hash());
        passTurns();
      }
    }
    show();
    postMessage({ type: "done", hashes, points, turns, fullLoad: console_.fullLoad, times, replayed, saved, timing, total, slowest, average: busy / hashes.length });
    return;
  }

  /** What the player does for one frame. Parts of a pixel wait for the next one. */
  const takeInputs = () => {
    const wanted = console_.wantsMouse();
    const [dx, dy] = wanted ? [Math.trunc(mouse.dx), Math.trunc(mouse.dy)] : [0, 0];
    const inputs = { frame: console_.frameNumber, buttons: buttons.map((mask, i) => (mask | tapped[i]) >>> 0), mouse: { ...mouse, dx, dy }, wanted, devices };
    tapped = [0, 0];
    mouse = { ...mouse, dx: wanted ? mouse.dx - dx : 0, dy: wanted ? mouse.dy - dy : 0 };
    return inputs;
  };
  let wanted = false;
  tapped = [0, 0];
  const pace = new Pace();
  let before;
  let started = false;
  // Loads of the last second, for the author who asked to see them.
  let loads = [];
  const weigh = () => {
    if (!load) return;
    loads.push((console_.points * 100) / console_.fullLoad);
    if (loads.length < 60) return;
    postMessage({ type: "load", average: loads.reduce((a, b) => a + b, 0) / loads.length, heaviest: Math.max(...loads), over: loads.filter((l) => l > 100).length });
    loads = [];
  };
  // Replays inputs at normal speed, picture and sound included, to measure what a player would see.
  const seen = live > 0 ? { times: [], shows: [], shown: [], upTo: [] } : undefined;
  /** `now` is the time of the picture of the screen, more regular than the time of this call. */
  const loop = async (now) => {
    if (paused) {
      // The time that passes meanwhile is not caught up.
      before = undefined;
      requestAnimationFrame(next);
      return;
    }
    const ready = before === undefined ? 1 : pace.frames(now - before);
    before = now;
    let changed = false;
    for (let i = 0; i < ready; i++) {
      if (console_.waiting() > 0) {
        console_.wait();
        const sound = console_.sound();
        speaker?.postMessage(sound, [sound.buffer]);
        continue;
      }
      changed = true;
      if (seen) {
        const begin = performance.now();
        await guarded(`update, frame ${console_.frameNumber}`, () => console_.scriptFrame());
        seen.times.push(performance.now() - begin);
        const sound = console_.sound();
        speaker?.postMessage(sound, [sound.buffer]);
        continue;
      }
      const held = takeInputs();
      await guarded(`update, frame ${held.frame}`, () => console_.frame(held.buttons, held.mouse, held.devices), held);
      weigh();
      if (console_.wantsMouse() !== wanted) {
        wanted = !wanted;
        postMessage({ type: "capture", wanted });
      }
      const sound = console_.sound();
      speaker?.postMessage(sound, [sound.buffer]);
    }
    // Only the last frame is drawn: a computer that is late does not build the pictures that nobody sees.
    if (changed) {
      const begin = performance.now();
      show();
      seen?.shows.push(performance.now() - begin);
      seen?.shown.push(now);
      // The number of frames computed so far: which ones a picture ends.
      seen?.upTo.push(seen.times.length);
      if (!started) postMessage({ type: "started" });
      started = true;
    }
    if (seen?.times.length >= live) return postMessage({ type: "seen", ...seen, followsScreen: pace.followsScreen });
    requestAnimationFrame(next);
  };
  const next = (now) => loop(now).catch(fail);
  requestAnimationFrame(next);
}

const fail = (error) => postMessage({ type: "error", message: String(error.message ?? error) });

onmessage = ({ data }) => {
  if (data.type === "start") start(data).catch(fail);
  if (data.type === "saved") giveSave(data.bytes);
  if (data.type === "buttons") {
    buttons = data.buttons;
    tapped = tapped.map((mask, i) => mask | buttons[i]);
  }
  if (data.type === "devices") devices = data.devices;
  if (data.type === "pause") paused = true;
  if (data.type === "resume") {
    paused = false;
    // What was pressed or moved before the pause is forgotten.
    tapped = [...buttons];
    mouse = { ...mouse, dx: 0, dy: 0 };
  }
  if (data.type === "mouse") mouse = { ...data.mouse, dx: mouse.dx + data.mouse.dx, dy: mouse.dy + data.mouse.dy };
};
