// The window must show what the console computes without one. Nothing appears on the screen and nothing is heard: SDL has drivers for that.
import { spawn, spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { inflateSync } from "node:zlib";
import { removeFolder } from "./remove.mjs";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const [TOOL, WINDOW] = ["fablecart", "fablecart-window"].map((name) => join(ROOT, "target/release", name));
const temp = mkdtempSync(join(tmpdir(), "console-window-"));
const quiet = { ...process.env, SDL_VIDEO_DRIVER: "dummy", SDL_AUDIO_DRIVER: "dummy" };
const cart = (name) => join(ROOT, "build/carts", `${name}.wasm`);
const inputs = (name) => join(ROOT, "tests/inputs", `${name}.inputs`);
const run = (program, ...args) => spawnSync(program, args.map(String), { encoding: "utf8", env: quiet });

let failures = 0;
function check(name, ok, detail) {
  console.log(`${ok ? "PASS" : "FAIL"}  ${name}${detail ? `: ${detail}` : ""}`);
  if (!ok) failures++;
}

/** RGB of a PNG file of 8 bits, as the console writes them. */
function pixels(file) {
  const png = readFileSync(file);
  const chunks = {};
  for (let at = 8; at < png.length; ) {
    const [size, kind] = [png.readUInt32BE(at), png.toString("latin1", at + 4, at + 8)];
    chunks[kind] = Buffer.concat([chunks[kind] ?? Buffer.alloc(0), png.subarray(at + 8, at + 8 + size)]);
    at += size + 12;
  }
  const [width, height, color] = [chunks.IHDR.readUInt32BE(0), chunks.IHDR.readUInt32BE(4), chunks.IHDR[9]];
  const channels = { 2: 3, 3: 1, 6: 4 }[color];
  const stride = width * channels;
  const raw = inflateSync(chunks.IDAT);
  const flat = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) {
    const method = raw[y * (stride + 1)];
    for (let i = 0; i < stride; i++) {
      const at = y * stride + i;
      const a = i >= channels ? flat[at - channels] : 0;
      const b = y ? flat[at - stride] : 0;
      const c = y && i >= channels ? flat[at - stride - channels] : 0;
      const [da, db, dc] = [Math.abs(b - c), Math.abs(a - c), Math.abs(a + b - 2 * c)];
      const near = da <= db && da <= dc ? a : db <= dc ? b : c;
      flat[at] = raw[y * (stride + 1) + 1 + i] + [0, a, b, (a + b) >> 1, near][method];
    }
  }
  const rgb = Buffer.alloc(width * height * 3);
  for (let i = 0; i < width * height; i++) {
    const from = color === 3 ? chunks.PLTE.subarray(flat[i] * 3) : flat.subarray(i * channels);
    from.copy(rgb, i * 3, 0, 3);
  }
  return rgb;
}

const hashes = (name, script, frames) => {
  const file = join(temp, "hashes.txt");
  run(TOOL, "run", cart(name), "--inputs", script, "--frames", frames, "--hashes", file);
  return readFileSync(file, "utf8");
};

