// login, publish and logout, against a pretended site that answers like the real one. Then what a computer without Rust is told.
import { spawn, spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createHash, randomBytes } from "node:crypto";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";
import { removeFolder } from "./remove.mjs";

const TOOL = fileURLToPath(new URL("../target/release/fablecart", import.meta.url));
const KEY = "7K2M9-QX4TR-W8HNB-5JPDE-3VYGA";
const temp = mkdtempSync(join(tmpdir(), "site-"));
let failures = 0;
const check = (name, ok, detail) => {
  console.log(`${ok ? "PASS" : "FAIL"}  ${name}${ok || !detail ? "" : `: ${typeof detail === "string" ? detail : JSON.stringify(detail)}`}`);
  if (!ok) failures++;
};

/** The games that this site holds, by their fingerprint, and what it was asked. */
const kept = new Map();
let asked = [];
let answers = () => undefined;
const server = createServer(async (request, response) => {
  const parts = [];
  for await (const part of request) parts.push(part);
  const body = Buffer.concat(parts);
  asked.push({ path: request.url, bytes: body.length, type: request.headers["content-type"], length: request.headers["content-length"] });
  const say = (code, value) => response.writeHead(code, { "content-type": "application/json" }).end(typeof value === "string" ? value : JSON.stringify(value));
  const special = answers(request);
  if (special) return special.location ? response.writeHead(302, special).end() : say(...special);
  if (request.headers.authorization !== `Bearer ${KEY}`) return say(401, { statusCode: 401, message: "This key does not work.", data: { reason: "key" } });
  if (request.url === "/api/v1/player") return say(200, { name: "nora" });
  if (body.length === 0) return say(400, { statusCode: 400, message: "No cartridge.", data: { reason: "empty" } });
  const print = createHash("sha256").update(body).digest("hex");
  const state = kept.get("print") === print ? "unchanged" : kept.size ? "updated" : "new";
  const version = (kept.get("version") ?? 0) + (state === "unchanged" ? 0 : 1);
  if (request.url === "/api/v1/games") kept.set("print", print).set("version", version);
  say(state === "new" && request.url === "/api/v1/games" ? 201 : 200, { state, title: "Game", version, address: `${site}/u/nora/game`, later: "ignored" });
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
const site = `http://localhost:${server.address().port}`;

const home = join(temp, "home");
mkdirSync(home);
const environment = { ...process.env, HOME: home, LOCALAPPDATA: join(home, "AppData") };
const start = (program, args, cwd, input, env = environment) =>
  new Promise((resolve) => {
    const child = spawn(program, args, { cwd, env });
    let text = "";
    child.stdout.on("data", (part) => (text += part));
    child.stderr.on("data", (part) => (text += part));
    // As a person: not before the question.
    if (input) child.stdout.on("data", () => input.length && text.includes(input[0][0]) && child.stdin.write(input.shift()[1]));
    else child.stdin.end();
    child.on("close", (code) => {
      let answer = {};
      try {
        answer = JSON.parse(text.slice(text.search(/^\{/m)));
      } catch {}
      resolve({ code, text, ...answer });
    });
  });
const run = (cwd, ...args) => start(TOOL, args, cwd);
/** In a terminal, where a person types. */
const typed = (cwd, input, ...args) => start("script", ["-qec", [TOOL, ...args].map((word) => `'${word}'`).join(" "), "/dev/null"], cwd, input);
const files = (folder) => readdirSync(folder, { recursive: true, withFileTypes: true }).filter((file) => file.isFile()).map((file) => join(file.parentPath, file.name));

try {
  const game = join(temp, "game");
  spawnSync(TOOL, ["new", game, "--language", "typescript"], { env: environment });

  check("publish needs a key first", (await run(game, "publish")).error?.includes("login"));
  const usual = await run(temp, "login");
  check("the command knows the address of the site", usual.code === 1 && usual.error.includes(" login` in their own terminal"), usual.text);
  const agent = await run(temp, "login", "--site", site);
  check("an agent cannot type the key", agent.code === 1 && agent.error.includes("only the player") && agent.error.includes(`login --site ${site}`), agent.text);
  check("the key does not travel in clear", (await run(temp, "login", "--site", "http://games.example.org")).error?.includes("not the address of a site"));
  const wrong = await typed(temp, [["not shown", "AAAAA-BBBBB-CCCCC\n"]], "login", "--site", site);
  const account = join(home, process.platform === "darwin" ? "Library/Application Support/Fablecart" : ".local/share/fablecart", "data/account.json");
  check("a wrong key is refused, and not kept", wrong.step === "login" && wrong.error === "This key does not work." && wrong.reason === "key" && !existsSync(account), wrong.text);
  const right = await typed(temp, [["not shown", `${KEY.toLowerCase().toUpperCase()}\n`]], "login", "--site", `${site}/`);
  check("the player types their key", right.ok && right.player === "nora" && right.site === site, right.text);
  check("the key is never shown", !right.text.includes(KEY));
  check("nobody else can read it", existsSync(account) && (statSync(account).mode & 0o777) === 0o600);

  asked = [];
  const first = await run(game, "publish");
  check("a new game waits for the agreement of the player", first.ok && first.sent === false && first.address === `${site}/u/nora/game` && first.next.includes(`--agreed ${first.address}`) && kept.size === 0, first.text);
  check("it was tried only", asked.map(({ path }) => path).join() === "/api/v1/player,/api/v1/games/trial" && asked[1].type === "application/wasm" && Number(asked[1].length) === asked[1].bytes, asked);
  const other = await run(game, "publish", "--agreed", `${site}/u/nora/another`);
  check("another address is not agreed to", other.code === 1 && other.error.includes("nothing was sent") && kept.size === 0, other.text);
  const no = await typed(game, [["yes or no", "no\n"]], "publish");
  check("a person can say no", no.ok && no.sent === false && kept.size === 0, no.text);
  const sent = await run(game, "publish", "--agreed", first.address);
  check("then the game is sent", sent.ok && sent.sent && sent.state === "new" && sent.version === 1 && sent.address === first.address && sent.player === "nora", sent.text);
  const file = files(join(game, "dist"))[0];
  check("the site receives the file to publish", kept.get("print") === createHash("sha256").update(readFileSync(file)).digest("hex"));
  asked = [];
  const same = await run(game, "publish");
  check("the same version is not sent again", same.ok && same.sent === false && same.state === "unchanged" && asked.length === 2, same.text);
  const main = join(game, "game/src/main.ts");
  const source = readFileSync(main, "utf8");
  writeFileSync(main, source.replace("export function update", "watch(\"new\", 1);\nexport function update"));
  const next = await run(game, "publish");
  check("a new version is sent at once", next.ok && next.sent && next.state === "updated" && next.version === 2, next.text);

  // Nothing leaves when the game does not work.
  asked = [];
  writeFileSync(main, `let watched = 0;\n${source}`.replace(/export function update.*\{/, '$&\n  if (watched++ === 200) throw new Error("boom");'));
  const crash = await run(game, "publish");
  check("a game that stops is not sent", crash.code === 1 && crash.error.includes("nothing was sent") && crash.error.includes("boom") && asked.length === 1, crash.text);
  writeFileSync(main, source);
  mkdirSync(join(game, "tests"), { recursive: true });
  const described = join(game, "tests/TESTS.md");
  const before = existsSync(described) ? readFileSync(described, "utf8") : undefined;
  writeFileSync(described, "## Jumps\n- Run: `fablecart run --frames 60 --press \"30 a\"`\n- Expect: jumps = 9\n");
  const failed = await run(game, "publish");
  check("a game whose tests fail is not sent", failed.code === 1 && failed.error.includes("tests that failed: 1") && failed.tests?.[0].failures.length === 1 && asked.length === 2, failed.text);
  writeFileSync(described, "## Jumps\n- Run: `fablecart run --frames 60 --press \"30 a\"`\n- Expect: jumps = 1\n");
  const card = join(game, "game/cart.txt");
  const words = readFileSync(card, "utf8");
  writeFileSync(card, words.replace(/^title=.*$/m, `title=${"x".repeat(61)}`));
  check("a title too long for the site is told", (await run(game, "publish")).error?.includes("title has at most 60 characters"));
  writeFileSync(card, words.replace(/^source=.*$/m, "category=puzzle"));
  check("an unknown category is told", (await run(game, "build")).error?.includes("category must be game or demo"));
  writeFileSync(card, words.replace(/^source=.*$/m, "category=demo"));
  check("a demo is a category", (await run(game, "build")).ok);

  // What the site refuses, and what stands before it.
  answers = ({ url }) => (url.endsWith("/trial") ? [409, { statusCode: 409, message: "This id belongs to the game of another player.", data: { reason: "owner" } }] : undefined);
  const refused = await run(game, "publish");
  check("the refusal of the site is told as it is", refused.code === 1 && refused.error === "This id belongs to the game of another player." && refused.reason === "owner", refused.text);
  answers = () => [502, "<html>Bad gateway</html>"];
  check("a site out of order is told", /out of order.*502.*Try again later/.test((await run(game, "publish")).error));
  answers = () => [200, "<html>Are you a robot?</html>"];
  check("a page instead of an answer is not a success", (await run(game, "publish")).error?.includes("out of order"));
  let followed = false;
  const elsewhere = createServer((request, response) => ((followed = true), response.end("{}")));
  await new Promise((resolve) => elsewhere.listen(0, "127.0.0.1", resolve));
  answers = () => ({ location: `http://127.0.0.1:${elsewhere.address().port}/` });
  const moved = await run(game, "publish");
  check("the key does not follow a redirection", moved.code === 1 && !followed, moved.text);
  elsewhere.close();
  answers = () => undefined;

  // 8 MB: noise cannot be compressed.
  const noise = join(game, "game/noise.txt");
  writeFileSync(noise, randomBytes(9 << 20).toString("base64"));
  const heavy = await run(game, "build");
  check("more than 8 MB is refused", heavy.code === 1 && heavy.error.includes("8388608 at most") && files(join(game, "dist")).length === 0, heavy.text.slice(0, 300));
  rmSync(noise);

  check("the key is nowhere in the game", !files(game).some((name) => readFileSync(name, "latin1").includes(KEY)));
  const out = await run(temp, "logout");
  check("logout forgets the key", out.ok && !existsSync(account) && (await run(temp, "logout")).ok, out.text);
  if (before === undefined) check("publish needs the key again", (await run(game, "publish")).error?.includes("login"));

  // Computers without Rust, or with half of it: programs that pretend.
  const pretend = (name, programs) => {
    const folder = join(temp, name);
    mkdirSync(folder);
    for (const [program, text] of Object.entries(programs)) {
      writeFileSync(join(folder, program), `#!/bin/sh\n${text}\n`);
      chmodSync(join(folder, program), 0o755);
    }
    return { ...environment, PATH: folder };
  };
  const version = 'case "$1" in --version) echo 1;; --print) echo /nowhere;; *) echo "error[E0463]: cannot find crate for `core`" >&2; exit 101;; esac';
  for (const [name, programs, told, never] of [
    ["without-rust", {}, "https://rustup.rs", "rustup, which"],
    ["without-target", { cargo: version, rustc: version, rustup: "echo 1" }, "then run `rustup target add wasm32-unknown-unknown`", "https://rustup.rs"],
    ["without-rustup", { cargo: version, rustc: version }, "rustup, which adds it, is not installed", "terminal does not see"],
  ]) {
    const env = pretend(name, programs);
    const folder = join(temp, `game-${name}`);
    const created = await start(TOOL, ["new", folder, "--language", "rust"], temp, undefined, env);
    const built = await start(TOOL, ["build"], folder, undefined, env);
    check(`${name}: new warns, and still makes the game`, created.ok && created.warnings?.[0].includes(told) && existsSync(join(folder, "game/src/lib.rs")), created.text);
    check(`${name}: build says what to do`, built.code === 1 && built.error?.includes(told) && !built.error.includes(never) && /[Aa]sk the player/.test(built.error), built.text);
  }
  const typescript = await start(TOOL, ["new", join(temp, "quiet"), "--language", "typescript"], temp, undefined, { ...environment, PATH: join(temp, "without-rust") });
  check("TypeScript asks for nothing", typescript.ok && typescript.warnings === undefined, typescript.text);
} catch (error) {
  check("everything is tried to the end", false, error.stack);
} finally {
  server.close();
  removeFolder(temp);
}
process.exit(failures ? 1 : 0);
