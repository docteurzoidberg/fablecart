// Plays the first 600 frames of each demo in the browser and without a window: same pictures, and states that move from
// one to the other. The benchmark is played whole, and must use every function of the console and of the landscape library.
// Needs demos/build.sh first, and CHROME.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
const DEMOS = fileURLToPath(new URL(".", import.meta.url));
process.env.EXTRA = DEMOS;
const { check, checkSameFrames, checkStates, finish, playFrames } = await import("../software/tests/hosts.mjs");

const INPUTS = {
  "airship": "player", "living-colors": "one-day", "rock-shooter": "one-game", "sound-room": "mouse", "swarm": "shapes", "voxel-flight": "flight",
};

try {
  for (const [name, inputs] of Object.entries(INPUTS)) {
    const cart = `${name}/dist/${name}.wasm`;
    for (const compare of [checkSameFrames, checkStates]) await compare(name, DEMOS + cart, `/extra/${cart}`, `../extra/${name}/tests/${inputs}.inputs`);
  }
  const code = readFileSync(`${DEMOS}benchmark/game/src/pages.ts`, "utf8").replace(/^import[^;]*;/gm, "").replace(/\/\/.*|\/\*[^]*?\*\//g, "");
  // The name that the page gives to a function: two of them are called "load".
  for (const [module, file, renamed] of [["cart-sdk", "languages/typescript/sdk/cart-sdk.d.ts", {}], ["voxel", "libraries/voxel/typescript/voxel.d.ts", { load: "loadLand" }]]) {
    const names = [...new Set([...readFileSync(`${DEMOS}../software/${file}`, "utf8").matchAll(/^ *export function (\w+)/gm)].map((match) => match[1]))];
    const missing = names.filter((name) => !new RegExp(`(?<![\\w.])${renamed[name] ?? name}(<\\w+>)?\\(`).test(code));
    check(`benchmark, every function of ${module}`, names.length > 0 && missing.length === 0, missing.length ? `never called: ${missing.join(", ")}` : `${names.length} functions`);
  }
  // Every page, every scene, then the results.
  playFrames(4300);
  await checkSameFrames("benchmark", `${DEMOS}benchmark/dist/benchmark.wasm`, "/extra/benchmark/dist/benchmark.wasm", "../extra/benchmark/tests/everything.inputs");
} finally {
  finish();
}
