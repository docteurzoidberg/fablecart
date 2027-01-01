// The command of the agents: a new game runs at once, reports are complete, and mistakes are explained.
import { spawn, spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, utimesSync, writeFileSync as writeFile } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** The clock of a virtual computer can go back, by more than a second: cargo then takes a source that has just changed for an old one. Dated a minute ahead, it is always new. */
function writeFileSync(file, ...rest) {
  writeFile(file, ...rest);
  const ahead = Date.now() / 1000 + 60;
  if (file.endsWith(".rs")) utimesSync(file, ahead, ahead);
}

const TOOL = fileURLToPath(new URL("../target/release/fablecart", import.meta.url));
const VILLAGE = fileURLToPath(new URL("./carts/pictures/game/assets/sheets/village.png", import.meta.url));
const temp = mkdtempSync(join(tmpdir(), "agent-"));
// Never the games of the person who runs the tests, nor their screen or their speakers, even when a test goes wrong.
const env = {
  ...process.env, HOME: join(temp, "home"), USERPROFILE: join(temp, "home"), CARGO_HOME: process.env.CARGO_HOME ?? join(homedir(), ".cargo"), RUSTUP_HOME: process.env.RUSTUP_HOME ?? join(homedir(), ".rustup"),
  SDL_VIDEO_DRIVER: "dummy", SDL_AUDIO_DRIVER: "dummy",
};
mkdirSync(env.HOME);
let failures = 0;
const check = (name, ok, detail) => {
  console.log(`${ok ? "PASS" : "FAIL"}  ${name}${ok || !detail ? "" : `: ${detail}`}`);
  if (!ok) failures++;
};
const answer = (program, args, cwd = temp, environment = env) => {
  const run = spawnSync(program, args, { cwd, env: environment, encoding: "utf8", timeout: 300000 });
  try {
    return { code: run.status, ...JSON.parse(run.stdout) };
  } catch {
    return { code: run.status, ok: false, error: run.stdout + run.stderr };
  }
};

