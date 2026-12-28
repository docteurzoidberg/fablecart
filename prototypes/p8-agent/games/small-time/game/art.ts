// Every picture that is not the ground, written as text.
import { loadImage } from "cart-sdk";

const CHARS = "0123456789abcdefghijklmnopqrstuvwxyz";

/** Replaces the letters of a drawing by colors of the palette, and mirrors half drawings. */
function paint(rows: readonly string[], colors: Record<string, number>, mirror = false): string[] {
  return rows.map((row) => {
    let out = "";
    for (const char of row) {
      const color = colors[char];
      out += char === "." ? "." : color === undefined ? "9" : CHARS.charAt(color);
    }
    return mirror ? out + [...out].reverse().join("") : out;
  });
}

// Cars, seen from above and facing up. Only the left half is drawn.
// k outline, b body, l light body, d dark body, g glass, h glass light, w headlight, r rear light, x and y extras.
const COMPACT = [
  "...kkkk",
  "..kbbbb",
  ".kwblll",
  ".kwblll",
  ".kbblll",
  ".kbbbbb",
  "kkddddd",
  ".kggggg",
  ".kghhgg",
  ".kdgggg",
  ".kgblll",
  ".kgblll",
  ".kgblll",
  ".kgblll",
  ".kdbbbb",
  ".kggggg",
  ".kdgggg",
  ".kbdddd",
  ".kbbbbb",
  ".kbbbbb",
  ".krbbbb",
  "..kdddd",
  "...kkkk",
];
const SEDAN = [
  "...kkkk",
  "..kbbbb",
  ".kwbbbb",
  ".kwblll",
  ".kbblll",
  ".kbblll",
  ".kbbbbb",
  "kkddddd",
  ".kggggg",
  ".kghhgg",
  ".kdgggg",
  ".kgblll",
  ".kgblll",
  ".kdblll",
  ".kgblll",
  ".kgblll",
  ".kdbbbb",
  ".kggggg",
  ".kdgggg",
  ".kbdddd",
  ".kbblll",
  ".kbbbbb",
  ".kbbbbb",
  ".krrbbb",
  "..kdddd",
  "...kkkk",
];
const SPORT = [
  "....kkk",
  "..kkbbb",
  ".kwbbll",
  ".kwblxx",
  ".kbblxx",
  ".kbblxx",
  ".kbdlxx",
  ".kbdlxx",
  "kkbbbxx",
  ".kddddd",
  ".kggggg",
  ".kghhgg",
  ".kgdggg",
  ".kgblxx",
  ".kgblxx",
  ".kdblxx",
  ".kbdggg",
  ".kbdddd",
  ".kbdkdk",
  ".kbbdkd",
  ".kbbbxx",
  ".krrbxx",
  "kkkkkkk",
  "kbbbbxx",
  "kkkkkkk",
];
const PICKUP = [
  "...kkkk",
  "..kbbbb",
  ".kwbbbb",
  ".kwblll",
  ".kbblll",
  ".kbbbbb",
  "kkddddd",
  ".kggggg",
  ".kghhgg",
  ".kdgggg",
  ".kgblll",
  ".kgblll",
  ".kdbbbb",
  ".kggggg",
  ".kbdddd",
  ".kbkkkk",
  ".kbkxyx",
  ".kbkxyx",
  ".kbkxyx",
  ".kbkxyx",
  ".kbkxyx",
  ".kbkxyx",
  ".kbkxyx",
  ".kbkxyx",
  ".kbkkkk",
  ".krrbbb",
  "..kdddd",
  "...kkkk",
];
const VAN = [
  "..kkkkk",
  ".kwbbbb",
  ".kwbbbb",
  "kkddddd",
  ".kggggg",
  ".kghhgg",
  ".kgdggg",
  ".kbbbbb",
  ".kbllll",
  ".kblxxl",
  ".kblxxx",
  ".kblyxx",
  ".kbllyx",
  ".kblllx",
  ".kbllll",
  ".kbllll",
  ".kbdddd",
  ".kbllll",
  ".kbllll",
  ".kbllll",
  ".kbllll",
  ".kbllll",
  ".kbllll",
  ".kbllll",
  ".kbllll",
  ".kbbbbb",
  ".krrbbd",
  "..kkkkk",
];
const LIMO = [
  "...kkkk",
  "..kbbbb",
  ".kwbbbb",
  ".kwblll",
  ".kbblll",
  ".kbblll",
  ".kbbbbb",
  "kkddddd",
  ".kggggg",
  ".kghhgg",
  ".kdgggg",
  ".kgblll",
  ".kgblll",
  ".kdblll",
  ".kgblll",
  ".kgblll",
  ".kdbbbb",
  ".kgbkkk",
  ".kgbkhg",
  ".kdbkgg",
  ".kgbkkk",
  ".kgblll",
  ".kdblll",
  ".kgbbbb",
  ".kggggg",
  ".kdgggg",
  ".kbdddd",
  ".kbblll",
  ".kbbbbb",
  ".kbbbbb",
  ".krrbbb",
  "..kdddd",
  "...kkkk",
];

