// Pictures described by files, gamepads and saves: same result in both languages, in both hosts and after going back.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { browser, check, checkSameFrames, checkStates, file, broken, finish, native } from "./hosts.mjs";
import { padChecks } from "./pads.mjs";

try {
  const [rust, script] = ["pictures-rust", "pictures-ts"].map((name) => native(file(name), "pictures.inputs").hashes.join());
  check("Rust and TypeScript show the same pictures", rust.length > 0 && rust === script);
  // The published form of a TypeScript game: same game, no source.
  const hidden = native(file("pictures-ts-hidden"), "pictures.inputs");
  check("a game without its source shows the same pictures", hidden.hashes.join() === script);
  const [open, closed] = ["pictures-ts", "pictures-ts-hidden"].map((name) => readFileSync(file(name), "latin1"));
  const source = ["Math.max(0, Math.min(width - 320", "The flower turns around its foot"];
  check("and its source is not in the file", source.every((text) => open.includes(text) && !closed.includes(text)));
  for (const [name, inputs] of [["pictures-rust", "pictures.inputs"], ["pictures-ts", "pictures.inputs"], ["pictures-ts-hidden", "pictures.inputs"], ["duel", "duel.inputs"], ["look", "look.inputs"], ["names", "names.inputs"]]) {
    await checkSameFrames(name, file(name), name, inputs);
    await checkStates(name, file(name), name, inputs);
  }

  const kept = join(tmpdir(), `duel-${process.pid}.save`);
  native(file("duel"), "duel.inputs", "--end-save", kept);
  const save = readFileSync(kept, "utf8");
  check("a game keeps something for its player", JSON.parse(save).best > 1, save);
  const first = await browser("duel", "duel.inputs", "&persist=1");
  check("the browser keeps the same thing", first.playerSave === save, first.playerSave);
  // Same browser profile, but a new page: the game starts with its save, as with --start-save.
  const second = await browser("duel", "duel.inputs", "&persist=1");
  const again = native(file("duel"), "duel.inputs", "--start-save", kept);
  check("the save is found when the page opens again", second.hashes.join() === again.hashes.join() && second.hashes.join() !== first.hashes.join());
  // Another build of the game has the same id.
  writeFileSync(file("duel-2"), Buffer.concat([readFileSync(file("duel")), Buffer.from([0, 3, 2, 104, 105])]));
  const newer = await browser("duel-2", "duel.inputs", "&persist=1");
  check("and by a new version of the game", newer.hashes.join() === again.hashes.join(), newer.message);
  const replay = await browser("duel", "duel.inputs");
  check("a replay ignores it", replay.hashes.join() === first.hashes.join());
  for (const [name, ok] of padChecks) check(name, ok);
} catch (error) {
  broken(error);
} finally {
  finish();
}
