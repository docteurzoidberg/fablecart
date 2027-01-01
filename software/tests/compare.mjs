// Compares the browser host with the command without a window, frame by frame.
import { readFileSync, writeFileSync } from "node:fs";
import { deflateRawSync } from "node:zlib";
import { check, checkSameFrames, checkStates, checkStops, file, broken, finish, native } from "./hosts.mjs";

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

const number = (value) => {
  const bytes = Buffer.alloc(4);
  bytes.writeUInt32LE(value);
  return bytes;
};

/** A cartridge with one more file, compressed as in a published game. */
function withFile(cart, name, content) {
  const size = (value) => Buffer.from([value & 127 | 128, value >> 7 & 127 | 128, value >> 14 & 127]);
  const body = Buffer.concat([size(name.length + 4), Buffer.from(`res:${name}`), Buffer.from("FZIP"), number(content.length), deflateRawSync(content)]);
  return Buffer.concat([cart, Buffer.from([0]), size(body.length), body]);
}

try {
  await checkSameFrames("rust shooter", file("shooter"), "shooter", "shooter.inputs");
  await checkStates("rust shooter", file("shooter"), "shooter", "shooter.inputs");
  await checkSameFrames("hard state", file("hard-state"), "hard-state", "shooter.inputs");
  await checkStates("hard state", file("hard-state"), "hard-state", "shooter.inputs");
  await checkSameFrames("impossible values", file("impossible"), "impossible", "shooter.inputs");
  await checkStates("impossible values", file("impossible"), "impossible", "shooter.inputs");
  const said = native(file("impossible")).message;
  const named = ["set_color", "clear", "rect", "text", "draw_to", "plane_off", "plane_bitmap", "plane_tiles", "plane_colors", "set_map", "set_tile", "tile", "scroll", "scroll_line", "transform", "floor", "sprite", "button", "button_pressed", "button_name", "mouse"];
  const silent = named.filter((name) => !said.split("\n").some((line) => line.startsWith(`warning: ${name}`) && /does not exist|do not exist/.test(line)));
  check("each function names the value that it refuses", silent.length === 0, silent.join());
  const heavy = await checkSameFrames("too heavy", file("heavy"), "heavy", "shooter.inputs");
  const turns = (from, to) => heavy.turns.slice(from, to).reduce((a, b) => a + b, 0);
  check("too heavy, a loading waits, then a heavy frame is paid back", turns(60, 61) === 5 && turns(61, 200) === 139);
  check("too heavy, 200 frames at 150 percent", Math.abs(turns(200, 400) - 300) < 10, `${turns(200, 400)} turns`);
  await checkStates("too heavy", file("heavy"), "heavy", "shooter.inputs");
  await checkStops("stuck cartridge", file("hang"), "hang", "timeout", "frame 10");
  await checkStops("endless calls", file("deep"), "deep", "update, frame 10: too many calls inside each other");
  await checkStops("unknown ABI", file("future"), "future", "console_v9");
  // Every object of JavaScript has a "constructor": a cartridge must never reach it.
  for (const [from, name] of [["console_v0", "nothing"], ["console_v0", "constructor"], ["console_v0", "toString"], ["toString", "constructor"], ["constructor", "assign"]]) {
    writeFileSync(file("forbidden"), importing(from, name));
    await checkStops(`forbidden import ${from}.${name}`, file("forbidden"), "forbidden", from, name);
  }
  // The console knows this one, with another number of arguments.
  writeFileSync(file("forbidden"), importing("console_v0", "clear"));
  await checkStops("other arguments", file("forbidden"), "forbidden", "console_v0.clear", "with other numbers");
  const picture = Buffer.concat([Buffer.from("FIMG"), Buffer.from([0, 4, 0, 4]), Buffer.alloc(1 << 20, 1)]);
  const bomb = withFile(readFileSync(file("greedy")), "a.png", picture);
  writeFileSync(file("greedy-files"), withFile(bomb, "sprites.txt", Buffer.from("sheet s file=a.png size=1x1\n")));
  await checkStops("too much is described", file("greedy-files"), "greedy-files", "sprites.txt:1: too much is described: 1048592");
  const written = native(file("greedy-files")).message;
  check("messages without end are cut", written.length < 6 * 64 * 1024 && written.includes("warning: log: more than 64 KB in one frame"), `${written.length} letters`);
} catch (error) {
  broken(error);
} finally {
  finish();
}
