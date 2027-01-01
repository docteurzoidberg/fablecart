// The same library file, used by a Rust game and by a TypeScript game, in both hosts.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { check, checkSameFrames, checkStates, checkStops, file, broken, finish, native } from "./hosts.mjs";
const ROOT = fileURLToPath(new URL(".", import.meta.url));
const INPUTS = "voxel.inputs";
const OBJECTS = "objects.inputs";

try {
  const library = readFileSync(join(ROOT, "../build/libraries/voxel.wasm"));
  check("both games hold the same library file", ["voxel-rust", "voxel-ts"].every((name) => readFileSync(file(name)).includes(library)), `${library.length} bytes`);
  const [rust, script] = ["voxel-rust", "voxel-ts"].map((name) => native(file(name), INPUTS).hashes.join());
  check("Rust and TypeScript draw the same pictures", rust.length > 0 && rust === script);
  for (const name of ["voxel-rust", "voxel-ts"]) {
    await checkSameFrames(name, file(name), name, INPUTS);
    await checkStates(name, file(name), name, INPUTS);
  }

  // Models and cubes, partly hidden by the ground.
  await checkSameFrames("objects", file("objects"), "objects", OBJECTS);
  await checkStates("objects", file("objects"), "objects", OBJECTS);

  // Textures of sprites.txt on the ground, shown, taken away and shown again.
  await checkSameFrames("textures", file("textures"), "textures", INPUTS);
  await checkStates("textures", file("textures"), "textures", INPUTS);

  // A program that was not packed asks for a library that is not there.
  await checkStops("missing library", file("unpacked"), "unpacked", "voxel");

  const build = spawnSync(join(ROOT, "cart.sh"), [join(ROOT, "carts/bad-call"), file("bad-call")], { encoding: "utf8" });
  check("wrong library calls are found by the types", build.status !== 0 && ["main.ts:4:3", "main.ts:5:10"].every((p) => build.stderr.includes(p)), build.stderr.trim());
} catch (error) {
  broken(error);
} finally {
  finish();
}
