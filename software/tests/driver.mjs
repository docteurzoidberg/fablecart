// Drives a page of a browser without a window: real keys and clicks, and what the page shows. Shared by the tests of the page.
// CHROME must point to a Chrome or Chromium executable.
import { spawn } from "node:child_process";
import { existsSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";

const browsers = new Set();
export const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
/** Waits for `test` to give something. */
export const until = async (test) => {
  for (let tries = 0; tries < 100; tries++) {
    const value = await test();
    if (value) return value;
    await wait(100);
  }
  throw new Error("nothing happened in 10 s");
};

/** Opens a page, and returns functions to drive it. Its browser keeps its profile in `temp`. `ready` tells when it can be used. */
export async function openPage(temp, url, ready = "document.querySelector('#controls')?.textContent") {
  const profile = join(temp, "profile");
  rmSync(join(profile, "DevToolsActivePort"), { force: true });
  const chrome = spawn(process.env.CHROME, ["--headless", "--mute-audio", "--no-sandbox", `--user-data-dir=${profile}`, "--remote-debugging-port=0", "about:blank"], { stdio: "ignore" });
  browsers.add(chrome);
  chrome.once("exit", () => browsers.delete(chrome));
  const port = await until(() => existsSync(join(profile, "DevToolsActivePort")) && readFileSync(join(profile, "DevToolsActivePort"), "utf8").split("\n")[0]);
  const target = await until(async () => (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === "page"));
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve) => (socket.onopen = resolve));
  const waiting = new Map();
  socket.onmessage = ({ data }) => {
    const { id, result, error } = JSON.parse(data);
    if (!id) return;
    waiting.get(id).resolve(result ?? error);
    waiting.delete(id);
  };
  let last = 0;
  // Without this, a browser that stops leaves the test waiting forever.
  socket.onclose = () => waiting.forEach(({ reject }) => reject(new Error("the browser has stopped")));
  const send = (method, params = {}) => new Promise((resolve, reject) => {
    waiting.set(++last, { resolve, reject });
    socket.send(JSON.stringify({ id: last, method, params }));
  });
  const run = async (expression) => (await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true })).result?.value;
  const key = (type, code) => run(`dispatchEvent(new KeyboardEvent("${type}", { code: "${code}", cancelable: true }))`);
  await send("Page.enable");
  await send("Page.addScriptToEvaluateOnNewDocument", {
    source: `window.pad = { connected: true, axes: [0, 0], buttons: Array.from({ length: 17 }, () => ({ pressed: false, value: 0 })) };
             navigator.getGamepads = () => [window.pad, null, null, null];
             window.told = [];
             console.log = (...values) => window.told.push(values.join(" "));
             // What the game receives: its last frame, and its buttons.
             window.played = { frame: -1, buttons: [0, 0] };
             window.Worker = class extends Worker {
               constructor(...options) {
                 super(...options);
                 this.addEventListener("message", ({ data }) => data.held && (window.played = data.held));
               }
             };`,
  });
  await send("Page.navigate", { url });
  await until(async () => (await run(ready))?.length > 0);
  const close = async () => {
    await send("Page.navigate", { url: "about:blank" });
    const exited = new Promise((resolve) => chrome.once("exit", resolve));
    // The browser may leave before it answers.
    send("Browser.close").catch(() => {});
    await exited;
  };
  return { run, key, send, close };
}

/** A test that fails halfway leaves its browser open. */
export const closeAll = () => Promise.all([...browsers].map((chrome) => new Promise((resolve) => (chrome.once("exit", resolve), chrome.kill()))));
