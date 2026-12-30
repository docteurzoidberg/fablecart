// The same library file, used by a Rust game and by a TypeScript game, in both hosts.
import { spawnSync } from "node:child_process";
import { copyFileSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
const ROOT = fileURLToPath(new URL("..", import.meta.url));
process.env.EXTRA = join(ROOT, "build");
const { check, checkSameFrames, checkStates, checkStops, finish, native } = await import("../../../software/tests/hosts.mjs");
const TOOLS = join(ROOT, "../p3-typescript");
const file = (name) => join(ROOT, "build", `${name}.wasm`);
const INPUTS = "voxel.inputs";
const OBJECTS = "objects.inputs";

try {
  const library = readFileSync(file("libraries/voxel"));
  check("both games hold the same library file", ["voxel-rust", "voxel-ts"].every((name) => readFileSync(file(name)).includes(library)), `${library.length} bytes`);
  const [rust, script] = ["voxel-rust", "voxel-ts"].map((name) => native(file(name), INPUTS).hashes.join());
  check("Rust and TypeScript draw the same pictures", rust.length > 0 && rust === script);
  for (const name of ["voxel-rust", "voxel-ts"]) {
    await checkSameFrames(name, file(name), `/extra/${name}.wasm`, INPUTS);
    await checkStates(name, file(name), `/extra/${name}.wasm`, INPUTS);
  }

  // Models and cubes, partly hidden by the ground.
  await checkSameFrames("objects", file("objects"), "/extra/objects.wasm", OBJECTS);
  await checkStates("objects", file("objects"), "/extra/objects.wasm", OBJECTS);

  // Textures of sprites.txt on the ground, shown, taken away and shown again.
  await checkSameFrames("textures", file("textures"), "/extra/textures.wasm", INPUTS);
  await checkStates("textures", file("textures"), "/extra/textures.wasm", INPUTS);

  // A program that was not packed asks for a library that is not there.
  copyFileSync(join(ROOT, "target/wasm32-unknown-unknown/release/voxel_rust.wasm"), file("unpacked"));
  await checkStops("missing library", file("unpacked"), "/extra/unpacked.wasm", "voxel");

  const build = spawnSync(join(TOOLS, "cli/target/release/cart"),
    ["build", join(ROOT, "tests/bad-call"), "-o", file("bad-call"), "--runtime", join(TOOLS, "build/runtime.wasm"), "--sdk", join(TOOLS, "sdk"),
      "--tsc", join(TOOLS, "vendor/typescript/lib/tsc"), "--libraries", join(ROOT, "build/libraries")], { encoding: "utf8" });
  check("wrong library calls are found by the types", build.status !== 0 && ["main.ts:4:3", "main.ts:5:10"].every((p) => build.stderr.includes(p)), build.stderr.trim());
} finally {
  finish();
}
