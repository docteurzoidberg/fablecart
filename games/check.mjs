// Plays the first 600 frames of each complete game in the browser and without a window: same pictures, same work, and the load of
// the report is the one of the browser. Needs games/build.sh first, and CHROME.
import { readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
const GAMES = fileURLToPath(new URL(".", import.meta.url));
process.env.EXTRA = GAMES;
const { browser, check, checkSameFrames, finish, native } = await import("../software/tests/hosts.mjs");

const INPUTS = { "cat-burglar": "victory", "lantern-keep": "friend_victory", "small-time": "win-and-restart", "voxel-strike": "win-and-restart" };
const REPORT = join(tmpdir(), `games-load-${process.pid}.json`);

try {
  for (const [name, inputs] of Object.entries(INPUTS)) {
    const cart = `${name}/dist/${name}.wasm`;
    const played = `../extra/${name}/tests/${inputs}.inputs`;
    await checkSameFrames(name, GAMES + cart, `/extra/${cart}`, played);
    native(GAMES + cart, played, "--json", REPORT);
    const { load } = JSON.parse(readFileSync(REPORT, "utf8"));
    const { points, fullLoad } = await browser(`/extra/${cart}`, played);
    const percent = (work) => Math.round((work * 1000) / fullLoad) / 10;
    const average = percent(points.reduce((a, b) => a + b, 0) / points.length);
    const heaviest = percent(Math.max(...points));
    check(`${name}, same load in the report`, average > 0 && average === load.average_percent && heaviest === load.heaviest_percent, `${average} % on average, ${heaviest} % at most`);
  }
} finally {
  finish();
}
