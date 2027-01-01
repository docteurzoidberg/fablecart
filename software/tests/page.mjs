// The page that plays a game: the pause of the player, then the page inside the one of a site, under strict rules.
import { spawn, spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { closeAll, openPage, until, wait } from "./driver.mjs";
import { removeFolder } from "./remove.mjs";

const HERE = fileURLToPath(new URL("..", import.meta.url));
const TOOL = join(HERE, "target/release/fablecart");
const temp = mkdtempSync(join(tmpdir(), "page-"));
let failures = 0;
const check = (name, ok, detail) => {
  console.log(`${ok ? "PASS" : "FAIL"}  ${name}${ok || !detail ? "" : `: ${detail}`}`);
  if (!ok) failures++;
};

/** Every way to stop a game that is played alone, then the replay of this game. */
async function pauses() {
  const folder = join(temp, "duel");
  cpSync(join(HERE, "tests/carts/duel"), folder, { recursive: true });
  cpSync(join(HERE, "languages/typescript/sdk"), join(folder, "sdk"), { recursive: true });
  const server = spawn(TOOL, ["play", "--port", "8695"], { cwd: folder });
  try {
    const { url } = JSON.parse(await new Promise((resolve) => server.stdout.once("data", (text) => resolve(String(text)))));
    const page = await openPage(temp, url);
    const frame = () => page.run("played.frame");
    const buttons = () => page.run("played.buttons.join()");
    const paused = () => page.run("!document.querySelector('#pause').hidden && document.documentElement.classList.contains('paused')");
    const click = async (place) => {
      const [x, y] = JSON.parse(await page.run(`(({ left, top, width, height }) => JSON.stringify([left + width / 2, top + height / 2]))(document.querySelector("${place}").getBoundingClientRect())`));
      for (const [type, held] of [["mousePressed", 1], ["mouseReleased", 0]]) await page.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: held, clickCount: 1 });
    };
    const press = async (code) => (await page.key("keydown", code), await wait(100), await page.key("keyup", code));
    const pad = (pressed, ...numbers) => page.run(`for (const n of ${JSON.stringify(numbers)}) pad.buttons[n].pressed = ${pressed}`);
    // Tall enough for the buttons under the picture.
    await page.send("Emulation.setDeviceMetricsOverride", { width: 1000, height: 960, deviceScaleFactor: 1, mobile: false });
    await until(async () => (await frame()) > 10);

    const ways = {
      Escape: [() => press("Escape"), () => press("Space")],
      "another window": [() => page.run("dispatchEvent(new Event('blur'))"), () => click("#frame")],
      "its button": [() => click("#stop"), () => click("#stop")],
      "START and SELECT for a second": [async () => {
        await pad(true, 8, 9);
        await wait(600);
        check("START and SELECT for a short time do nothing", !(await paused()));
        await until(paused);
        await pad(false, 8, 9);
      }, async () => (await pad(true, 1), await wait(100), await pad(false, 1))],
    };
    if (await page.run("document.fullscreenEnabled")) {
      ways["the end of the full screen"] = [async () => {
        await click("#fullscreen");
        await until(() => page.run("document.fullscreenElement !== null"));
        await wait(200);
        check("the full screen does not stop the game", !(await paused()));
        await page.run("document.exitFullscreen()");
      }, () => press("Enter")];
    }
    for (const [name, [stop, go]] of Object.entries(ways)) {
      await stop();
      await until(paused);
      await wait(100);
      const before = await frame();
      await wait(400);
      const after = await frame();
      await go();
      await until(async () => !(await paused()));
      await until(async () => (await frame()) > after);
      const next = await frame();
      check(`${name} pauses the game, which goes on where it was`, before === after && next - after < 60, `${before} ${after} ${next}`);
      await wait(200);
    }

    // On the keyboard alone, nothing tells the page again what is held: the pause must not remember it.
    await page.run("window.allPads = navigator.getGamepads; navigator.getGamepads = () => []");
    for (const code of ["Enter", "ShiftRight"]) await page.key("keydown", code);
    await until(paused);
    for (const code of ["Enter", "ShiftRight"]) await page.key("keyup", code);
    await click("#frame");
    await until(async () => !(await paused()));
    await wait(1500);
    check("START and SELECT on the keyboard pause the game once", !(await paused()));
    await page.run("navigator.getGamepads = window.allPads");
    if (await paused()) await click("#frame");
    await until(async () => !(await paused()));

    await press("Escape");
    await until(paused);
    await page.key("keydown", "KeyX");
    await until(async () => !(await paused()));
    await wait(200);
    const during = await buttons();
    await page.key("keydown", "ArrowUp");
    await wait(100);
    const other = await buttons();
    await page.key("keyup", "KeyX");
    await wait(100);
    await page.key("keydown", "KeyX");
    await wait(100);
    check("the key that ends the pause is not for the game, until it is pressed again", during === "0,0" && other === "4,0" && (await buttons()) === "20,0", `${during} ${other} ${await buttons()}`);
    await page.key("keyup", "KeyX");
    await wait(300);
    if (process.env.SHOT_PAUSE) {
      await press("Escape");
      await until(paused);
      writeFileSync(process.env.SHOT_PAUSE, Buffer.from((await page.send("Page.captureScreenshot")).data, "base64"));
      await press("Space");
      await wait(300);
    }

    // The game stands still: its last picture is the one that a replay must give.
    await press("Escape");
    await until(paused);
    await wait(1500);
    const last = await frame();
    const recording = readFileSync(join(folder, "out/played/1.inputs"), "utf8");
    const command = recording.split("\n")[0].split("with: fablecart ")[1].split(" ");
    const picture = join(temp, "last.png");
    const replay = JSON.parse(spawnSync(TOOL, [...command, "--shots", String(last)], { cwd: folder, encoding: "utf8" }).stdout);
    cpSync(join(folder, replay.shots?.[0] ?? ""), picture);
    const different = await page.run(`(async () => {
      const read = (image) => {
        const context = Object.assign(document.createElement("canvas"), { width: 320, height: 240 }).getContext("2d");
        context.drawImage(image, 0, 0);
        return context.getImageData(0, 0, 320, 240).data;
      };
      const image = new Image();
      image.src = "data:image/png;base64,${readFileSync(picture).toString("base64")}";
      await image.decode();
      const [mine, replayed] = [read(document.querySelector("canvas")), read(image)];
      return mine.filter((value, i) => value !== replayed[i]).length;
    })()`);
    check("a game with pauses is replayed with the same last picture", replay.ok && Number(command.at(-1)) === last + 1 && different === 0, `${different} values differ, frame ${last}, ${command.join(" ")}, ${replay.error}`);
    await page.close();
  } finally {
    server.kill();
  }
}