// Dark, middle and light shade of every paint.
const PAINTS = [
  [8, 9, 10], // red
  [17, 18, 19], // blue
  [14, 15, 16], // green
  [5, 6, 7], // white
  [20, 21, 22], // purple
  [28, 29, 30], // teal
  [11, 12, 13], // yellow
  [3, 4, 5], // gray
  [1, 2, 3], // black
] as const;

export interface Model {
  name: string;
  art: readonly string[];
  paints: readonly number[];
  extra: readonly [number, number];
  speed: number;
  power: number;
  grip: number;
  health: number;
  price: number;
  image: number;
  length: number;
}

const model = (
  name: string, art: readonly string[], paints: readonly number[], extra: readonly [number, number],
  speed: number, power: number, grip: number, health: number, price: number,
): Model => ({ name, art, paints, extra, speed, power, grip, health, price, image: 0, length: art.length });

export const TAXI = 4;
export const VAN_MODEL = 5;
export const POLICE = 6;
export const LIMO_MODEL = 7;
export const SPORT_MODEL = 2;
export const MODELS: Model[] = [
  model("BEANIE", COMPACT, [0, 1, 5, 6], [0, 0], 3.3, 0.06, 0.8, 80, 150),
  model("STATESMAN", SEDAN, [1, 2, 3, 4, 7], [0, 0], 3.6, 0.062, 0.8, 100, 250),
  model("VIPERA GT", SPORT, [0, 6, 3, 5], [7, 2], 4.7, 0.095, 0.84, 90, 900),
  model("MULE", PICKUP, [0, 2, 7, 1], [25, 24], 3.3, 0.06, 0.78, 140, 220),
  model("CITY CAB", SEDAN, [6], [0, 0], 3.7, 0.066, 0.8, 100, 260),
  model("FROSTY VAN", VAN, [3], [22, 11], 3.1, 0.052, 0.78, 150, 300),
  model("PATROL", SEDAN, [8], [0, 0], 4.2, 0.08, 0.82, 120, 400),
  model("BARONESS", LIMO, [8], [0, 0], 3.7, 0.055, 0.76, 170, 1200),
];

// People, seen from above and facing up. s shirt, h hair, n skin, p trousers, k black.
const STAND = [
  "...........",
  "....sss....",
  "..sshhhss..",
  ".sshhhhhss.",
  ".sshhhhhss.",
  ".ssshhhsss.",
  ".n.sssss.n.",
  "...........",
  "...........",
];
const STEP = [
  ".n...pp....",
  ".s..sppss..",
  ".sshhhsss..",
  "..shhhhhss.",
  "..shhhhhss.",
  "..sshhhsss.",
  "...ssssss..",
  "...pp...n..",
  "...pp......",
];
const AIM = [
  "......k....",
  "......k....",
  ".....kk....",
  "....nnn....",
  "...sssss...",
  "..sshhhss..",
  ".sshhhhhss.",
  ".sshhhhhss.",
  "..sshhhss..",
  "...sssss...",
  "...........",
];
const PUNCH = [
  "........n..",
  "........n..",
  "........s..",
  "....sssss..",
  "..sshhhss..",
  ".sshhhhhs..",
  ".sshhhhhs..",
  "..sshhhss..",
  "..n.sss....",
];
const LYING = [
  "....vvvv......",
  "..vvvvvvvv....",
  ".vvnvvvvnvv...",
  ".vvssvvssvvv..",
  "vvvvsssssvvvv.",
  "vvvssssssvvvv.",
  "vvvshhhsvvvv..",
  ".vvhhhhhvvv...",
  "..vhhhhhvv....",
  "...vhhhpvvv...",
  "...vppvppv....",
  "....pp.vpp....",
  "...kk....kk...",
];

