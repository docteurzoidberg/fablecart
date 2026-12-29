// Plays the first 600 frames of each demo in the browser and without a window: same pictures, and states that move from
// one to the other. Needs demos/build.sh first, and CHROME.
import { fileURLToPath } from "node:url";
const DEMOS = fileURLToPath(new URL(".", import.meta.url));
process.env.EXTRA = DEMOS;
const { checkSameFrames, checkStates, finish } = await import("../prototypes/p2-abi/tests/hosts.mjs");

const INPUTS = {
  "airship": "player", "living-colors": "one-day", "rock-shooter": "one-game", "sound-room": "every-sound", "swarm": "shapes", "voxel-flight": "flight",
};

try {
  for (const [name, inputs] of Object.entries(INPUTS)) {
    const cart = `${name}/dist/${name}.wasm`;
    for (const compare of [checkSameFrames, checkStates]) await compare(name, DEMOS + cart, `/extra/${cart}`, `../extra/${name}/tests/${inputs}.inputs`);
  }
} finally {
  finish();
}