try {
  const reports = [];
  for (const [language, source] of [["typescript", "game/src/main.ts"], ["rust", "game/src/lib.rs"]]) {
    const folder = join(temp, language);
    const game = (...args) => answer(TOOL, args, folder);
    // With the real folder of the user: the guide of the game must write the path of the console without it. This command reads nothing there.
    check(`${language}: new game`, answer(TOOL, ["new", folder, "--language", language], temp, { ...env, HOME: homedir(), USERPROFILE: homedir() }).ok);
    const guide = readFileSync(join(folder, "AGENTS.md"), "utf8");
    check(`${language}: the guide is complete`, !guide.includes("{{") && guide.includes(source) && existsSync(join(folder, "CLAUDE.md")));
    const files = readdirSync(folder, { recursive: true, withFileTypes: true }).filter((file) => file.isFile()).map((file) => readFileSync(join(file.parentPath, file.name), "latin1"));
    check(`${language}: the folder can be shared`, !files.some((text) => text.includes(homedir())) && guide.includes("/fablecart run") && !existsSync(join(folder, "console")));
    const named = [...guide.matchAll(/sdk\/docs\/([\w-]+\.md)/g)].map((m) => m[1]).sort();
    const sheets = readdirSync(join(folder, "sdk/docs")).sort();
    const lost = sheets.flatMap((name) => [...readFileSync(join(folder, "sdk/docs", name), "utf8").matchAll(/\]\((?!https:)([^)#]+)/g)].map((m) => m[1])).filter((link) => !sheets.includes(link));
    const written = readdirSync(new URL("../../docs/spec", import.meta.url)).filter((name) => name.endsWith(".md") && !name.endsWith(".fr.md") && name !== "README.md").sort();
    check(`${language}: the guide leads to every sheet, and no link of theirs is broken`, written.length > 0 && sheets.join() === written.join() && named.join() === sheets.join() && lost.length === 0, JSON.stringify({ named, sheets, lost }));
    check(`${language}: a used folder is refused`, !answer(TOOL, ["new", folder, "--language", language]).ok);

    const run = game("run", "--frames", "200", "--press", "30 a; 60-100 right; 70 a", "--shots", "0,45,180-199/19");
    reports.push(JSON.stringify([run.watched, run.sound, run.warnings]));
    check(`${language}: the first game runs without warnings`, run.ok && run.frames === 200 && run.warnings.length === 0, run.error ?? run.warnings);
    check(`${language}: watched values`, run.watched?.jumps.timeline === "0=0 30=1 70=2" && run.watched.x.timeline_is_complete === false, JSON.stringify(run.watched));
    check(`${language}: pictures and sheet`, run.shots?.length === 4 && [...run.shots, run.sheet].every((f) => existsSync(join(folder, f))));

    const cart = readFileSync(join(folder, "out/game.wasm"), "latin1");
    check(`${language}: the game does not tell where it was built`, !cart.includes(homedir()) && !cart.includes(temp));

    // Mistakes that compile.
    const original = readFileSync(join(folder, source), "utf8");
    const end = language === "rust" ? "        watch(\"x\", self.x);" : "  watch(\"x\", x);";
    const mistakes = language === "rust"
      ? "sprite(9, 0, 0, 0); draw_to(2); clear(1); if frame() == 20 { play_sound(\"jmp\", SoundOptions::default()); }"
      : "sprite(9, 0, 0); drawTo(2); clear(1); if (frame() === 20) playSound(\"jmp\");";
    const broken = original.replace(end, `${mistakes}\n${end}`);
    writeFileSync(join(folder, source), broken);
    const failed = game("run", "--shots", "5,50");
    const line = broken.split("\n").findIndex((l) => l.includes("jmp")) + 1;
    check(`${language}: a failure keeps its report`, failed.code === 1 && failed.frames === 20 && failed.shots.length === 1, JSON.stringify(failed));
    check(`${language}: a failure names its line`, failed.error.includes(`no sound is named "jmp"`) && failed.error.includes(`${source.split("/").at(-1)}:${line}`), failed.error);
    for (const text of ["image 9 was never loaded", "clear does nothing: plane 2", "no picture for frames [50]"])
      check(`${language}: warning "${text}"`, failed.warnings.some((w) => w.includes(text)), failed.warnings);

    writeFileSync(join(folder, source), original.replace("jumps", "jmups"));
    const refused = game("build");
    check(`${language}: a compile error names its file and line`, refused.code === 1 && new RegExp(`${source}:\\d+:\\d+: error`).test(refused.error), refused.error);
    const keys = (report) => Object.keys(report).filter((k) => k !== "code").sort().join();
    const notRun = game("run");
    check(`${language}: a refused game answers like a run`, notRun.step === "build" && keys(notRun) === keys(run), keys(notRun));
    const chatty = language === "rust" ? "        for _ in 0..3 { log(\"many\"); }" : "  for (let i = 0; i < 3; i++) log(\"many\");";
    writeFileSync(join(folder, source), original.replace(end, `${chatty}\n${end}`).replace("import { WINDOW,", "import { WINDOW, log,"));
    const quiet = readFileSync(join(folder, "game/cart.txt"), "utf8");
    const silent = game("run", "--frames", "100");
    check(`${language}: messages need debug=yes, and it is said once`, silent.log?.length === 0 && silent.warnings.filter((w) => w.includes("cart.txt needs the line debug=yes")).length === 1, silent.error ?? silent.warnings);
    writeFileSync(join(folder, "game/cart.txt"), quiet.replace("debug=no", "debug=yes"));
    check(`${language}: publishing with debug=yes is told`, game("build").warnings?.some((w) => w.startsWith("debug=yes")));
    const cut = game("run", "--frames", "100");
    check(`${language}: a long log is cut aloud`, cut.log?.length === 200 && cut.warnings.some((w) => w.includes("of 300 messages")) && readFileSync(join(folder, "out/reports/log.txt"), "utf8").split("\n").length === 301, cut.warnings);
    writeFileSync(join(folder, "game/cart.txt"), quiet);
    // Too heavy for 60 frames a second, not for 30.
    const heavy = language === "rust"
      ? "        for i in 0..10_000_000 { std::hint::black_box(i); }"
      : "  for (let i = 0; i < 28000; i++) heavy = (heavy * 3 + i) | 0;";
    writeFileSync(join(folder, source), original.replace(end, `${heavy}\n${end}`) + (language === "rust" ? "" : "\nlet heavy = 0;\n"));
    const slow = game("run", "--frames", "100");
    check(`${language}: a heavy game slows down, and it is told`, slow.load?.average_percent > 110 && slow.load.average_percent < 190 && slow.load.seconds_lost > 0.1 && slow.warnings.some((w) => w.startsWith("too heavy: ")), slow.error ?? JSON.stringify(slow.load));
    check(`${language}: publishing a heavy game is told`, game("build").warnings?.some((w) => w.startsWith("too heavy: ") && w.includes("out/reports/run.json")));
    writeFileSync(join(folder, "game/cart.txt"), quiet.replace("fps=60", "fps=30"));
    const half = game("run", "--frames", "100");
    check(`${language}: 30 frames a second have twice the work`, half.load?.seconds_lost === 0 && !half.warnings.some((w) => w.startsWith("too heavy: ")) && Math.abs(half.load.average_percent * 2 - slow.load.average_percent) < 5, half.error ?? JSON.stringify(half.load));
    check(`${language}: nothing is told about another version`, !game("build").warnings?.some((w) => w.startsWith("too heavy: ")));
    writeFileSync(join(folder, "game/cart.txt"), quiet);
    writeFileSync(join(folder, source), original);
    const said = game("run", "--frames", "2", "--language", "xx");
    check(`${language}: a language that the game does not have is refused`, !said.ok && said.error.includes("languages="), JSON.stringify(said.error));
    check(`${language}: wrong buttons are explained`, game("run", "--press", "3 jump").error.includes("left, right, up, down, a, b, start, select, x, y, l, r"));

    // Pictures: mistakes stop the build with their place, even in a file that the game does not load.
    const folderOfSources = "game";
    const other = join(folder, folderOfSources, "level2.sprites.txt");
    for (const [text, message] of [
      ["\nsheet rock file=rock.txt size=8x8", `${folderOfSources}/level2.sprites.txt:2: the file "rock.txt" is missing`],
      ["sheet hero file=assets/sheets/hero.txt size=16x16", `sheet "hero" is already defined in sprites.txt`],
      ["sheet hero2 file=assets/sheets/hero.txt size=16x12", `${folderOfSources}/assets/sheets/hero.txt:`],
    ]) {
      writeFileSync(other, text);
      const wrong = game("build");
      check(`${language}: ${message}`, wrong.code === 1 && wrong.error.includes(message), wrong.error);
    }
    rmSync(other);
    copyFileSync(VILLAGE, join(folder, folderOfSources, "unused.png"));
    check(`${language}: a forgotten PNG is told`, game("run", "--frames", "5").warnings.some((w) => w.includes("unused.png is not in the game")));
    rmSync(join(folder, folderOfSources, "unused.png"));

    // Two players, a save, and the card of the game.
    const pads = language === "rust"
      ? `        if button_pressed_of(2, Button::Y) { save(&format!("{}", self.jumps + 5)); }\n        watch("kept", load().map_or(-1, |t| t.parse::<i32>().unwrap()));`
      : `  if (buttonPressed("y", 2)) save(jumps + 5);\n  watch("kept", load<number>() ?? -1);`;
    writeFileSync(join(folder, source), original.replace(end, `${pads}\n${end}`).replace("import { WINDOW,", "import { WINDOW, load, save,"));
    const alone = game("run", "--frames", "20");
    check(`${language}: a second player must be in cart.txt`, alone.warnings.some((w) => w.includes("cart.txt says players=1")), alone.warnings);
    const card = readFileSync(join(folder, "game/cart.txt"), "utf8");
    check(`${language}: a new game has a card`, /^id=[a-z2-9]{16}$/m.test(card) && card.includes(`title=${language === "rust" ? "Rust" : "Typescript"}`), card);
    writeFileSync(join(folder, "game/cart.txt"), card.replace("players=1", "players=2").replace("icon=", "icon=hero.jump").replace(/^id=.*\n/m, ""));
    const both = game("run", "--frames", "40", "--press", "5 a; 10 2:y+2:l", "--end-save", "out/kept.save");
    check(`${language}: a missing id is given`, both.warnings.length === 1 && both.warnings[0].includes("had no id") && /^id=[a-z2-9]{16}$/m.test(readFileSync(join(folder, "game/cart.txt"), "utf8")), both.error ?? both.warnings);
    check(`${language}: the second player saves`, both.watched?.kept.timeline === "0=-1 10=6" && both.save.start === "6", JSON.stringify(both.save));
    const next = game("run", "--frames", "20", "--start-save", "out/kept.save");
    check(`${language}: the next game finds the save`, next.watched?.kept.timeline === "0=6" && next.warnings.length === 0, next.error ?? next.warnings);
    writeFileSync(join(folder, "game/cart.txt"), "players=9\n");
    check(`${language}: a wrong card names its line`, game("build").error.startsWith("game/cart.txt:1: players must be"));
    writeFileSync(join(folder, "game/cart.txt"), card);

    // The mouse, its cursor and its capture.
    const pointing = language === "rust"
      ? `        let place = mouse();
        if button_pressed(Button::Click) { cursor(Cursor::Picture("hero.jump", Origin::Center)); }
        if button_pressed(Button::RightClick) { capture_mouse(true); }
        watch("place", place.x * 1000 + place.y);
        watch("turn", place.dx);
        watch("held", i32::from(place.captured));`
      : `  const place = mouse();
  if (buttonPressed("click")) cursor("hero.jump", { origin: "center" });
  if (buttonPressed("rightclick")) captureMouse(true);
  watch("place", place.x * 1000 + place.y);
  watch("turn", place.dx);
  watch("held", Number(place.captured));`;
    writeFileSync(join(folder, source), original.replace(end, `${pointing}\n${end}`).replace("import { WINDOW,", "import { WINDOW, captureMouse, cursor, mouse,"));
    const gestures = ["run", "--frames", "40", "--press", "5 mouse 30,40; 10 click; 20 rightclick; 25-26 move 7,0; 30-34 uncaptured"];
    const forbidden = game(...gestures);
    check(`${language}: a mouse must be in cart.txt`, forbidden.warnings.some((w) => w.includes("cart.txt needs the line mouse=yes")) && forbidden.watched.place.last === -1001, forbidden.error ?? forbidden.warnings);
    writeFileSync(join(folder, "game/cart.txt"), card.replace("mouse=no", "mouse=yes"));
    const pointed = game(...gestures);
    const timelines = ["place", "turn", "held"].map((name) => pointed.watched?.[name].timeline).join(" | ");
    check(`${language}: the mouse is placed, held and lost`, timelines === "0=-1001 5=30040 | 0=0 25=7 27=0 | 0=0 21=1 30=0 35=1" && pointed.warnings.length === 0, `${pointed.error} ${pointed.warnings} ${timelines}`);
    writeFileSync(join(folder, "game/cart.txt"), card);
    writeFileSync(join(folder, source), original);

    // Tests described by the agent or by the player.
    check(`${language}: tests are optional`, game("test").error.includes("tests are optional"));
    mkdirSync(join(folder, "tests"), { recursive: true });
    const described = (expected) => {
      writeFileSync(join(folder, "tests/TESTS.md"), `## It runs\n- Checks: the game starts\n- Run: fablecart run --frames 30\n- Expect: ${expected}\n\n## The boss\nMust be hard.\n`);
      return game("test");
    };
    const [name, { last }] = Object.entries(game("run", "--frames", "30").watched)[0];
    const good = described(`${name} = ${last}`);
    check(`${language}: a test compares its results`, good.ok && good.passed === 1 && good.without_run[0].checks === "Must be hard.", good.error);
    const folderOfTest = join(folder, good.tests?.[0]?.folder ?? "missing");
    check(`${language}: each test keeps its reports`, good.tests?.[0]?.folder?.startsWith("out/tests/") && existsSync(folderOfTest), JSON.stringify(good.tests));
    const bad = described(`${name} = ${last + 1}`);
    check(`${language}: a wrong result is told`, !bad.ok && bad.failed === 1 && bad.tests[0].failures[0].includes(`last is ${last}`));
    check(`${language}: a test that checks nothing is refused`, described("it works").error.startsWith("tests/TESTS.md:4:"));

    // The file to publish is alone, named after the title, with a cover and without the source.
    game("run", "--frames", "10", "--shots", "5");
    const published = (text) => {
      writeFileSync(join(folder, "game/cart.txt"), card.replace(/title=.*/, "title=My Game").replace("cover=", "cover=cover.png").replace("players=1", "description.fr=Attrape les étoiles.\ndescription.en=Catch the stars.\nplayers=1").replace("source=hidden", text));
      return game("build");
    };
    const noCover = game("build");
    check(`${language}: a missing cover is told`, noCover.note?.includes("cover.png") && noCover.note.includes("no description") && noCover.warnings.length === 0, noCover.error);
    copyFileSync(join(folder, "out/shots/frame-00005.png"), join(folder, "game/cover.png"));
    const closed = published("source=hidden");
    const file = join(folder, "dist/my-game.wasm");
    check(`${language}: dist has only the game to publish`, closed.ok && closed.publish === "dist/my-game.wasm" && closed.note === "" && readdirSync(join(folder, "dist")).join() === "my-game.wasm", closed.error);
    const bytes = readFileSync(file, "latin1");
    check(`${language}: the published game has its cover, not its source`, bytes.includes("res:*cover.png") && !bytes.includes("A starting point") && !bytes.includes(homedir()));
    const hashes = (cart) => spawnSync(TOOL, ["run", cart, "--frames", "60", "--hashes", "out/hashes"], { cwd: folder, env }).status === 0 && readFileSync(join(folder, "out/hashes"), "utf8");
    check(`${language}: the published game is the tested one`, hashes(file) && hashes(file) === hashes("out/game.wasm"));
    if (language === "typescript") check("an open game shows its source", published("source=open").source.startsWith("readable") && readFileSync(file, "latin1").includes("A starting point"));
    writeFileSync(join(folder, "game/cover.png"), readFileSync(VILLAGE));
    check(`${language}: a cover has the size of the screen`, published("source=hidden").error.includes("game/cart.txt: cover=cover.png: the picture is 64x32, expected 320x240"));
    rmSync(join(folder, "game/cover.png"));
    writeFileSync(join(folder, "game/cart.txt"), card);
  }
  check("both starting games behave the same", reports[0] === reports[1], reports.join("\n"));

  // Every function of the voxel library is declared for Rust, and can be called.
  const voxelGame = join(temp, "rust");
  const declared = [...readFileSync(join(voxelGame, "sdk/voxel.d.ts"), "utf8").matchAll(/export function (\w+)/g)].map((m) => m[1]);
  const bindings = readFileSync(join(voxelGame, "sdk/voxel.rs"), "utf8");
  const missing = declared.filter((name) => !bindings.includes(`fn ${name}(`) && !bindings.includes(`link_name = "${name}"`));
  check("the voxel library is complete in Rust", declared.length > 10 && missing.length === 0, missing.join());
  const start = readFileSync(join(voxelGame, "game/src/lib.rs"), "utf8");
  writeFileSync(join(voxelGame, "game/src/voxel.rs"), bindings);
  writeFileSync(join(voxelGame, "game/src/lib.rs"), start.replace("use cart_sdk::*;", "mod voxel;\nuse cart_sdk::*;").replace("        watch(\"x\", self.x);", `        voxel::look(0.0, 0.0, 0.0, 0.0, 120.0, 300.0);
        voxel::draw_model("gem", 0.0, -30.0, 0.0, voxel::ModelOptions { size: 2.0, angle: 45.0, materials: Some("pale"), ..Default::default() });
        let gem = read_model("gem", None);
        watch("cubes", gem.cubes.iter().filter(|cube| **cube == 100).count() as f32);
        load_pixels(0, 2, 4, &gem.cubes);
        voxel::draw_model_image(0, 2, 9.0, -30.0, 0.0, voxel::ModelOptions { flash: 100, ..Default::default() });
        voxel::draw_cube(5.0, -300.0, 0.0, 9.0, 100);
        watch("seen", voxel::project(0.0, -299.0, 0.0) as f32);`));
  const described = readFileSync(join(voxelGame, "game/sprites.txt"), "utf8");
  const models = "\nmaterials gem g=100\nmaterials pale g=108\nmodel gem file=assets/gem.txt size=2x2 materials=gem\n";
  writeFileSync(join(voxelGame, "game/assets/gem.txt"), "# a secret of the drawing\ng.\n.g\n\ngg\ng.\n");
  writeFileSync(join(voxelGame, "game/sprites.txt"), `${described}\npalette day 100=shades(ff0000) 108=shades(ffc0c0)${models}`);
  const cubes = answer(TOOL, ["run", "--frames", "10", "--shots", "5"], voxelGame);
  check("a Rust game draws voxel models", cubes.ok && cubes.warnings.length === 0 && cubes.watched.seen.min === 1 && cubes.watched.cubes.last === 5, cubes.error ?? cubes.warnings);
  const gemGame = answer(TOOL, ["build"], voxelGame);
  const open = readFileSync(join(voxelGame, "out/game.wasm"), "latin1").includes("a secret of the drawing");
  const lean = readFileSync(join(voxelGame, gemGame.publish), "latin1");
  check("a published game has no readable drawing", open && !lean.includes("a secret of the drawing") && !lean.includes("sheet hero") && !lean.includes("materials gem"), gemGame.error);
  writeFileSync(join(voxelGame, "game/sprites.txt"), `${described}\npalette day 100=shades(ff0000)${models.replace("108", "104")}`);
  const mixed = answer(TOOL, ["run", "--frames", "5"], voxelGame);
  check("materials that share their colors are told", mixed.warnings.some((w) => w.includes(`material "g" of pale has the colors 104 to 111`)), mixed.error ?? mixed.warnings);
  writeFileSync(join(voxelGame, "game/sprites.txt"), described + models.replace("size=2x2", "size=3x2"));
  check("a wrong model names its file", answer(TOOL, ["build"], voxelGame).error.includes("game/assets/gem.txt:"));

  const help = spawnSync(TOOL, ["run", "--help"], { env, encoding: "utf8" });
  check("--help lists the options", help.status === 0 && help.stdout.includes("--shots"), help.stderr);
  const piped = spawnSync("sh", ["-c", `"${TOOL}" --help | head -1 >/dev/null; "${TOOL}" | true`], { env, encoding: "utf8" });
  check("a closed pipe is not a panic", !piped.stderr.includes("panicked"), piped.stderr);

  // The page that the player opens.
  const serving = (server) => new Promise((resolve, reject) => {
    // The answer can arrive in several parts.
    let answer = "";
    server.stdout.on("data", (text) => {
      answer += text;
      if (answer.trimEnd().endsWith("}")) resolve(JSON.parse(answer));
    });
    server.once("exit", () => reject(new Error(`play stopped: ${answer}`)));
  });
  const server = spawn(TOOL, ["play", "--port", "8699"], { cwd: join(temp, "typescript"), env });
  const { url } = await serving(server);
  const status = async (path) => (await fetch(new URL(path, url))).status;
  const scripts = readdirSync(new URL("../web/", import.meta.url)).filter((name) => name.endsWith(".js"));
  check("play serves the page and the game", (await status(url)) === 200 && (await status("/game.wasm")) === 200 && (await status("/carts/console_core.wasm")) === 200 && (await Promise.all(scripts.map((name) => status(`/${name}`)))).every((code) => code === 200));
  check("play serves nothing else", (await status("/AGENTS.md")) === 404 && (await status("/%2e%2e/Cargo.toml")) === 404);
  const post = async (origin, body) => (await fetch(new URL("/played?page=one", url), { method: "POST", headers: { origin }, body })).status;
  const home = new URL(url).origin;
  check("play records the game of the player", (await post(home, "41\n30 a\n")) === 204 && (await post(home, "101\n30 a\n70 a\n")) === 204);
  check("play records nothing from another site", (await post("http://example.com", "9\n1 a\n")) === 400 && !existsSync(join(temp, "typescript/out/played/2.inputs")));
  check("play records four players and the save", (await post(home, "5\nsave Ng==\n1-2 2:a+4:r\n")) === 204);
  check("play records the game again", (await post(home, "101\n30 a\n70 a\n")) === 204);
  const recording = readFileSync(join(temp, "typescript/out/played/1.inputs"), "utf8");
  const again = answer(TOOL, recording.split("\n")[0].split("with: fablecart ")[1].split(" "), join(temp, "typescript"));
  check("the recorded game is replayed", again.ok && again.frames === 101 && again.watched.jumps.timeline === "0=0 30=1 70=2", recording);
  server.kill();

  // The cartridge of someone else, in a folder that has no game.
  const downloads = join(temp, "downloads");
  mkdirSync(downloads);
  copyFileSync(join(temp, "typescript/out/game.wasm"), join(downloads, "received.wasm"));
  writeFileSync(join(downloads, "photo.wasm"), "GIF89a");
  const other = spawn(TOOL, ["play", "received.wasm", "--port", "8698"], { cwd: downloads, env });
  const received = await serving(other);
  const served = Buffer.from(await (await fetch(new URL("/game.wasm", received.url))).arrayBuffer());
  check("play FILE serves this cartridge", served.equals(readFileSync(join(downloads, "received.wasm"))));
  const kept = await fetch(new URL("/played?page=one", received.url), { method: "POST", headers: { origin: new URL(received.url).origin }, body: "9\n1 a\n" });
  check("play FILE records nothing", !received.url.includes("record") && !received.recordings && kept.status === 400 && readdirSync(downloads).length === 2, received.url);
  other.kill();
  check("play FILE refuses another file", answer(TOOL, ["play", "photo.wasm", "--browser"], downloads).error?.includes("not a cartridge"));
  // Same length: the sizes in the file stay right.
  const changed = (version, module) => {
    const cart = readFileSync(join(downloads, "received.wasm"), "latin1");
    const own = /console(\d+\.\d+\.\d+)/.exec(cart)[1];
    writeFileSync(join(downloads, "other.wasm"), cart.replace(`*console${own}`, `*console${version}`).replaceAll("console_v0", module), "latin1");
    return answer(TOOL, ["play", "other.wasm", "--browser"], downloads).error ?? "";
  };
  check("play FILE names the version of a cartridge it cannot play", /console_v9[^]*made with Fablecart 9\.9\.9[^]*a later console/.test(changed("9.9.9", "console_v9")));
  check("play FILE proposes an older version", changed("0.0.1", "console_v9").includes("an older console"));
  const alone = spawnSync(TOOL, ["run", "other.wasm"], { cwd: downloads, env, encoding: "utf8" });
  check("run FILE names the version too", alone.status === 1 && alone.stderr.includes("made with Fablecart 0.0.1"), alone.stderr);
  check("play FILE names a missing file", answer(TOOL, ["play", "missing.wasm", "--browser"], downloads).error?.startsWith("missing.wasm: "));
} finally {
  rmSync(temp, { recursive: true, force: true });
}
process.exit(failures ? 1 : 0);
