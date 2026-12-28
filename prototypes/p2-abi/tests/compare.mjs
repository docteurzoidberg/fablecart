// Compares the browser host with the native headless host, frame by frame.
import { fileURLToPath } from "node:url";
import { checkSameFrames, checkStates, checkStops, finish } from "./hosts.mjs";

const file = (cart) => fileURLToPath(new URL(`../target/wasm32-unknown-unknown/release/${cart}.wasm`, import.meta.url));

try {
  await checkSameFrames("rust shooter", file("shooter"), "shooter", "shooter.inputs");
  await checkStates("rust shooter", file("shooter"), "shooter", "shooter.inputs");
  await checkSameFrames("hard state", file("hard-state"), "hard-state", "shooter.inputs");
  await checkStates("hard state", file("hard-state"), "hard-state", "shooter.inputs");
  await checkStops("stuck cartridge", file("hang"), "hang", "timeout", "frame 10");
  await checkStops("unknown ABI", file("future"), "future", "console_v9");
} finally {
  finish();
}
