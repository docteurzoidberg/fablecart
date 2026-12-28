// Page: loads files, forwards the keyboard, and stops cartridges that hang.
// ?cart=NAME plays; adding &frames=N&inputs=FILE replays and reports hashes.
// &listen=SECONDS plays, then reports how the sound went.
// &record=1 sends the buttons of the player to the server of `console play`.
// &state=URL starts from a save state, &save=N saves at frame N, then goes back to it.
import { openRecorder } from "./recorder.js";
import { openSpeaker } from "./speaker.js";

const WATCHDOG_MS = 2000;
const KEYS = { ArrowLeft: 0, ArrowRight: 1, ArrowUp: 2, ArrowDown: 3, KeyX: 4, KeyC: 5, Enter: 6, ShiftRight: 7 };

const query = new URLSearchParams(location.search);
const cartName = query.get("cart") ?? "shooter";
const frames = Number(query.get("frames") ?? 0);
const listen = Number(query.get("listen") ?? 0);
const status = document.querySelector("#status");
const log = document.querySelector("#log");

// Links are shared: a page never loads a game from somewhere else.
const load = async (path) => {
  const url = new URL(path, location.href);
  if (url.origin !== location.origin) throw new Error(`${url.host}: games come from this site only`);
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url.pathname}: ${response.status}`);
  return response;
};

// In test mode the result goes back to the test server.
const report = (result) => {
  status.textContent = result.message;
  status.className = result.ok ? "ok" : "error";
  if (frames > 0 || listen > 0) {
    fetch("/result", { method: "POST", body: JSON.stringify({ cart: cartName, agent: navigator.userAgent, ...result }) });
  }
};

try {
  const [core, cart, script, state] = await Promise.all([
    load("carts/console_core.wasm").then((r) => r.arrayBuffer()),
    load(cartName.endsWith(".wasm") ? cartName : `carts/${cartName}.wasm`).then((r) => r.arrayBuffer()),
    query.has("inputs") ? load(`/tests/${query.get("inputs")}`).then((r) => r.text()) : "",
    query.has("state") ? load(query.get("state")).then((r) => r.arrayBuffer()) : undefined,
  ]);
  const worker = new Worker("worker.js", { type: "module" });
  const recorder = query.has("record") ? openRecorder() : undefined;
  let watchdog;
  const stop = (message) => {
    clearTimeout(watchdog);
    worker.terminate();
    recorder?.stop(message);
    report({ ok: false, message });
  };
  worker.onmessage = ({ data }) => {
    if (data.type === "busy") {
      if (data.held) recorder?.hold(data.held.frame, data.held.buttons);
      clearTimeout(watchdog);
      watchdog = setTimeout(() => stop(`timeout: the cartridge did not return from ${data.place}`), WATCHDOG_MS);
    } else if (data.type === "idle") {
      clearTimeout(watchdog);
    } else if (data.type === "log") {
      log.textContent += data.text;
    } else if (data.type === "error") {
      stop(`cartridge error: ${data.message}`);
    } else if (data.type === "done") {
      const { hashes, total, slowest, average, replayed, timing } = data;
      const saved = data.saved && btoa(Array.from(data.saved, (byte) => String.fromCharCode(byte)).join(""));
      report({ ok: true, hashes, total, slowest, average, replayed, timing, saved, message: `${hashes.length} frames in ${total.toFixed(0)} ms` });
      status.textContent += `, update ${average.toFixed(3)} ms on average, ${slowest.toFixed(1)} ms at worst`;
    }
  };
  worker.onerror = (event) => stop(`worker error: ${event.message}`);

  const audio = frames > 0 ? undefined : await openSpeaker(document.querySelector("#sound"));
  if (listen > 0) setTimeout(() => report({ ok: true, message: `listened for ${listen} s`, sound: audio.latest() }), listen * 1000);

  const canvas = document.querySelector("canvas").transferControlToOffscreen();
  worker.postMessage({ type: "start", core, cart, script, frames, canvas, state, saveAt: query.has("save") ? Number(query.get("save")) : -1, speaker: audio?.port }, [canvas, ...(audio ? [audio.port] : [])]);
  status.textContent = `running ${cartName}`;

  let buttons = 0;
  const set = (next) => {
    if (next !== buttons) worker.postMessage({ type: "buttons", buttons: (buttons = next) });
  };
  addEventListener("keydown", (event) => {
    if (event.code in KEYS) {
      event.preventDefault();
      set(buttons | (1 << KEYS[event.code]));
    }
  });
  addEventListener("keyup", (event) => event.code in KEYS && set(buttons & ~(1 << KEYS[event.code])));
  addEventListener("blur", () => set(0));
} catch (error) {
  report({ ok: false, message: String(error.message ?? error) });
}
