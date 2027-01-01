// Builds the TypeScript cartridges, then runs them in both hosts.
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { check, checkSameFrames, checkStates, checkStops, file, broken, finish, native } from "./hosts.mjs";
const ROOT = fileURLToPath(new URL("..", import.meta.url));
const TYPESCRIPT = join(ROOT, "languages/typescript");
const build = (name) => {
  // An empty PATH proves that players need neither Node nor any other tool.
  const run = spawnSync(join(ROOT, "target/release/cart"),
    ["build", join(ROOT, "tests/carts", name), "-o", file(name), "--runtime", join(ROOT, "build/engine/runtime.wasm"), "--sdk", join(TYPESCRIPT, "sdk"), "--tsc", join(TYPESCRIPT, "vendor/typescript/lib/tsc")],
    { encoding: "utf8", env: { PATH: "" } });
  return { ok: run.status === 0, message: (run.stdout + run.stderr).trim() };
};

try {
  for (const name of ["shooter-ts", "stress", "planes", "clock", "hang-ts", "bad-runtime", "deep-ts"]) {
    const result = build(name);
    check(`build ${name}`, result.ok, result.message.split("/").at(-1));
  }
  const badType = build("bad-type");
  check("type errors name file and line", !badType.ok && ["main.ts:6:25", "main.ts:7:14", "main.ts:7:23"].every((p) => badType.message.includes(p)));

  await checkSameFrames("typescript shooter", file("shooter-ts"), "shooter-ts", "shooter.inputs");
  await checkSameFrames("1000 sprites", file("stress"), "stress", "shooter.inputs");
  await checkSameFrames("planes demo", file("planes"), "planes", "planes.inputs");
  const usual = await checkSameFrames("clock and randomness", file("clock"), "clock", "shooter.inputs");
  const seeded = await checkSameFrames("other random numbers", file("clock"), "clock", "seed.inputs");
  check("a seed changes every picture", seeded.hashes.every((hash, frame) => hash !== usual.hashes[frame]));
  check("log writes one line", native(file("clock")).message.includes("log 1 true"));
  await checkStates("typescript shooter", file("shooter-ts"), "shooter-ts", "shooter.inputs");
  await checkStates("1000 sprites", file("stress"), "stress", "shooter.inputs");
  await checkStates("planes demo", file("planes"), "planes", "planes.inputs");
  await checkStates("clock and randomness", file("clock"), "clock", "shooter.inputs");
  await checkStops("stuck script", file("hang-ts"), "hang-ts", "timeout", "frame 10");
  await checkStops("runtime error", file("bad-runtime"), "bad-runtime", "cannot read property 'life'", "enemy.ts:6:26", "main.ts:10:");
  const [reached] = native(file("deep-ts")).message.match(/reached [\d ]+\./) ?? ["nothing"];
  await checkStops(`calls inside each other, ${reached}`, file("deep-ts"), "deep-ts", reached);
} catch (error) {
  broken(error);
} finally {
  finish();
}
