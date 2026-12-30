// Builds the TypeScript cartridges, then runs them in both hosts.
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
const ROOT = fileURLToPath(new URL("..", import.meta.url));
process.env.EXTRA = join(ROOT, "build");
const { check, checkSameFrames, checkStates, checkStops, finish, native } = await import("../../../software/tests/hosts.mjs");

const file = (name) => join(ROOT, "build", `${name}.wasm`);
const build = (source, name) => {
  // An empty PATH proves that players need neither Node nor any other tool.
  const run = spawnSync(join(ROOT, "cli/target/release/cart"),
    ["build", join(ROOT, source), "-o", file(name), "--runtime", file("runtime"), "--sdk", join(ROOT, "sdk"), "--tsc", join(ROOT, "vendor/typescript/lib/tsc")],
    { encoding: "utf8", env: { PATH: "" } });
  return { ok: run.status === 0, message: (run.stdout + run.stderr).trim() };
};

try {
  for (const [source, name] of [["game/shooter", "shooter-ts"], ["game/stress", "stress"], ["game/planes", "planes"], ["tests/clock", "clock"], ["tests/hang", "hang"], ["tests/bad-runtime", "bad-runtime"]]) {
    const result = build(source, name);
    check(`build ${name}`, result.ok, result.message.split("/").at(-1));
  }
  const badType = build("tests/bad-type", "bad-type");
  check("type errors name file and line", !badType.ok && ["main.ts:6:25", "main.ts:7:14", "main.ts:7:23"].every((p) => badType.message.includes(p)));

  await checkSameFrames("typescript shooter", file("shooter-ts"), "/extra/shooter-ts.wasm", "shooter.inputs");
  await checkSameFrames("1000 sprites", file("stress"), "/extra/stress.wasm", "shooter.inputs");
  await checkSameFrames("planes demo", file("planes"), "/extra/planes.wasm", "planes.inputs");
  await checkSameFrames("clock and randomness", file("clock"), "/extra/clock.wasm", "shooter.inputs");
  check("log writes one line", native(file("clock")).message.includes("log 1 true"));
  await checkStates("typescript shooter", file("shooter-ts"), "/extra/shooter-ts.wasm", "shooter.inputs");
  await checkStates("1000 sprites", file("stress"), "/extra/stress.wasm", "shooter.inputs");
  await checkStates("planes demo", file("planes"), "/extra/planes.wasm", "planes.inputs");
  await checkStates("clock and randomness", file("clock"), "/extra/clock.wasm", "shooter.inputs");
  await checkStops("stuck script", file("hang"), "/extra/hang.wasm", "timeout", "frame 10");
  await checkStops("runtime error", file("bad-runtime"), "/extra/bad-runtime.wasm", "cannot read property 'life'", "enemy.ts:6:26", "main.ts:10:");
} finally {
  finish();
}
