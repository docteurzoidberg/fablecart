// Plays the games that players already have, as they were sent to the site, in both hosts: since the contract is frozen, they keep their pictures, their sounds and
// their costs. `published/NAME.wasm` is never built again; `published/NAME@TRIAL.inputs` holds the buttons of one play of it.
// A difference is a mistake of the console, not of the fingerprints. `--add` only writes those that are missing: a new game, or a new play.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { browser, check, broken, finish, native, playFrames } from "./hosts.mjs";

const FOLDER = fileURLToPath(new URL("published", import.meta.url));
const LIST = join(FOLDER, "fingerprints.json");
/** One fingerprint for so many frames: a failure tells where to look, and the file stays small. */
const BLOCK = 250;
const known = JSON.parse(readFileSync(LIST, "utf8"));
const adding = process.argv.includes("--add");
const wanted = process.argv.slice(2).filter((word) => !word.startsWith("--"));

const digest = (lines) => {
  const blocks = [];
  for (let at = 0; at < lines.length; at += BLOCK) blocks.push(createHash("sha256").update(lines.slice(at, at + BLOCK).join("\n")).digest("hex").slice(0, 16));
  return blocks;
};
const fingerprint = (run) => ({
  frames: run.hashes.length,
  turns: run.turns.reduce((a, b) => a + b, 0),
  points: run.points.reduce((a, b) => a + b, 0),
  shown: digest(run.hashes),
  work: digest(run.points.map((points, frame) => `${points} ${run.turns[frame]}`)),
});
/** Until the last button, and five seconds more. */
const length = (inputs) => Math.max(...[...inputs.matchAll(/^(\d+)(?:-(\d+))?/gm)].map((rule) => Number(rule[2] ?? rule[1]))) + 300;

function compare(name, run, expected) {
  if (!run.ok) return check(name, false, run.message.split("\n").at(-1));
  const found = fingerprint(run);
  const wrong = { shown: "pictures or sounds", work: "costs" };
  const differences = Object.keys(wrong).flatMap((kind) => {
    const block = expected[kind].findIndex((print, i) => print !== found[kind][i]);
    return block < 0 ? [] : [`other ${wrong[kind]} from frames ${block * BLOCK} to ${Math.min((block + 1) * BLOCK, expected.frames) - 1}`];
  });
  if (found.frames !== expected.frames) differences.push(`${found.frames} frames instead of ${expected.frames}`);
  check(name, differences.length === 0, differences.join(", ") || `${found.frames} frames`);
}

try {
  const plays = readdirSync(FOLDER).filter((file) => file.endsWith(".inputs")).map((file) => file.slice(0, -7)).filter((play) => wanted.length === 0 || wanted.some((word) => play.startsWith(word)));
  check("something to play", plays.length > 0, `${plays.length} plays`);
  const silent = readdirSync(FOLDER).filter((file) => file.endsWith(".wasm") && !readdirSync(FOLDER).some((other) => other.startsWith(`${file.slice(0, -5)}@`)));
  check("every game is played", silent.length === 0, silent.join(", "));
  for (const play of plays) {
    const game = play.split("@")[0];
    const inputs = `../published/${play}.inputs`;
    if (!known[play] && !adding) {
      check(play, false, "no fingerprint, use --add");
      continue;
    }
    playFrames(known[play]?.frames ?? length(readFileSync(join(FOLDER, `${play}.inputs`), "utf8")));
    const alone = native(join(FOLDER, `${game}.wasm`), inputs);
    if (!known[play] && alone.ok) known[play] = fingerprint(alone);
    if (known[play]) compare(`${play}, native`, alone, known[play]);
    else check(`${play}, native`, false, alone.message);
    if (known[play]) compare(`${play}, browser`, await browser(`../published/${game}`, inputs), known[play]);
  }
  if (adding) {
    const lines = Object.keys(known).sort().map((play) => `${JSON.stringify(play)}: ${JSON.stringify(known[play])}`);
    writeFileSync(LIST, `{\n${lines.join(",\n")}\n}\n`);
  }
} catch (error) {
  broken(error);
} finally {
  finish();
}