try {
  for (const [name, script] of [["planes", "planes"], ["shooter", "shooter"], ["voxel-ts", "voxel"], ["duel", "duel"], ["clock", "seed"]]) {
    const [raw, png, kept] = ["picture.raw", "picture.png", `played-${name}`].map((file) => join(temp, file));
    const frames = 300;
    const shown = run(WINDOW, cart(name), "--inputs", inputs(script), "--frames", frames, "--picture", raw, "--record", kept);
    run(TOOL, "run", cart(name), "--inputs", inputs(script), "--frames", frames, "--png", png);
    const rgba = shown.status === 0 ? readFileSync(raw) : Buffer.alloc(0);
    const rgb = Buffer.from(rgba.filter((_, i) => i % 4 !== 3));
    check(`${name}, the window shows the picture of the console`, rgb.equals(pixels(png)), shown.stderr);
    const again = join(kept, "1.inputs");
    check(`${name}, a game recorded in the window plays the same`, existsSync(again) && hashes(name, again, frames) === hashes(name, inputs(script), frames), shown.stdout.trim());
  }

  // Without a script, as a player: this game writes a random number on the screen. Nobody presses a button, so nothing is recorded here.
  const drawn = [1, 2].map((game) => {
    const raw = join(temp, `live-${game}.raw`);
    run(WINDOW, cart("clock"), "--frames", 60, "--picture", raw);
    return readFileSync(raw);
  });
  check("two games in the window have other random numbers", !drawn[0].equals(drawn[1]));

  const saves = join(temp, "saves");
  const play = (...more) => run(WINDOW, cart("duel"), "--inputs", inputs("duel"), "--saves", saves, ...more);
  play("--frames", 600);
  const files = existsSync(saves) ? readdirSync(saves) : [];
  check("the save of a game stays, alone in its file", files.length === 1 && /^[a-z0-9-]+\.save$/.test(files[0]), files.join());
  play("--frames", 60, "--record", join(temp, "second"));
  check("the next game finds it", readFileSync(join(temp, "second/1.inputs"), "utf8").includes("\nsave "));

  const report = join(temp, "report.json");
  run(WINDOW, cart("planes"), "--inputs", inputs("planes"), "--frames", 120, "--report", report);
  const { times, sound } = JSON.parse(readFileSync(report, "utf8"));
  check("the window measures its frames", times.length === 120 && sound.gaps >= 0);

  // The programs of a game are translated once, and the engine of the scripts once for every game.
  const translated = join(temp, "translated");
  const kept = () => (existsSync(translated) ? readdirSync(translated).sort() : []);
  const picture = (name, script) => {
    const file = join(temp, "translated.raw");
    const { status, stderr } = run(WINDOW, cart(name), "--inputs", inputs(script), "--frames", 120, "--translated", translated, "--picture", file);
    return status === 0 ? readFileSync(file) : Buffer.from(stderr);
  };
  const first = picture("shooter-ts", "shooter");
  const engine = kept();
  check("a game keeps its translated programs", engine.length === 1 && engine[0].endsWith(".code"), engine.join());
  check("the next opening plays the same", picture("shooter-ts", "shooter").equals(first) && kept().join() === engine.join());
  picture("pictures-ts", "pictures");
  check("another game in TypeScript finds the engine", kept().join() === engine.join(), kept().join());
  const program = join(translated, engine[0]);
  const whole = readFileSync(program);
  writeFileSync(program, Buffer.concat([whole.subarray(0, 5000), Buffer.alloc(100, 0xcc), whole.subarray(5100)]));
  check("a damaged program is never played, and made again", picture("shooter-ts", "shooter").equals(first) && readFileSync(program).equals(whole));

  // What the installation does, in the home folder of nobody.
  const fresh = join(temp, "fresh");
  mkdirSync(fresh);
  const prepared = spawnSync(TOOL, ["prepare"], { encoding: "utf8", env: { ...process.env, HOME: fresh } });
  const place = join(fresh, ".local/share/fablecart/translated");
  const ready = existsSync(place) ? readdirSync(place).sort().join() : "";
  check("the engine is prepared at the installation", prepared.stdout.includes('"prepared": true') && ready !== "", prepared.stdout.trim());
  for (const name of ["shooter-ts", "voxel-ts"]) {
    run(WINDOW, cart(name), "--frames", 1, "--translated", place);
    check(`${name}, nothing is left to translate at the first game`, readdirSync(place).sort().join() === ready);
  }

  const stuck = run(WINDOW, cart("hang"), "--frames", 60);
  check("a stuck game is stopped and explained", stuck.status === 1 && stuck.stdout.startsWith("stopped: "), stuck.stdout.trim());
  const none = spawnSync(WINDOW, [cart("planes")], { encoding: "utf8", env: { ...quiet, SDL_VIDEO_DRIVER: "absent" } });
  check("without a screen, the window says so with its own code", none.status === 3, none.stderr.trim());
  const missing = run(WINDOW, join(temp, "missing.wasm"));
  check("a missing file is named before any window", missing.status === 1 && missing.stderr.includes("missing.wasm"), missing.stderr.trim());

  // The menu, without a cartridge: the games of a player, one of them made for a later console, and a file that is not a game.
  const shelf = join(temp, "shelf");
  const size = (n) => (n < 128 ? [n] : [(n & 127) | 128, ...size(n >> 7)]);
  const withFile = (cartridge, name, content) => {
    const body = Buffer.concat([Buffer.from([...size(name.length + 4)]), Buffer.from(`res:${name}`), content]);
    return Buffer.concat([cartridge, Buffer.from([0, ...size(body.length)]), body]);
  };
  const image = readFileSync(join(ROOT, "../games/cat-burglar/game/cover.png"));
  const duel = readFileSync(cart("duel"));
  mkdirSync(join(shelf, "games/first/dist"), { recursive: true });
  mkdirSync(join(shelf, "games/first/game"));
  writeFileSync(join(shelf, "games/first/dist/first.wasm"), withFile(duel, "*cover.png", image));
  writeFileSync(join(shelf, "second.wasm"), withFile(duel, "*console", Buffer.from("99.0.0")));
  writeFileSync(join(shelf, "third.wasm"), "not a game");
  const menu = (script, frames, cwd = shelf, ...more) => {
    const [file, raw] = [join(temp, "menu.inputs"), join(temp, "menu.raw")];
    writeFileSync(file, script);
    const { status, stdout, stderr } = spawnSync(WINDOW, ["--inputs", file, "--frames", String(frames), "--picture", raw, ...more], { encoding: "utf8", env: quiet, cwd });
    return { status, said: stdout.trim() + stderr.trim(), picture: status === 0 ? readFileSync(raw) : Buffer.alloc(0) };
  };
  const [skip, open] = ["5 a", "10 a"];
  const list = menu(`${skip}\n${open}\n`, 200);
  const cover = pixels(join(ROOT, "../games/cat-burglar/game/cover.png"));
  // A pixel of the list against the four of the cover that it replaces.
  const far = Math.max(...Array.from({ length: 160 * 120 * 3 }, (_, i) => {
    const [x, y, c] = [Math.floor(i / 3) % 160, Math.floor(i / 480), i % 3];
    const four = [0, 1, 320, 321].reduce((sum, by) => sum + cover[(y * 640 + x * 2 + by) * 3 + c], 0) / 4;
    return Math.abs(four - (list.picture[((y + 29) * 320 + x + 152) * 4 + c] ?? 999));
  }));
  check("the list of the games shows a cover", list.status === 0 && far < 48, `${far} ${list.said}`);
  check("the menu tells which game was chosen", menu(`${skip}\n${open}\n100 a`, 300).said === `chosen: ${join(shelf, "games/first/dist/first.wasm")}`);
  const later = menu(`${skip}\n${open}\n100 down\n110 a\n120 a`, 300);
  check("a game for a later console asks first", later.said === "" && later.status === 0, later.said);
  const tried = menu(`${skip}\n${open}\n100 down\n110 a\n120 right\n130 a`, 300);
  check("the player may try it", tried.said === `chosen: ${join(shelf, "second.wasm")}`, tried.said);
  const wrong = menu(`${skip}\n${open}\n100 up\n110 a`, 300);
  check("a file that is not a game is not opened", wrong.said === "" && wrong.status === 0, wrong.said);
  const dates = join(temp, "played.txt");
  writeFileSync(dates, `${Math.floor(Date.now() / 1000)} ${join(shelf, "second.wasm")}\n`);
  const last = menu(`${skip}\n${open}\n100 a\n110 right\n120 a`, 300, shelf, "--played", dates);
  check("the last game played comes first", last.said === `chosen: ${join(shelf, "second.wasm")}`, last.said);
  const bare = join(temp, "bare");
  mkdirSync(bare);
  check("without a game, the menu still opens and quits", menu(`${skip}\n${open}\n20 a\n30 b\n40 up\n50 a`, 300, bare).status === 0);

  // The command opens it, and tells how the game ended. SDL takes SIGTERM for a player who closes the window.
  const home = join(temp, "home");
  mkdirSync(home);
  copyFileSync(cart("duel"), join(home, "received.wasm"));
  const command = (env, ...more) => spawn(TOOL, ["play", "received.wasm", ...more], { cwd: home, env: { ...quiet, HOME: home, ...env } });
  const ended = (child) => new Promise((resolve) => {
    let text = "";
    child.stdout.on("data", (part) => (text += part));
    child.once("exit", (code) => resolve({ code, text }));
  });
  const played = command({});
  const end = ended(played);
  await new Promise((resolve) => setTimeout(resolve, 3000));
  const inside = spawnSync("pgrep", ["-P", played.pid, "-f", "fablecart-window"], { encoding: "utf8" }).stdout.trim();
  check("play opens the window", /^\d+$/.test(inside), inside);
  if (inside) process.kill(Number(inside), "SIGTERM");
  else played.kill();
  const { code, text } = await end;
  check("play ends with the window", code === 0 && JSON.parse(text).ok, text);
  for (const [name, env, more] of [["without a screen, play serves the page", { SDL_VIDEO_DRIVER: "absent" }, []], ["play --browser serves the page", {}, ["--browser"]]]) {
    const served = command(env, ...more);
    const answer = await new Promise((resolve) => {
      let all = "";
      served.stdout.on("data", (part) => (all += part).trimEnd().endsWith("}") && resolve(all));
      served.once("exit", () => resolve(all));
      setTimeout(() => resolve(all), 10_000).unref();
    });
    check(name, answer.includes('"url"'), answer);
    served.kill();
  }
} finally {
  removeFolder(temp);
}
process.exit(failures ? 1 : 0);