const LOOKS: Record<string, number>[] = [
  { s: 12, h: 25, n: 23, p: 17, k: 1, v: 31 }, // 0 the player: yellow jacket
  { s: 17, h: 1, n: 23, p: 2, k: 1, v: 31 }, // 1 police
  { s: 21, h: 14, n: 23, p: 2, k: 1, v: 31 }, // 2 gang: purple with green hair
  { s: 9, h: 2, n: 24, p: 2, k: 1, v: 31 },
  { s: 15, h: 11, n: 23, p: 25, k: 1, v: 31 },
  { s: 6, h: 1, n: 24, p: 17, k: 1, v: 31 },
  { s: 29, h: 13, n: 23, p: 3, k: 1, v: 31 },
  { s: 22, h: 34, n: 23, p: 6, k: 1, v: 31 },
  { s: 18, h: 5, n: 23, p: 2, k: 1, v: 31 },
];
export const LOOK_COUNT = LOOKS.length;
export const PEOPLE = 100;
/** Pictures of one person: 0 standing, 1 and 2 walking, 3 aiming, 4 punching, 5 lying. */
export function person(look: number, pose: number): number {
  return PEOPLE + look * 6 + pose;
}

export const CAR_IMAGES = 0;
export const POLICE_LIGHTS = 80;
export const WRECKS = 82;
export const CAR_SHADOWS = 70;

export const ARROW = 200;
export const PHONE = 201;
export const PHONE_RING = 202;
export const BULLET = 203;
export const CANOPY = 204;
export const CANOPY_TOP = 205;
export const TREE_SHADE = 206;
export const MARKER = 207;
export const FIRE = 210;
export const SMOKE = 214;
export const CRATE = 218;
export const EMBLEMS = 226;
export const HEART = 236;
export const HEART_EMPTY = 237;
export const BADGE = 238;
export const BADGE_EMPTY = 239;
export const HEAD = 240;
export const SPARK = 242;
export const SKID = 243;
export const SPLASH = 244;
export const HEADLIGHT = 245;
export const MINIMAP = 250;
export const BOAT_IMAGE = 251;
export const DOTS = 260;

function disc(size: number, color: (distance: number, x: number, y: number) => string): string[] {
  const rows: string[] = [];
  const middle = (size - 1) / 2;
  for (let y = 0; y < size; y++) {
    let row = "";
    for (let x = 0; x < size; x++) row += color(Math.sqrt((x - middle) ** 2 + (y - middle) ** 2) / (size / 2), x, y);
    rows.push(row);
  }
  return rows;
}
const rough = (x: number, y: number): number => ((x * 7 + y * 13 + x * y * 3) % 11) / 11;

