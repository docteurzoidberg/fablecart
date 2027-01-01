// Page: loads files, forwards the keyboard, and stops cartridges that hang.
// ?cart=NAME plays; adding &frames=N&inputs=FILE replays and reports hashes.
// &listen=SECONDS plays, then reports how the sound went.
// &live=N&inputs=FILE replays N frames at normal speed, picture and sound included, then reports when each picture was shown.
// &record=1 sends the buttons of the player to the server of `fablecart play`.
// &persist=1 keeps the save of the player in a replay too: it otherwise starts from nothing.
// &load=1 shows the load of the last second under the picture: 100 % is what a small computer can do.
// &uncounted=1 does not count the work of the game, to measure what counting costs.
// &view=site shows the picture alone, for a page that opens this one in a frame. &lang=fr chooses the language of the texts for the players,
// and of the game when it has it. Without it, the game follows the browser.
// &state=URL starts from a save state, &save=N saves at frame N, then goes back to it.
import { openFullscreen } from "./whole-screen.js";
import { KEYS, allButtons, describe, heldDevices } from "./gamepads.js";
import { openMouse } from "./mouse.js";
import { openPause } from "./pause.js";
import { openRecorder } from "./recorder.js";
import { openSpeaker } from "./speaker.js";
import { textsOf } from "./texts.js";

// The count of the work of a game stops it much earlier, except when the time goes to what the count sees badly.
const WATCHDOG_MS = 10_000;

const query = new URLSearchParams(location.search);
const cartName = query.get("cart") ?? "shooter";
const frames = Number(query.get("frames") ?? 0);
const listen = Number(query.get("listen") ?? 0);
const live = Number(query.get("live") ?? 0);
const forAuthor = query.has("record") || frames > 0 || listen > 0 || live > 0;
const status = document.querySelector("#status");
const log = document.querySelector("#log");
const picture = document.querySelector("canvas");
const weight = document.querySelector("#load");
const texts = textsOf(query.get("lang"));
document.documentElement.lang = texts === textsOf("en") ? "en" : query.get("lang");
for (const [place, text] of [["#hint", texts.mouse], ["#stop", texts.pause], ["#fullscreen", texts.fullscreen], ["#pause strong", texts.paused], ["#pause span", texts.resume]]) {
  document.querySelector(place).textContent = text;
}

// Links are shared: a page never loads a game from somewhere else.
const load = async (path) => {
  const url = new URL(path, location.href);
  if (url.origin !== location.origin) throw new Error(`${url.host}: games come from this site only`);
  // Asks the server whether the kept copy is still the right one: a new page must not get an old game.
  const response = await fetch(url, { cache: "no-cache" });
  if (!response.ok) throw new Error(`${url.pathname}: ${response.status}`);
  return response;
};

// In test mode the result goes back to the test server.
const report = (result) => {
  status.textContent = result.message;
  status.className = result.ok ? "ok" : "error";
  // Written by start.js, for the page that shows this one.
  if (!result.ok) window.fablecart?.stopped(result.message);
  if (frames > 0 || listen > 0 || live > 0) {
    fetch("/result", { method: "POST", body: JSON.stringify({ cart: cartName, agent: navigator.userAgent, ...result }) });
  }
};

