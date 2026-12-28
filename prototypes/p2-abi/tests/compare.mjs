// Compares the browser host with the native headless host, frame by frame.
// CHROME=/path/to/chrome node tests/compare.mjs
import { spawn, spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { serve } from "./server.mjs";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const CARTS = join(ROOT, "target/wasm32-unknown-unknown/release");
const FRAMES = 600;
const temp = mkdtempSync(join(tmpdir(), "p2-"));
if (!process.env.CHROME) throw new Error("set CHROME to a Chrome or Chromium executable");

const native = (cart, ...options) =>
  spawnSync(join(ROOT, "target/release/headless"), [join(CARTS, `${cart}.wasm`), "--frames", FRAMES, ...options], { encoding: "utf8" });

let deliver;
const server = await serve(0, (result) => deliver(result));
async function browser(query) {
  const result = new Promise((resolve, reject) => {
    deliver = resolve;
    setTimeout(() => reject(new Error("the browser did not answer in 30 s")), 30_000).unref();
  });
  const url = `http://localhost:${server.address().port}/?${query}&frames=${FRAMES}`;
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
const check = (name, ok, detail) => {
  console.log(`${ok ? "PASS" : "FAIL"}  ${name}${detail ? `: ${detail}` : ""}`);
  if (!ok) failures++;
};

try {
  const file = join(temp, "hashes.txt");
  const run = native("shooter", "--inputs", join(ROOT, "tests/shooter.inputs"), "--hashes", file);
  check("native run", run.status === 0, run.stderr.trim().split("\n").at(-1));
  const expected = run.status === 0 ? readFileSync(file, "utf8").trim().split("\n") : [];
  const web = await browser("cart=shooter&inputs=shooter.inputs");
  check("browser run", web.ok, `${web.message}, slowest update ${web.slowest?.toFixed(2)} ms, ${web.agent.match(/Chrome\/\S+/)}`);
  const different = expected.findIndex((hash, frame) => hash !== web.hashes?.[frame]);
  check("same frames", expected.length === FRAMES && web.hashes?.length === FRAMES && different === -1,
    different === -1 ? `${new Set(expected).size} distinct frames out of ${FRAMES}` : `first difference at frame ${different}`);

  const nativeHang = native("hang");
  check("native stops a stuck cartridge", nativeHang.status === 1 && nativeHang.stderr.includes("timeout"), nativeHang.stderr.trim());
  const webHang = await browser("cart=hang");
  check("browser stops a stuck cartridge", !webHang.ok && webHang.message.startsWith("timeout"), webHang.message);

  const nativeFuture = native("future");
  check("native refuses an unknown ABI", nativeFuture.status === 1 && nativeFuture.stderr.includes("console_v9"), nativeFuture.stderr.trim());
  const webFuture = await browser("cart=future");
  check("browser refuses an unknown ABI", !webFuture.ok && webFuture.message.includes("console_v9"), webFuture.message);
} finally {
  server.close();
  rmSync(temp, { recursive: true, force: true, maxRetries: 5 });
}
process.exit(failures ? 1 : 0);
