// Real games in the page: player 1 on the keyboard and player 2 on a pretended gamepad, then the mouse, free and held by the game.
// The recordings are then replayed.
import { spawn } from "node:child_process";
import { cpSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = fileURLToPath(new URL("..", import.meta.url));
const TOOL = join(HERE, "target/release/fablecart");
const temp = mkdtempSync(join(tmpdir(), "live-"));
const game = join(temp, "duel");
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const browsers = new Set();
let failures = 0;
const check = (name, ok, detail) => {
  console.log(`${ok ? "PASS" : "FAIL"}  ${name}${ok || !detail ? "" : `: ${detail}`}`);
  if (!ok) failures++;
};
const until = async (test) => {
  for (let tries = 0; tries < 100; tries++) {
    const value = await test();
    if (value) return value;
    await wait(100);
  }
  throw new Error("nothing happened in 10 s");
};

/** Opens a page, and returns functions to drive it. */
async function openPage(url) {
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
             console.log = (...values) => window.told.push(values.join(" "));`,
  });
  await send("Page.navigate", { url });
  await until(async () => (await run("document.querySelector('#controls')?.textContent"))?.length > 0);
  const close = async () => {
    await send("Page.navigate", { url: "about:blank" });
    const exited = new Promise((resolve) => chrome.once("exit", resolve));
    // The browser may leave before it answers.
    send("Browser.close").catch(() => {});
    await exited;
  };
  return { run, key, send, close };
}

/** Runs the command that begins a recording. */
const replayed = async (folder, recording) => JSON.parse(await new Promise((resolve) => {
  let text = "";
  const run = spawn(TOOL, recording.split("\n")[0].split("with: fablecart ")[1].split(" "), { cwd: folder });
  run.stdout.on("data", (part) => (text += part));
  run.on("close", () => resolve(text));
}));

/** Plays the game that holds the mouse, with the mouse of the browser. */
async function playWithMouse() {
  const look = join(temp, "look");
  cpSync(join(HERE, "tests/carts/look"), look, { recursive: true });
  cpSync(join(HERE, "languages/typescript/sdk"), join(look, "sdk"), { recursive: true });
  const server = spawn(TOOL, ["play", "--port", "8697", "--load"], { cwd: look });
  try {
    const { url } = JSON.parse(await new Promise((resolve) => server.stdout.once("data", (text) => resolve(String(text)))));
    const page = await openPage(url);
    const [left, top, width] = JSON.parse(await page.run("(({ left, top, width }) => JSON.stringify([left, top, width]))(document.querySelector('canvas').getBoundingClientRect())"));
    // Pixels of the console.
    const mouse = (type, x, y, more = {}) => page.send("Input.dispatchMouseEvent", { type, x: left + ((x + 0.5) * width) / 320, y: top + ((y + 0.5) * width) / 320, ...more });
    const click = async (x, y) => {
      // Shorter than a frame: the game must see it all the same.
      await mouse("mousePressed", x, y, { button: "left", buttons: 1, clickCount: 1 });
      await mouse("mouseReleased", x, y, { button: "left", buttons: 0, clickCount: 1 });
    };
    const held = () => page.run("document.pointerLockElement === document.querySelector('canvas')");
    const hint = () => page.run("!document.querySelector('#hint').hidden");
    await until(hint);
    check("the page asks for a click before the game holds the mouse", !(await held()));
    await mouse("mouseMoved", 100, 50);
    await wait(100);
    await click(100, 50);
    await until(held);
    await wait(100);
    check("then the game holds it", !(await hint()));
    // Without a screen, the browser invents movements for a mouse that is held: these events are those of a real one.
    const event = (type, more) => page.run(`document.querySelector("canvas").dispatchEvent(new PointerEvent("${type}", { bubbles: true, pointerType: "mouse", ...${JSON.stringify(more)} }))`);
    for (let step = 1; step <= 10; step++) await event("pointermove", { movementX: 20.25, movementY: 0 });
    await wait(200);
    await event("pointerdown", { buttons: 1 });
    await event("pointerup", { buttons: 0 });
    await wait(200);
    // What Escape does.
    await page.run("document.exitPointerLock()");
    await until(hint);
    await wait(200);
    await mouse("mouseMoved", 30, 40);
    await wait(100);
    if (process.env.SHOT_MOUSE) writeFileSync(process.env.SHOT_MOUSE, Buffer.from((await page.send("Page.captureScreenshot")).data, "base64"));
    await click(30, 40);
    await until(held);
    await wait(200);
    await page.key("keydown", "Enter");
    await wait(100);
    await page.key("keyup", "Enter");
    await until(async () => !(await held()));
    check("its menu gives the mouse back, without a message", !(await hint()));
    const load = await until(() => page.run("document.querySelector('#load').textContent"));
    check("play --load shows how heavy the game is", /^load \d+ %, heaviest frame \d+ %/.test(load), load);
    check("the picture can fill the screen", await page.run("!document.querySelector('#fullscreen').hidden"));
    await wait(1500);
    await page.close();
    await wait(300);

    const recording = readFileSync(join(look, "out/played/1.inputs"), "utf8");
    check("the recording holds the mouse", / mouse 100,50\n/.test(recording) && / mouse 30,40\n/.test(recording) && / move \d+,0\n/.test(recording), recording);
    const clicks = recording.match(/ click\n/g)?.length;
    check("the clicks that give the mouse are not those of the game", clicks === 1, `${clicks} clicks\n${recording}`);
    const replay = await replayed(look, recording);
    const { captured, angle } = replay.watched ?? {};
    check("the replay holds the mouse at the same moments", replay.ok && replay.warnings.every((warning) => warning.startsWith("too heavy")) && captured.changes === 5 && captured.last === 0, `${replay.error} ${replay.warnings} ${JSON.stringify(captured)}`);
    // Ten movements of 20.25, and 0.15 degrees each: the quarters add up.
    // Without a screen, Chromium sometimes invents a movement when the mouse is held: only the turn between two moments counts.
    const angles = angle.timeline.split(" ").map((step) => Number(step.split("=")[1]));
    const turned = angles.some((to, i) => angles.slice(0, i).some((from) => Math.abs(to - from - 202 * 0.15) <= 1));
    check("and turns as much", turned, JSON.stringify(angle));
  } finally {
    server.kill();
  }
}

/** What a game that writes messages gives to the browser of a player, then to its author. */
async function readMessages() {
  const folder = join(temp, "messages");
  cpSync(join(HERE, "tests/carts/duel"), folder, { recursive: true });
  cpSync(join(HERE, "languages/typescript/sdk"), join(folder, "sdk"), { recursive: true });
  const [card, source] = ["game/cart.txt", "game/src/main.ts"].map((file) => join(folder, file));
  const [cardText, sourceText] = [card, source].map((file) => readFileSync(file, "utf8"));
  writeFileSync(source, sourceText.replace("export function update(): void {", 'export function update(): void {\n  console.log("secret");'));
  for (const debug of ["no", "yes"]) {
    writeFileSync(card, `${cardText.trimEnd()}\ndebug=${debug}\n`);
    const server = spawn(TOOL, ["play", "--port", "8696"], { cwd: folder });
    try {
      const { url } = JSON.parse(await new Promise((resolve) => server.stdout.once("data", (text) => resolve(String(text)))));
      const seen = {};
      for (const [who, address] of [["player", url.replace("&record=1", "")], ["author", url]]) {
        const page = await openPage(address);
        await until(() => page.run("document.querySelector('#status').textContent.startsWith('running')"));
        await wait(500);
        seen[who] = { page: await page.run("document.querySelector('#log').textContent"), browser: await page.run("window.told.join()") };
        await page.close();
      }
      const { player, author } = seen;
      if (debug === "no") check("without debug=yes, a player receives nothing and the author knows why", player.page === "" && player.browser === "" && !author.page.includes("secret") && author.page.includes("debug=yes"), JSON.stringify(seen));
      else check("with debug=yes, messages go to the tools of the browser, and to the page of the author", player.page === "" && player.browser.includes("secret") && author.page.includes("secret"), JSON.stringify(seen).slice(0, 300));
    } finally {
      server.kill();
      await new Promise((resolve) => (server.exitCode ?? server.signalCode) === null ? server.once("exit", resolve) : resolve());
    }
  }
}

let server;
try {
  cpSync(join(HERE, "tests/carts/duel"), game, { recursive: true });
  cpSync(join(HERE, "languages/typescript/sdk"), join(game, "sdk"), { recursive: true });
  server = spawn(TOOL, ["play", "--port", "8698"], { cwd: game });
  const { url } = JSON.parse(await new Promise((resolve) => server.stdout.once("data", (text) => resolve(String(text)))));
  // Something kept by an older game.
  const id = /^id=(.*)$/m.exec(readFileSync(join(game, "game/cart.txt"), "utf8"))[1];

  let page = await openPage(url);
  check("the page has the title and the icon of the game", (await page.run("document.title")) === "Duel, by Fablecart" && (await page.run("document.querySelector('link[rel=icon]').href")).startsWith("blob:"));
  const controls = await page.run("document.querySelector('#controls').textContent");
  check("the page tells who plays with what", controls.includes("Player 1: arrows") && controls.includes("Player 2: gamepad"), controls);
  await page.run(`localStorage.setItem("fablecart:${id}", btoa('{"best":7}'))`);
  await page.close();

  page = await openPage(url);
  await page.key("keydown", "KeyX");
  await wait(150);
  await page.key("keyup", "KeyX");
  await page.run("pad.buttons[13].pressed = true; pad.buttons[3].pressed = true");
  await page.key("keydown", "ArrowUp");
  await wait(400);
  await page.run("pad.buttons[13].pressed = false; pad.buttons[3].pressed = false; pad.axes[1] = -1");
  await wait(400);
  await page.key("keyup", "ArrowUp");
  await wait(1500);
  if (process.env.SHOT) writeFileSync(process.env.SHOT, Buffer.from((await page.send("Page.captureScreenshot")).data, "base64"));
  await page.close();
  await wait(300);

  const recording = readFileSync(join(game, "out/played/1.inputs"), "utf8");
  for (const [name, part] of [["the keyboard", "a\n"], ["both players together", "up+2:down+2:x"], ["the stick", "2:up"], ["the save", `save ${btoa('{"best":7}')}`]]) {
    check(`the recording holds ${name}`, recording.includes(part), recording);
  }
  const replay = await replayed(game, recording);
  check("the recording is replayed, with the save of the player", replay.ok && replay.warnings.length === 0 && replay.watched.best.first === 7, replay.error ?? JSON.stringify(replay.warnings));
  await playWithMouse();
  await readMessages();
} catch (error) {
  check("the games are played to the end", false, error.message);
} finally {
  server?.kill();
  // A test that fails halfway leaves its browser open.
  await Promise.all([...browsers].map((chrome) => new Promise((resolve) => (chrome.once("exit", resolve), chrome.kill()))));
  rmSync(temp, { recursive: true, force: true, maxRetries: 15, retryDelay: 200 });
}
process.exit(failures ? 1 : 0);
