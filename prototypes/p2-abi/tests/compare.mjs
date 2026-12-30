// Compares the browser host with the native headless host, frame by frame.
import { fileURLToPath } from "node:url";
import { check, checkSameFrames, checkStates, checkStops, finish } from "./hosts.mjs";

const file = (cart) => fileURLToPath(new URL(`../target/wasm32-unknown-unknown/release/${cart}.wasm`, import.meta.url));

try {
  await checkSameFrames("rust shooter", file("shooter"), "shooter", "shooter.inputs");
  await checkStates("rust shooter", file("shooter"), "shooter", "shooter.inputs");
  await checkSameFrames("hard state", file("hard-state"), "hard-state", "shooter.inputs");
  await checkStates("hard state", file("hard-state"), "hard-state", "shooter.inputs");
  const heavy = await checkSameFrames("too heavy", file("heavy"), "heavy", "shooter.inputs");
  const turns = (from, to) => heavy.turns.slice(from, to).reduce((a, b) => a + b, 0);
  check("too heavy, a loading waits, then a heavy frame is paid back", turns(60, 61) === 5 && turns(61, 200) === 139);
  check("too heavy, 200 frames at 150 percent", Math.abs(turns(200, 400) - 300) < 10, `${turns(200, 400)} turns`);
  await checkStates("too heavy", file("heavy"), "heavy", "shooter.inputs");
  await checkStops("stuck cartridge", file("hang"), "hang", "timeout", "frame 10");
  await checkStops("unknown ABI", file("future"), "future", "console_v9");
} finally {
  finish();
}