try {
  const [core, cart, script, state] = await Promise.all([
    load(new URL("carts/console_core.wasm", import.meta.url)).then((r) => r.arrayBuffer()),
    load(cartName.endsWith(".wasm") ? cartName : `carts/${cartName}.wasm`).then((r) => r.arrayBuffer()),
    query.has("inputs") ? load(`/tests/${query.get("inputs")}`).then((r) => r.text()) : "",
    query.has("state") ? load(query.get("state")).then((r) => r.arrayBuffer()) : undefined,
  ]);
  const worker = new Worker(new URL("worker.js", import.meta.url), { type: "module" });
  const recorder = query.has("record") ? openRecorder() : undefined;
  const pads = () => (navigator.getGamepads?.() ?? []).filter((pad) => pad?.connected);
  let watchdog;
  let players = 1;
  let debug = false;
  let mouse;
  let pause;
  // Replays give the same result everywhere: they ignore the save of this browser.
  const persistent = (frames === 0 && listen === 0 && live === 0) || query.has("persist");
  let place;
  let playerSave = null;
  // Private windows and full disks refuse to store: the game goes on without.
  const store = (action) => {
    try {
      return action();
    } catch (error) {
      log.textContent += `the save of this game cannot be kept: ${error.message}\n`;
      return null;
    }
  };
  const base64 = (bytes) => btoa(Array.from(bytes, (byte) => String.fromCharCode(byte)).join(""));
  const welcome = (card) => {
    players = card.players;
    debug = card.debug;
    if (card.mouse) mouse = openMouse(picture, { onMove, onButtons: (mask) => ((clicks = mask), update()), onWaiting, onLost: () => pause?.stop("player") });
    if (card.title) document.title = card.author ? `${card.title}, by ${card.author}` : card.title;
    if (card.icon) document.querySelector("link[rel=icon]").href = URL.createObjectURL(new Blob([card.icon], { type: "image/png" }));
    if (persistent && card.id) place = `fablecart:${card.id}`;
    // Before the save, which starts the game.
    showControls();
    playerSave = place ? store(() => localStorage.getItem(place)) : null;
    if (playerSave !== null) recorder?.found(playerSave);
    worker.postMessage({ type: "saved", bytes: playerSave === null ? undefined : Uint8Array.from(atob(playerSave), (c) => c.charCodeAt(0)) });
  };
  const stop = (message) => {
    clearTimeout(watchdog);
    worker.terminate();
    pause?.close();
    recorder?.stop(message);
    report({ ok: false, message });
  };
  const showControls = () => {
    worker.postMessage({ type: "devices", devices: heldDevices(pads(), players) });
    document.querySelector("#controls").textContent = describe(pads().length, players, mouse !== undefined, texts.controls);
  };
  worker.onmessage = ({ data }) => {
    if (data.type === "busy") {
      if (data.held) recorder?.hold(data.held.frame, data.held.buttons, data.held.mouse, data.held.wanted, data.held.devices);
      clearTimeout(watchdog);
      watchdog = setTimeout(() => stop(`timeout: the cartridge did not return from ${data.place}`), WATCHDOG_MS);
    } else if (data.type === "idle") {
      clearTimeout(watchdog);
    } else if (data.type === "started") {
      status.textContent = `running ${cartName}`;
      window.fablecart?.started();
      pause?.start();
    } else if (data.type === "card") {
      welcome(data.card);
    } else if (data.type === "conditions") {
      recorder?.speaks(data.language);
      recorder?.starts(data.seed);
    } else if (data.type === "capture") {
      mouse?.want(data.wanted);
    } else if (data.type === "save") {
      playerSave = base64(data.bytes);
      if (place) store(() => localStorage.setItem(place, playerSave));
    } else if (data.type === "log") {
      // These messages are for the author: they reach the browser of a player only when cart.txt says debug=yes.
      if (forAuthor) log.textContent += data.text;
      else if (debug) console.log(data.text.trimEnd());
    } else if (data.type === "error") {
      stop(`cartridge error: ${data.message}`);
    } else if (data.type === "load") {
      const heavy = data.over > 0 ? `, ${data.over} frames above 100 %` : "";
      weight.textContent = `load ${data.average.toFixed(0)} %, heaviest frame ${data.heaviest.toFixed(0)} %${heavy}`;
      weight.className = data.over > 0 ? "error" : "";
    } else if (data.type === "seen") {
      report({ ok: true, times: data.times, shows: data.shows, shown: data.shown, upTo: data.upTo, followsScreen: data.followsScreen, sound: audio.latest(), message: `${data.shown.length} pictures for ${data.times.length} frames` });
    } else if (data.type === "done") {
      const { hashes, points, turns, fullLoad, times, total, slowest, average, replayed, timing } = data;
      const saved = data.saved && base64(data.saved);
      report({ ok: true, hashes, points, turns, fullLoad, times, total, slowest, average, replayed, timing, saved, playerSave: playerSave === null ? null : atob(playerSave), message: `${hashes.length} frames in ${total.toFixed(0)} ms` });
      status.textContent += `, update ${average.toFixed(3)} ms on average, ${slowest.toFixed(1)} ms at worst`;
    }
  };
  worker.onerror = (event) => stop(`worker error: ${event.message ?? "a file of the page could not be loaded"}`);

  const audio = frames > 0 ? undefined : await openSpeaker(document.querySelector("#sound"), texts.silent, listen > 0);
  if (listen > 0) setTimeout(() => report({ ok: true, message: `listened for ${listen} s`, sound: audio.latest() }), listen * 1000);

  const canvas = picture.transferControlToOffscreen();
  worker.postMessage({ type: "start", core, cart, script, frames, live, canvas, state, counted: !query.has("uncounted"), load: query.has("load"), saveAt: query.has("save") ? Number(query.get("save")) : -1, speaker: audio?.port, languages: query.get("lang") ?? (navigator.languages ?? []).join(",") }, [canvas, ...(audio ? [audio.port] : [])]);
  openFullscreen(document.querySelector("#fullscreen"), document.querySelector("#frame"), picture);

  let keyboard = 0;
  let clicks = 0;
  let sent = "0,0";
  // Buttons held since the pause: the game does not see them before they are released.
  let ignored = [0, 0];
  /** What the game sees. */
  let seen = [0, 0];
  const onMove = (mouse) => worker.postMessage({ type: "mouse", mouse });
  let waiting = false;
  const showHint = () => (document.querySelector("#hint").hidden = !waiting || pause?.on === true);
  const onWaiting = (next) => ((waiting = next), showHint());
  const update = () => {
    const held = allButtons(keyboard | clicks, pads(), players);
    ignored = ignored.map((mask, i) => (mask & held[i]) >>> 0);
    const buttons = held.map((mask, i) => (mask & ~ignored[i]) >>> 0);
    if (pause?.on) {
      if (buttons.some((mask) => mask !== 0)) pause.press();
      return;
    }
    seen = buttons;
    if (String(buttons) !== sent) worker.postMessage({ type: "buttons", buttons });
    sent = String(buttons);
  };
  const set = (next) => {
    keyboard = next;
    update();
  };
  const release = () => (ignored = allButtons(keyboard | clicks, pads(), players));
  // A replay or a measure never stops.
  if (frames === 0 && listen === 0 && live === 0) {
    pause = openPause({
      panel: document.querySelector("#pause"), said: document.querySelector("#said"), button: document.querySelector("#stop"), fullscreen: document.querySelector("#fullscreen"),
      onStop() {
        worker.postMessage({ type: "pause" });
        release();
        showHint();
      },
      // Before the next frame: the game never sees that its mouse was away.
      beforeResume: async () => mouse?.takeBack(),
      onResume() {
        // What the player pressed to go on is not for the game.
        release();
        seen = [0, 0];
        worker.postMessage({ type: "buttons", buttons: [0, 0] });
        sent = "0,0";
        worker.postMessage({ type: "resume" });
        showHint();
      },
    });
  }
  // Browsers do not announce the buttons of a gamepad: they are read before each picture.
  const poll = () => {
    if (pads().length > 0) update();
    pause?.watch(seen);
    requestAnimationFrame(poll);
  };
  poll();
  addEventListener("gamepadconnected", showControls);
  addEventListener("gamepaddisconnected", () => (update(), showControls()));
  addEventListener("keydown", (event) => {
    if (event.code in KEYS) {
      event.preventDefault();
      set(keyboard | (1 << KEYS[event.code]));
    }
  });
  addEventListener("keyup", (event) => event.code in KEYS && set(keyboard & ~(1 << KEYS[event.code])));
  addEventListener("blur", () => set(0));
} catch (error) {
  report({ ok: false, message: String(error.message ?? error) });
}
