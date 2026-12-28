// Runs cartridges in both hosts. Shared by the tests of every prototype.
// CHROME must point to a Chrome or Chromium executable.
import { spawn, spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { serve } from "./server.mjs";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const FRAMES = 600;
const temp = mkdtempSync(join(tmpdir(), "console-"));
if (!process.env.CHROME) throw new Error("set CHROME to a Chrome or Chromium executable");

let deliver;
const server = await serve(0, (result) => deliver(result));

/** Runs a cartridge file headless. `hashes` is only set when `inputs` is given. */
export function native(file, inputs) {
  const out = join(temp, "hashes.txt");
  const options = inputs ? ["--inputs", join(ROOT, "tests", inputs), "--hashes", out] : [];
  const run = spawnSync(join(ROOT, "target/release/headless"), [file, "--frames", FRAMES, ...options], { encoding: "utf8" });
  const ok = run.status === 0;
  const message = run.stderr.trim();
  return { ok, message, hashes: ok && inputs ? readFileSync(out, "utf8").trim().split("\n") : [] };
}

/** Runs a cartridge in a fresh browser. `cart` is a name or a path of the test server. */
export async function browser(cart, inputs) {
  const result = new Promise((resolve, reject) => {
    deliver = resolve;
    setTimeout(() => reject(new Error("the browser did not answer in 30 s")), 30_000).unref();
  });
  const url = `http://localhost:${server.address().port}/?cart=${cart}&frames=${FRAMES}${inputs ? `&inputs=${inputs}` : ""}`;
  const chrome = spawn(process.env.CHROME, ["--headless", "--no-sandbox", `--user-data-dir=${join(temp, "profile")}`, "--remote-debugging-port=0", url], { stdio: "ignore" });
  const exited = new Promise((resolve) => chrome.once("exit", resolve));
  try {
    return await result;
  } finally {
    chrome.kill();
    await exited;
  }
}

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
}

/** Both hosts must stop the cartridge with a message that contains every `parts`. */
export async function checkStops(name, file, cart, ...parts) {
  for (const [host, run] of [["native", native(file)], ["browser", await browser(cart)]]) {
    check(`${name}, ${host}`, !run.ok && parts.every((part) => run.message.includes(part)), run.message);
  }
}

export function finish() {
  server.close();
  rmSync(temp, { recursive: true, force: true, maxRetries: 5 });
  process.exit(failures ? 1 : 0);
}