/** The rules that a careful site gives to the page: nothing written inside it can run. */
const RULES = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data: blob:; connect-src 'self'; worker-src 'self'; frame-src 'self'";
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm" };
const OUTSIDE = `<!doctype html><title>site</title><p id="controls">site</p><iframe allow="fullscreen; gamepad" width="640" height="480"></iframe><script src="/site.js"></script>`;
const OUTSIDE_SCRIPT = `
window.heard = [];
addEventListener("message", ({ data }) => window.heard.push(data));
document.querySelector("iframe").src = new URLSearchParams(location.search).get("game");`;

async function insideASite() {
  const broken = join(temp, "broken.wasm");
  writeFileSync(broken, "not a cartridge");
  let refused = "";
  const violations = [];
  const server = createServer((request, response) => {
    const path = new URL(request.url, "http://localhost").pathname;
    if (path === "/violation") {
      request.on("data", (part) => violations.push(String(part)));
      return response.writeHead(204).end();
    }
    const name = path.slice("/player/".length) || "index.html";
    const file = path === "/player/carts/console_core.wasm" ? join(HERE, "build/console_core.wasm") : path.startsWith("/player/") ? join(HERE, "web", name) : path === "/broken.wasm" ? broken : join(HERE, "build/carts", path);
    try {
      const body = path === "/" ? OUTSIDE : path === "/site.js" ? OUTSIDE_SCRIPT : name === refused ? undefined : readFileSync(file);
      if (body === undefined) throw new Error("refused");
      const type = path === "/" ? "text/html" : TYPES[extname(path === "/player/" ? "index.html" : path)];
      response.writeHead(200, { "content-type": type, "content-security-policy": `${RULES}; report-uri /violation` }).end(body);
    } catch {
      response.writeHead(404).end("not found");
    }
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const site = `http://localhost:${server.address().port}`;
  const game = (cart, options = "view=site&lang=fr") => `/player/?cart=/${cart}.wasm&${options}`;
  const INSIDE = "document.querySelector('iframe').contentWindow";
  try {
    let page = await openPage(temp, `${site}/?game=${encodeURIComponent(game("duel"))}`);
    const heard = () => page.run("JSON.stringify(heard)").then(JSON.parse);
    const inside = (expression) => page.run(`(({ document, played, innerWidth, innerHeight }) => ${expression})(${INSIDE})`);
    await until(async () => (await heard()).length > 0);
    check("the site hears that the game has started, without the focus", JSON.stringify(await heard()) === '[{"from":"fablecart","state":"started"}]' && !(await inside("document.hasFocus()")), JSON.stringify(await heard()));
    const [width, visible] = JSON.parse(await inside("JSON.stringify([document.querySelector('canvas').getBoundingClientRect().width, ['#buttons', '#controls', '#sound', '#load', '#log', '#status'].filter((place) => document.querySelector(place).getClientRects().length > 0)])"));
    check("the picture fills the frame, and nothing else is shown", width >= 639 && width <= 641 && visible.length === 0, `${width} ${visible}`);
    check("the whole screen can still be asked for", !(await inside("document.querySelector('#fullscreen').hidden")));
    await page.run(`${INSIDE}.postMessage({ from: "somebody", action: "pause" }, location.origin)`);
    await wait(200);
    check("another message does nothing", await inside("document.querySelector('#pause').hidden"));
    await page.run(`${INSIDE}.postMessage({ from: "fablecart-site", action: "pause" }, location.origin)`);
    await until(() => inside("!document.querySelector('#pause').hidden"));
    const before = await inside("played.frame");
    await wait(400);
    const text = await inside("document.querySelector('#pause').textContent");
    check("the site can pause the game, in the language that it chose", before === (await inside("played.frame")) && text.startsWith("PAUSE") && text.includes("touche") && (await inside("document.querySelector('#said').textContent")).startsWith("PAUSE. "), text);
    if (process.env.SHOT_SITE) writeFileSync(process.env.SHOT_SITE, Buffer.from((await page.send("Page.captureScreenshot")).data, "base64"));
    // The keyboard comes and goes, as when a player clicks beside the game.
    await page.run(`${INSIDE}.focus()`);
    await page.send("Input.dispatchKeyEvent", { type: "keyDown", code: "Space", key: " " });
    await page.send("Input.dispatchKeyEvent", { type: "keyUp", code: "Space", key: " " });
    await until(() => inside("document.querySelector('#pause').hidden"));
    await page.run("window.focus()");
    await page.send("Input.dispatchMouseEvent", { type: "mousePressed", x: 20, y: 5, button: "left", buttons: 1, clickCount: 1 });
    await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: 20, y: 5, button: "left", buttons: 0, clickCount: 1 });
    await until(() => inside("!document.querySelector('#pause').hidden")).then(() => check("a click beside the game pauses it", true), () => check("a click beside the game pauses it", false));
    check("the site heard nothing more", (await heard()).length === 1, JSON.stringify(await heard()));
    await page.close();

    for (const [name, cart, block, states, part] of [
      ["a game that stops by a mistake", "bad-runtime", "", "started,stopped", "cartridge error"],
      ["a cartridge that is refused", "broken", "", "stopped", ""],
      ["a file that is missing", "nothing-here", "", "stopped", "404"],
      ["a script that is blocked", "duel", "pause.js", "stopped", "bloqueur"],
      ["the first script that is blocked", "duel", "main.js", "stopped", "bloqueur"],
      ["a worker that is blocked", "duel", "worker.js", "stopped", ""],
    ]) {
      refused = block;
      page = await openPage(temp, `${site}/?game=${encodeURIComponent(game(cart))}`);
      await until(async () => (await heard()).some(({ state }) => state === "stopped")).catch(() => {});
      await wait(500);
      const said = await heard();
      const message = said.at(-1)?.message ?? "";
      const seen = said.map(({ state }) => state).join();
      check(`the site hears once about ${name}`, (seen === states || (states.startsWith("started") && seen === "stopped")) && message.length > 0 && message.length <= 500 && message.includes(part) && (await inside("document.querySelector('#status').getClientRects().length")) === 0, JSON.stringify(said));
      await page.close();
    }
    refused = "";
    page = await openPage(temp, site + game("nothing-here"), "document.querySelector('#status.error')?.textContent");
    check("alone, the same page writes the error itself", (await page.run("document.querySelector('#status').getClientRects().length")) > 0);
    await page.close();
    check("nothing breaks the strict rules of the site", violations.length === 0, violations.join().slice(0, 400));
  } finally {
    server.close();
  }
}

try {
  await pauses();
  await insideASite();
} catch (error) {
  check("the page is tried to the end", false, error.stack);
} finally {
  await closeAll();
  removeFolder(temp);
}
process.exit(failures ? 1 : 0);