export function initArt(): void {
  let next = CAR_IMAGES;
  MODELS.forEach((m, index) => {
    m.image = next;
    for (const paintIndex of m.paints) {
      const [d, b, l] = PAINTS[paintIndex] as readonly [number, number, number];
      const colors = { k: 1, d, b, l, g: 26, h: 27, w: 13, r: 9, x: m.extra[0], y: m.extra[1] };
      let rows = paint(m.art, colors, true);
      if (index === POLICE) {
        // White doors on a black car.
        rows = rows.map((row, y) => (y > 10 && y < 17 ? row.replace(/2/g, "6").replace(/3/g, "7") : row));
      }
      if (index === TAXI) rows = rows.map((row, y) => (y === 13 || y === 14 ? `${row.slice(0, 4)}177771${row.slice(10)}` : row));
      loadImage(next++, rows);
    }
    loadImage(CAR_SHADOWS + index, m.art.map((row) => {
      const half = row.replace(/[^.]/g, "1");
      return half + [...half].reverse().join("");
    }));
    const burnt = { k: 1, d: 1, b: 2, l: 3, g: 1, h: 2, w: 2, r: 2, x: 2, y: 34 };
    loadImage(WRECKS + index, paint(m.art, burnt, true));
  });
  loadImage(POLICE_LIGHTS, ["99a11888", "99a11888", "99911888"]);
  loadImage(POLICE_LIGHTS + 1, ["hhh11jji", "hhh11jii", "hhh11iii"]);

  LOOKS.forEach((look, index) => {
    const step = paint(STEP, look);
    loadImage(person(index, 0), paint(STAND, look));
    loadImage(person(index, 1), step);
    loadImage(person(index, 2), step.map((row) => [...row].reverse().join("")));
    loadImage(person(index, 3), paint(AIM, look));
    loadImage(person(index, 4), paint(PUNCH, look));
    loadImage(person(index, 5), paint(LYING, look));
  });

  loadImage(ARROW, [
    ".....11.....",
    "....1dd1....",
    "...1dccd1...",
    "..1dccccd1..",
    ".1dccccccd1.",
    "1dccccccccd1",
    "1111bccb1111",
    "...1bccb1...",
    "...1bccb1...",
    "...1bbbb1...",
    "...111111...",
  ]);
  const booth = [
    "111111111111",
    "199999999991",
    "199777777991",
    "197777777791",
    "197799997791",
    "199977779991",
    "199777777991",
    "197771177791",
    "197711117791",
    "197771177791",
    "197777777791",
    "111111111111",
  ];
  loadImage(PHONE, booth);
  loadImage(PHONE_RING, booth.map((row) => row.replace(/9/g, "b").replace(/7/g, "w")));
  loadImage(BULLET, [".d.", "dwd", ".c.", ".b."]);

  loadImage(CANOPY, disc(28, (r, x, y) => (r > 0.86 + rough(x >> 1, y >> 1) * 0.16 ? "." : x + y < 22 && rough(x, y) > 0.55 ? "f" : r > 0.8 ? "1" : rough(x, y) > 0.8 ? "f" : "e")));
  loadImage(CANOPY_TOP, disc(18, (r, x, y) => (r > 0.8 + rough(x, y) * 0.25 ? "." : x + y < 15 && rough(x, y) > 0.35 ? "g" : "f")));
  loadImage(TREE_SHADE, disc(28, (r, x, y) => (r > 0.95 || (x + y) % 2 ? "." : "1")));
  loadImage(MARKER, disc(40, (r) => (r > 1 || r < 0.76 ? "." : r > 0.92 || r < 0.82 ? "b" : "d")));
  loadImage(FIRE, disc(20, (r, x, y) => (r > 0.8 + rough(x, y) * 0.3 ? "." : r > 0.6 ? "b" : r > 0.35 ? "z" : r > 0.18 ? "d" : "w")));
  loadImage(FIRE + 1, disc(22, (r, x, y) => (r > 0.75 + rough(y, x) * 0.35 ? "." : r > 0.65 ? "8" : r > 0.45 ? "b" : r > 0.2 ? "c" : "d")));
  loadImage(FIRE + 2, disc(24, (r, x, y) => (r > 0.65 + rough(x, y) * 0.4 || rough(y, x + 3) < 0.2 ? "." : r > 0.55 ? "3" : r > 0.4 ? "8" : "b")));
  loadImage(SMOKE, disc(14, (r, x, y) => (r > 0.8 + rough(x, y) * 0.3 ? "." : r > 0.6 ? "3" : x + y < 12 ? "5" : "4")));
  loadImage(SMOKE + 1, disc(14, (r, x, y) => (r > 0.75 + rough(y, x) * 0.3 || rough(x, y) < 0.3 ? "." : x + y < 12 ? "4" : "3")));

  const crate = (symbol: readonly string[], a: string, b: string): string[] => [
    "11111111111111",
    `1${a.repeat(12)}1`,
    ...symbol.map((row) => `1${a}${row.replace(/\./g, b)}${a}1`),
    `1${a.repeat(12)}1`,
    "11111111111111",
  ];
  loadImage(CRATE, crate([
    "..........", "..........", ".11111111.", ".11111111.", ".11.1.....", ".11.......", ".11.......", "..........", "..........", "..........",
  ], "b", "c"));
  loadImage(CRATE + 1, crate([
    "..........", "......1...", "1111111111", "1111111111", "11.11.1...", "...11.1...", "...11.....", "...11.....", "..........", "..........",
  ], "8", "a"));
  loadImage(CRATE + 2, crate([
    "..........", "...9999...", "...9999...", ".99999999.", ".99999999.", ".99999999.", ".99999999.", "...9999...", "...9999...", "..........",
  ], "5", "7"));
  loadImage(CRATE + 3, crate([
    "....77....", "....77....", "...7777...", "7777777777", ".77777777.", "..777777..", "..777777..", ".777..777.", ".77....77.", "..........",
  ], "h", "i"));

  const emblem = (rows: readonly string[]): string[] => rows.map((row) => row + [...row].reverse().join(""));
  loadImage(EMBLEMS + 0, emblem([
    "...777777777", ".77777777777", ".77.........", "777.........", "77...77.....", "77...77.....", "77...77.....", "77...7777777",
    "77...7777777", "77...77.....", "77...77.....", "77...77.....", "777.........", ".77.........", ".77777777777", "...777777777",
  ]));
  loadImage(EMBLEMS + 1, emblem([
    "777777",
    "777799",
    "777799",
    "777799",
    "799999",
    "799999",
    "799999",
    "799999",
    "777799",
    "777799",
    "777799",
    "777777",
  ]));
  loadImage(EMBLEMS + 2, emblem([
    "..........dc", "..........dc", ".........dcc", ".........dcc", "........dccc", "dddddddddccc", ".cccccccccii", "..bccccccihh",
    "....bcccciiw", ".....bcccihh", ".....cccccii", "....dccccccc", "....dcccccbb", "...dcccbb...", "...ccbb.....", "..cb........",
  ]));
  loadImage(EMBLEMS + 3, [
    "......dd......", "...cccddccc...", "..cccccccccc..", ".ccc..dd..ccc.", ".ccc..dd......", ".cccc.dd......", "..cccccccccc..",
    "...cccccccccc.", "......dd..cccc", "......dd...ccc", ".ccc..dd...ccc", ".cccc.dd..ccc.", "..cccccccccc..", "....cccccc....", "......dd......",
  ]);
  loadImage(EMBLEMS + 4, [
    "...6666......m..", "...6116.....m.m.", "..555555.m.m.m..", "..777777..m.m.m.", ".77777777..m.m..", ".7llllll7...m...", ".7lmmmml7.......",
    ".7lmmmml7.......", ".7lmmmml7.......", ".7llllll7.......", ".77777777.......", ".77777777.......", ".55555555.......",
  ]);
  // The garage buys cars: its sign is a car.
  loadImage(EMBLEMS + 5, paint(COMPACT, { k: 1, d: 11, b: 12, l: 13, g: 26, h: 27, w: 7, r: 9, x: 0, y: 0 }, true));

  loadImage(HEART, [".11.11.", "19a1991", "1a99991", "1999991", ".19991.", "..191..", "...1..."]);
  loadImage(HEART_EMPTY, [".11.11.", "1221221", "1222221", "1222221", ".12221.", "..121..", "...1..."]);
  const badge = ["....1....", "...1c1...", "1111c1111", "1ccccccc1", ".1ccdcc1.", ".1cdddc1.", "1cccdccc1", "1cc111cc1", "111...111"];
  loadImage(BADGE, badge);
  loadImage(BADGE_EMPTY, badge.map((row) => row.replace(/[cd]/g, "2")));
  loadImage(HEAD, [".11111.", "1ppppp1", "1pnnnp1", "1n1n1n1", "1nnnnn1", ".1n9n1.", "..111.."]);
  // Dots of the map: target, police, spray shop, garage.
  ["c", "9", "m", "b"].forEach((color, k) => loadImage(DOTS + k, [".11.", `1${color}${color}1`, `1${color}${color}1`, ".11."]));
  // Light in front of the cars at night: one pixel out of two, so that the street stays visible.
  const beam: string[] = [];
  for (let y = 0; y < 34; y++) {
    let row = "";
    for (let x = 0; x < 28; x++) {
      const inside = Math.abs(x - 13.5) < 5 + (34 - y) * 0.26 && y > Math.abs(x - 13.5) * 0.5;
      row += inside && (x + y) % 2 === 0 && (y > 14 || x % 2 === 0) ? "d" : ".";
    }
    beam.push(row);
  }
  loadImage(HEADLIGHT, beam);
  loadImage(SPARK, ["dw", "zd"]);
  loadImage(SKID, ["1.......1", "1.......1", "1.......1"]);
  loadImage(SPLASH, disc(24, (r, x, y) => (r > 1 || r < 0.55 || rough(x, y) < 0.3 ? "." : r > 0.8 ? "j" : "w")));
  loadImage(BOAT_IMAGE, emblem([
    "......1", ".....17", "....177", "...1777", "...17oo", "..177oo", "..17ooo", "..17ooo", ".177ooo", ".17o111", ".17o1qq", ".17o1rr", ".17o1qq",
    ".17o177", ".17o177", ".17o177", ".17o111", ".17oooo", ".17oaao", ".17oaao", ".17oooo", ".177ooo", "..17777", "..11111", "...1221", "...1111",
  ]));
}
