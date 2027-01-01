// Runs cartridges in both hosts. Shared by every test.
// CHROME must point to a Chrome or Chromium executable.
import { spawn, spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { serve } from "./server.mjs";
import { removeFolder } from "./remove.mjs";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
let FRAMES = 600;
/** For a cartridge that needs more frames to show everything. */
export function playFrames(frames) {
  FRAMES = frames;
}
const temp = mkdtempSync(join(tmpdir(), "console-"));
if (!process.env.CHROME) throw new Error("set CHROME to a Chrome or Chromium executable");

/** Where a cartridge of the tests is, built by build.sh or by the test itself. */
export const file = (name) => join(ROOT, "build/carts", `${name}.wasm`);

let deliver;
const server = await serve(0, (result) => deliver(result), { "/temp/": temp });

/** Runs a cartridge file without a window. `hashes` is only set when `inputs` is given. */
export function native(file, inputs, ...extra) {
  const [out, work, long] = ["hashes.txt", "points.txt", "turns.txt"].map((name) => join(temp, name));
  // "../extra/FILE" is in the folder EXTRA, as for the browser.
  const path = inputs?.startsWith("../extra/") ? join(process.env.EXTRA, inputs.slice(9)) : inputs && join(ROOT, "tests/inputs", inputs);
  const options = inputs ? ["--inputs", path, "--hashes", out, "--points", work, "--turns", long] : [];
  const run = spawnSync(join(ROOT, "target/release/fablecart"), ["run", file, "--frames", FRAMES, ...options, ...extra], { encoding: "utf8" });
  const ok = run.status === 0;
  const message = run.stderr.trim();
  const lines = (file) => (ok && inputs ? readFileSync(file, "utf8").trim().split("\n") : []);
  return { ok, message, hashes: lines(out), points: lines(work).map(Number), turns: lines(long).map(Number) };
}

/** Runs a cartridge in a fresh browser. `cart` is a name or a path of the test server. */
export async function browser(cart, inputs, extra = "") {
  const patience = Math.max(30, FRAMES / 50);
  const result = new Promise((resolve, reject) => {
    deliver = resolve;
    setTimeout(() => reject(new Error(`the browser did not answer in ${patience} s`)), patience * 1000).unref();
  });
  const frames = extra.includes("&listen=") ? "" : `&frames=${FRAMES}`;
  const url = `http://localhost:${server.address().port}/?cart=${cart}${frames}${inputs ? `&inputs=${inputs}` : ""}${extra}`;
  const chrome = spawn(process.env.CHROME, ["--headless", "--mute-audio", "--no-sandbox", `--user-data-dir=${join(temp, "profile")}`, "--remote-debugging-port=0", "--autoplay-policy=no-user-gesture-required", url], { stdio: "ignore" });
  const exited = new Promise((resolve) => chrome.once("exit", resolve));
  try {
    return await result;
  } finally {
    chrome.kill();
    await exited;
  }
}

/** Plays live, at normal speed, and returns what the sound output noticed. */
export const listen = (cart, seconds) => browser(cart, undefined, `&listen=${seconds}`);

let failures = 0;
export function check(name, ok, detail) {
  console.log(`${ok ? "PASS" : "FAIL"}  ${name}${detail ? `: ${detail}` : ""}`);
  if (!ok) failures++;
}

/** Replays the same inputs in both hosts and compares every frame. */
export async function checkSameFrames(name, file, cart, inputs) {
  const expected = native(file, inputs);
  check(`${name}, native run`, expected.ok, expected.message.split("\n").at(-1));
  const web = await browser(cart, inputs);
  check(`${name}, browser run`, web.ok, web.ok ? `${web.message}, update ${web.average.toFixed(3)} ms on average` : web.message);
  const different = expected.hashes.findIndex((hash, frame) => hash !== web.hashes?.[frame]);
  const complete = expected.hashes.length === FRAMES && web.hashes?.length === FRAMES;
  check(`${name}, same frames`, complete && different === -1,
    different === -1 ? `${new Set(expected.hashes).size} distinct frames out of ${FRAMES}` : `first difference at frame ${different}`);
  const uneven = expected.points.findIndex((points, frame) => points !== web.points?.[frame]);
  check(`${name}, same work`, expected.points.length === FRAMES && uneven === -1 && Math.max(...expected.points) > 0,
    uneven === -1 ? `${Math.round(expected.points.reduce((a, b) => a + b, 0) / FRAMES)} points per frame, ${Math.max(...expected.points)} at most` : `first difference at frame ${uneven}`);
  checkSameTurns(name, expected, web);
  return expected;
}

/** Both hosts must make the same frames longer. */
export function checkSameTurns(name, expected, web) {
  const uneven = expected.turns.findIndex((turns, frame) => turns !== web.turns?.[frame]);
  const longest = Math.max(...expected.turns);
  check(`${name}, same turns`, expected.turns.length === FRAMES && uneven === -1,
    uneven === -1 ? `${expected.turns.reduce((a, b) => a + b, 0)} turns for ${FRAMES} frames, ${longest} for the longest` : `first difference at frame ${uneven}`);
}

/** Both hosts must stop the cartridge with a message that contains every `parts`. */
export async function checkStops(name, file, cart, ...parts) {
  for (const [host, run] of [["native", native(file)], ["browser", await browser(cart)]]) {
    check(`${name}, ${host}`, !run.ok && parts.every((part) => run.message.includes(part)), run.message);
  }
}

/** Saves at frame 300 and replays: in the same host, then in the other one. */
export async function checkStates(name, file, cart, inputs) {
  const at = 300;
  const tail = native(file, inputs).hashes.slice(at);
  const same = (hashes) => hashes?.length === FRAMES - at && hashes.every((hash, i) => hash === tail[i]);
  const stateFile = join(temp, "native.state");

  const inNative = native(file, inputs, "--rewind-to", at);
  check(`${name}, native goes back`, inNative.ok && inNative.message.includes(`replayed ${FRAMES - at} identical`), inNative.message.split("\n").filter((l) => /saved|restored/.test(l)).join(", "));
  native(file, inputs, "--save-at", at, "--save", stateFile);

  const web = await browser(cart, inputs, `&save=${at}`);
  const size = web.saved ? Buffer.from(web.saved, "base64").length : 0;
  check(`${name}, browser goes back`, web.ok && same(web.replayed), web.ok ? `${size} bytes, save ${web.timing.save.toFixed(1)} ms, load ${web.timing.load.toFixed(1)} ms` : web.message);

  const nativeToWeb = await browser(cart, inputs, "&state=/temp/native.state");
  check(`${name}, native state in the browser`, nativeToWeb.ok && same(nativeToWeb.hashes), nativeToWeb.message);
  const webFile = join(temp, "web.state");
  writeFileSync(webFile, Buffer.from(web.saved ?? "", "base64"));
  const webToNative = native(file, inputs, "--load", webFile);
  check(`${name}, browser state in native`, webToNative.ok && same(webToNative.hashes), webToNative.message.split("\n").at(-1));
  check(`${name}, same file in both hosts`, readFileSync(webFile).equals(readFileSync(stateFile)));
}

/** For the `catch` of a test: `finish` ends the program, and an error that nobody caught would be a success. */
export const broken = (error) => check("the test itself", false, error.stack);

export function finish() {
  server.close();
  removeFolder(temp);
  process.exit(failures ? 1 : 0);
}
