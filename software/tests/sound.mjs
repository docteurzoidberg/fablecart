// Sound: the same in both hosts, readable reports, clear errors, and a live run in the browser.
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { check, checkSameFrames, checkStates, checkStops, file, broken, finish, listen, native } from "./hosts.mjs";
const ROOT = fileURLToPath(new URL(".", import.meta.url));
const build = (name) => spawnSync(join(ROOT, "cart.sh"), [join(ROOT, "carts", name), file(name)], { encoding: "utf8" });
const temp = mkdtempSync(join(tmpdir(), "sound-"));
const reportOf = (cart, inputs) => {
  const out = join(temp, "report.txt");
  const run = native(cart, inputs, "--sound-report", out, "--wav", join(temp, "sound.wav"));
  return run.ok ? readFileSync(out, "utf8") : run.message;
};

try {
  // Frame hashes include the sound.
  await checkSameFrames("sound room", file("room"), "room", "sounds.inputs");
  await checkStates("sound room", file("room"), "room", "sounds.inputs");

  const room = reportOf(file("room"), "sounds.inputs");
  const SOUNDS = ["coin", "jump", "shoot", "hit", "explosion", "power", "alarm", "laser", "organ", "pluck", "snare", "engine"];
  check("every sound of the room is played", SOUNDS.every((name) => room.includes(`sound "${name}"`)));
  check("the room has no sound problem", !room.includes("WARNING"), room.split("\n")[1]);
  const wav = readFileSync(join(temp, "sound.wav"));
  check("the WAV file holds 10 seconds", wav.length === 44 + 600 * 800 * 4 && wav.toString("latin1", 0, 4) === "RIFF");
  const rust = reportOf(file("shooter"), "shooter.inputs");
  check("the Rust shooter plays its song and its effects", ['song "theme"', 'sound "shoot"', 'sound "explosion"'].every((t) => rust.includes(t)));

  build("too-loud");
  const loud = reportOf(file("too-loud"));
  for (const expected of [
    "clipping: ", "first at frame 10,", 'not played: "quiet", every voice was more important, 1 times, first at frame 110',
    'cut: "loud" lost its voice to "boss", 1 times, first at frame 120', "silence: frames 20",
  ]) check(`the report finds "${expected}"`, loud.includes(expected));

  build("bad-sounds");
  await checkStops("error in the sound file", file("bad-sounds"), "bad-sounds", "sounds.txt: line 3: unknown wave \"sqare\"", "main.ts:4:3");
  build("bad-name");
  await checkStops("unknown sound", file("bad-name"), "bad-name", 'no sound is named "lood", known sounds: loud, quiet, boss', "main.ts:8:");
  const note = build("bad-note");
  check("a wrong note is found by the types", note.status !== 0 && note.stderr.includes("main.ts:6:"), note.stderr.trim().split("\n")[0]);

  const live = await listen("room", 8);
  const { waiting, gaps, peak } = live.sound ?? {};
  check("live sound in the browser", live.ok && peak > 0.05 && gaps <= 2 && waiting < 70, live.ok ? `${waiting?.toFixed(0)} ms waiting, ${gaps} gaps, peak ${peak?.toFixed(2)}` : live.message);
} catch (error) {
  broken(error);
} finally {
  rmSync(temp, { recursive: true, force: true });
  finish();
}
