// Compares the browser host with the command without a window, frame by frame.
import { writeFileSync } from "node:fs";
import { check, checkSameFrames, checkStates, checkStops, file, finish } from "./hosts.mjs";

/** A cartridge that only imports one function, without arguments. */
function importing(from, name) {
  const text = (value) => [value.length, ...Buffer.from(value)];
  const section = (id, ...bytes) => [id, bytes.length, ...bytes];
  return new Uint8Array([
    ...Buffer.from("\0asm"), 1, 0, 0, 0,
    ...section(1, 1, 0x60, 0, 0),
    ...section(2, 1, ...text(from), ...text(name), 0, 0),
    ...section(3, 1, 0),
    ...section(5, 1, 0, 1),
    ...section(7, 3, ...text("init"), 0, 1, ...text("update"), 0, 1, ...text("memory"), 2, 0),
    ...section(10, 1, 2, 0, 0x0b),
  ]);
}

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
  // Every object of JavaScript has a "constructor": a cartridge must never reach it.
  for (const [from, name] of [["console_v0", "nothing"], ["console_v0", "constructor"], ["console_v0", "toString"], ["toString", "constructor"], ["constructor", "assign"]]) {
    writeFileSync(file("forbidden"), importing(from, name));
    await checkStops(`forbidden import ${from}.${name}`, file("forbidden"), "forbidden", from, name);
  }
} finally {
  finish();
}
