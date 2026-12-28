// The city of Brassport: streets, blocks, buildings, trees, and the questions the rest of the game asks about them.
import { loadPixels, planeTiles, setMap } from "cart-sdk";
import { ASPHALT, CURB, GRASS, MARK, PATH, PAVE, PLANK, SHADE, WALK, WATER, YELLOW_MARK } from "./palette.ts";
import { DX, DY, hash, pick } from "./util.ts";

export const T = 16;
export const COLS = 112;
export const ROWS = 112;
export const WORLD = COLS * T;

// Kinds of ground.
export const SEA = 0;
export const ROAD = 1;
export const SIDEWALK = 2;
export const LAWN = 3;
export const HOUSE = 4;
export const YARD = 5;
export const DOCK = 6;
export const TRAIL = 7;
export const ZEBRA = 8;
export const RAIL = 9;

// First tile of every street, 4 tiles wide.
export const RX = [8, 24, 38, 56, 72, 86, 102];
export const RY = [8, 22, 36, 52, 66, 82, 98];
export const NODES = 7;

export interface Building {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
  /** How much bigger the roof looks than the ground: 0.1 is a house, 0.35 a tower. */
  height: number;
  material: number;
  style: number;
  seed: number;
}
export interface Tree {
  x: number;
  y: number;
  size: number;
}

export const ground = new Uint8Array(COLS * ROWS);
export const buildings: Building[] = [];
export const trees: Tree[] = [];

/** Streets that do not exist: `h` goes right from a crossing, `v` goes down. */
const MISSING = new Set(["v0,2", "v2,2", "v4,2", "v6,2", "v3,3", "h0,1", "v5,5"]);

/** True when a street leaves crossing (i, j) in direction d. */
export function street(i: number, j: number, d: number): boolean {
  if (d === 0) return j > 0 && !MISSING.has(`v${i},${j - 1}`);
  if (d === 1) return i < NODES - 1 && !MISSING.has(`h${i},${j}`);
  if (d === 2) return j < NODES - 1 && !MISSING.has(`v${i},${j}`);
  return i > 0 && !MISSING.has(`h${i - 1},${j}`);
}
export function nodeX(i: number): number {
  return ((RX[i] as number) + 2) * T;
}
export function nodeY(j: number): number {
  return ((RY[j] as number) + 2) * T;
}

export function kindAt(x: number, y: number): number {
  const c = Math.floor(x / T);
  const r = Math.floor(y / T);
  return c < 0 || r < 0 || c >= COLS || r >= ROWS ? SEA : (ground[r * COLS + c] as number);
}
/** True where nothing can go: walls and quay rails. */
export function solidAt(x: number, y: number): boolean {
  const kind = kindAt(x, y);
  return kind === HOUSE || kind === RAIL;
}
/** True when nothing solid stands between two points. */
export function clearLine(ax: number, ay: number, bx: number, by: number): boolean {
  const dx = bx - ax;
  const dy = by - ay;
  const steps = Math.ceil(Math.max(Math.abs(dx), Math.abs(dy)) / 10);
  for (let s = 1; s < steps; s++) {
    if (kindAt(ax + (dx * s) / steps, ay + (dy * s) / steps) === HOUSE) return false;
  }
  return true;
}

function fill(x0: number, y0: number, x1: number, y1: number, kind: number): void {
  for (let r = y0; r <= y1; r++) for (let c = x0; c <= x1; c++) ground[r * COLS + c] = kind;
}
function build(c0: number, r0: number, c1: number, r1: number, height: number, material: number, style = 0): void {
  fill(c0, r0, c1, r1, HOUSE);
  buildings.push({
    x0: c0 * T, y0: r0 * T, x1: (c1 + 1) * T, y1: (r1 + 1) * T, height, material, style,
    seed: Math.floor(hash(c0, r0, 5) * 1000),
  });
}

// Roof styles.
export const FLAT = 0;
export const RIDGE = 1;
export const HELIPAD = 2;
export const CROSS = 3;
export const STAR = 4;
export const DOLLAR = 5;
export const SPRAY = 6;
export const WRENCH = 7;
export const CONTAINER = 8;
export const SAWTOOTH = 9;

function downtown(c0: number, r0: number, c1: number, r1: number): void {
  const w = c1 - c0 + 1;
  const h = r1 - r0 + 1;
  if (w > 7 && w >= h) {
    const cut = c0 + Math.floor(w * (0.4 + hash(c0, r0, 1) * 0.2));
    downtown(c0, r0, cut - 1, r1);
    downtown(cut + 1, r0, c1, r1);
  } else if (h > 7) {
    const cut = r0 + Math.floor(h * (0.4 + hash(c0, r0, 2) * 0.2));
    downtown(c0, r0, c1, cut - 1);
    downtown(c0, cut + 1, c1, r1);
  } else {
    const v = hash(c0, r0, 3);
    const height = 0.13 + hash(c0, r0, 4) * 0.2;
    build(c0, r0, c1, r1, height, pick([0, 1, 2, 3, 4, 5, 2, 0], v), height > 0.27 && w > 3 && h > 3 ? HELIPAD : FLAT);
  }
}
function homes(c0: number, r0: number, c1: number, r1: number): void {
  fill(c0, r0, c1, r1, LAWN);
  for (let r = r0; r + 2 <= r1; r += 4) {
    for (let c = c0; c + 2 <= c1; c += 4) {
      const v = hash(c, r, 7);
      if (v < 0.14) {
        trees.push({ x: c * T + 24, y: r * T + 24, size: 1.2 });
        continue;
      }
      build(c, r, c + 2, r + 2 - (v > 0.7 ? 1 : 0), 0.07 + v * 0.04, v < 0.6 ? 6 : 7, RIDGE);
      if (c + 3 <= c1) trees.push({ x: c * T + 56, y: r * T + 20 + v * 24, size: 0.8 + v * 0.3 });
    }
  }
}
function works(c0: number, r0: number, c1: number, r1: number): void {
  fill(c0, r0, c1, r1, YARD);
  const cut = r0 + Math.floor((r1 - r0) / 2);
  build(c0, r0, c1 - 3, cut - 1, 0.1, pick([0, 3, 5], hash(c0, r0, 8)), SAWTOOTH);
  build(c0 + 3, cut + 2, c1, r1, 0.12, pick([3, 0, 4], hash(c0, r0, 9)), FLAT);
  build(c1 - 1, r0, c1 - 1, r0 + 1, 0.045, 8 + Math.floor(hash(c0, r0, 10) * 3), CONTAINER);
  build(c0, r1 - 1, c0 + 1, r1 - 1, 0.045, 8 + Math.floor(hash(c0, r0, 11) * 3), CONTAINER);
}
function park(c0: number, r0: number, c1: number, r1: number): void {
  fill(c0, r0, c1, r1, LAWN);
  const mc = Math.floor((c0 + c1) / 2);
  const mr = Math.floor((r0 + r1) / 2);
  fill(c0, mr, c1, mr + 1, TRAIL);
  fill(mc, r0, mc + 1, r1, TRAIL);
  fill(mc - 2, mr - 2, mc + 3, mr + 3, TRAIL);
  for (let r = r0; r <= r1; r++) {
    for (let c = c0; c <= c1; c++) {
      if (ground[r * COLS + c] === LAWN && hash(c, r, 12) < 0.2) {
        trees.push({ x: c * T + 8, y: r * T + 8, size: 0.8 + hash(c, r, 13) * 0.6 });
      }
    }
  }
}
function plaza(c0: number, r0: number, c1: number, r1: number): void {
  fill(c0, r0, c1, r1, YARD);
  const w = Math.floor((c1 - c0) / 2);
  build(c0, r0, c0 + w - 1, r0 + 3, 0.2, 4);
  build(c1 - 3, r1 - 4, c1, r1, 0.26, 2, HELIPAD);
  for (let c = c0; c <= c0 + w; c += 2) trees.push({ x: c * T + 8, y: r1 * T + 8, size: 0.8 });
}
function docks(c0: number, r0: number, c1: number, r1: number): void {
  fill(c0, r0, c1, r1, DOCK);
  for (let r = r0 + 1; r + 1 <= r1; r += 3) {
    for (let c = c0 + 1; c + 2 <= c1; c += 4) {
      const v = hash(c, r, 14);
      if (v < 0.3) continue;
      build(c, r, c + 2, r, 0.045 + (v > 0.7 ? 0.04 : 0), 8 + Math.floor(hash(c, r, 15) * 3), CONTAINER);
    }
  }
}

const BLOCKS = [
  "HHDDDH",
  "HHDZDD",
  "~~~~~~",
  "WDPPDH",
  "WWDDHH",
  "WWDZKK",
];

function makeGround(): void {
  ground.fill(SEA);
  // Two islands, then the streets, then what is between them.
  fill(7, 7, 106, 40, SIDEWALK);
  fill(7, 51, 106, 102, SIDEWALK);
  for (const i of [1, 3, 5]) fill((RX[i] as number) - 1, 41, (RX[i] as number) + 4, 50, SIDEWALK);
  for (let j = 0; j < NODES; j++) {
    for (let i = 0; i < NODES; i++) {
      const c = RX[i] as number;
      const r = RY[j] as number;
      fill(c, r, c + 3, r + 3, ROAD);
      if (street(i, j, 1)) fill(c + 4, r, (RX[i + 1] as number) - 1, r + 3, ROAD);
      if (street(i, j, 2)) fill(c, r + 4, c + 3, (RY[j + 1] as number) - 1, ROAD);
    }
  }
  for (let j = 0; j < NODES; j++) {
    for (let i = 0; i < NODES; i++) {
      const c = RX[i] as number;
      const r = RY[j] as number;
      if (street(i, j, 0)) fill(c, r - 1, c + 3, r - 1, ZEBRA);
      if (street(i, j, 2)) fill(c, r + 4, c + 3, r + 4, ZEBRA);
      if (street(i, j, 1)) fill(c + 4, r, c + 4, r + 3, ZEBRA);
      if (street(i, j, 3)) fill(c - 1, r, c - 1, r + 3, ZEBRA);
    }
  }
  for (let j = 0; j < 6; j++) {
    for (let i = 0; i < 6; i++) {
      const c0 = (RX[i] as number) + 5;
      const r0 = (RY[j] as number) + 5;
      let c1 = (RX[i + 1] as number) - 2;
      let r1 = (RY[j + 1] as number) - 2;
      const type = (BLOCKS[j] as string)[i];
      // Blocks joined over a missing street are made once, by the first of the two.
      if ((i === 3 && j === 3) || (i === 5 && j === 5) || (i === 0 && j === 1)) continue;
      if ((i === 2 && j === 3) || (i === 4 && j === 5)) c1 = (RX[i + 2] as number) - 2;
      if (i === 0 && j === 0) r1 = (RY[2] as number) - 2;
      if (type === "D") special(i, j, c0, r0, c1, r1) || downtown(c0, r0, c1, r1);
      if (type === "H") special(i, j, c0, r0, c1, r1) || homes(c0, r0, c1, r1);
      if (type === "W") special(i, j, c0, r0, c1, r1) || works(c0, r0, c1, r1);
      if (type === "P") park(c0, r0, c1, r1);
      if (type === "Z") plaza(c0, r0, c1, r1);
      if (type === "K") docks(c0, r0, c1, r1);
    }
  }
  // A pier without rails, south of the docks: the only place where one can fall into the sea.
  fill(90, 103, 97, 108, DOCK);
  // Rails along the water.
  for (let r = 1; r < ROWS - 1; r++) {
    for (let c = 1; c < COLS - 1; c++) {
      if (ground[r * COLS + c] !== SEA || (r >= 102 && c >= 88 && c <= 99)) continue;
      let shore = false;
      for (let y = -1; y <= 1; y++) {
        for (let x = -1; x <= 1; x++) {
          const near = ground[(r + y) * COLS + c + x] as number;
          if (near !== SEA && near !== RAIL) shore = true;
        }
      }
      if (shore) ground[r * COLS + c] = RAIL;
    }
  }
  for (let c = 13; c < 106; c += 3) {
    for (const r of [7, 40, 51, 102]) {
      if (ground[r * COLS + c] === SIDEWALK && (c < 88 || r !== 102)) trees.push({ x: c * T + 8, y: r * T + 8, size: 0.62 });
    }
  }
}

/** Blocks with a building the player must recognize. Returns false for the ordinary ones. */
function special(i: number, j: number, c0: number, r0: number, c1: number, r1: number): boolean {
  const half = c0 + Math.floor((c1 - c0) / 2);
  if (i === 4 && j === 0) {
    build(c0, r0, c1, r1, 0.2, 11, CROSS);
  } else if (i === 2 && j === 1) {
    downtown(c0, r0, half - 1, r1);
    build(half + 1, r0, c1, r1, 0.2, 3, STAR);
  } else if (i === 2 && j === 4) {
    build(c0, r0, half + 1, r1, 0.17, 1, DOLLAR);
    downtown(half + 3, r0, c1, r1);
  } else if (i === 1 && j === 3) {
    fill(c0, r0, c1, r1, YARD);
    build(c0, r0, c1, r0 + 4, 0.09, 5, SPRAY);
    build(c0, r1 - 1, c0 + 2, r1, 0.13, 0);
  } else if (i === 0 && j === 4) {
    fill(c0, r0, c1, r1, YARD);
    build(c0, r0, c1 - 4, r1, 0.1, 4, WRENCH);
    build(c1 - 2, r0, c1, r0 + 2, 0.12, 3);
    build(c1 - 1, r1 - 1, c1, r1 - 1, 0.045, 9, CONTAINER);
  } else {
    return false;
  }
  return true;
}

// ---- Pictures of the ground ----

const TILE_IMAGES = 300;
const known = new Map<string, number>();

function tileImage(key: string, paint: (x: number, y: number) => number): number {
  const found = known.get(key);
  if (found !== undefined) return found;
  const image = TILE_IMAGES + known.size;
  const pixels: number[] = [];
  for (let y = 0; y < T; y++) for (let x = 0; x < T; x++) pixels.push(paint(x, y));
  loadPixels(image, T, T, pixels);
  known.set(key, image);
  return image;
}
const at = (c: number, r: number): number => ground[r * COLS + c] ?? SEA;
const paved = (kind: number): boolean => kind === ROAD || kind === ZEBRA;

function grain(x: number, y: number, seed: number, base: number): number {
  const v = hash(x, y, seed);
  return base + (v < 0.12 ? 0 : v > 0.9 ? 2 : 1);
}

function groundImage(c: number, r: number): number {
  const kind = at(c, r);
  const variant = Math.floor(hash(c, r, 20) * 4);
  // The light comes from the top left: buildings shade the tile on their right and below them.
  const shade = kind !== HOUSE && kind !== SEA && kind !== RAIL
    ? (at(c - 1, r) === HOUSE ? 1 : 0) + (at(c, r - 1) === HOUSE ? 2 : 0) + (at(c - 1, r - 1) === HOUSE ? 4 : 0)
    : 0;
  const dark = (x: number, y: number): boolean =>
    ((shade & 1) !== 0 && x < 7 && ((shade & 4) !== 0 || y > x)) ||
    ((shade & 2) !== 0 && y < 7 && ((shade & 4) !== 0 || x > y)) ||
    (shade === 4 && x < 7 && y < 7);

  if (kind === SEA) {
    return tileImage(`sea${variant}`, (x, y) => {
      const wave = (x + variant * 5 + Math.round(Math.sin((y + variant * 3) * 0.8) * 2)) % 16;
      return y % 8 === variant % 4 && wave < 6 ? WATER + 2 : hash(x, y, variant) < 0.08 ? WATER : WATER + 1;
    });
  }
  if (kind === RAIL) {
    // A stone edge on every side that touches the land.
    let mask = 0;
    for (let d = 0; d < 4; d++) {
      const near = at(c + (DX[d] as number), r + (DY[d] as number));
      if (near !== SEA && near !== RAIL) mask |= 1 << d;
    }
    let corner = 0;
    for (let k = 0; k < 4; k++) {
      const near = at(c + (k === 0 || k === 3 ? -1 : 1), r + (k < 2 ? -1 : 1));
      if (near !== SEA && near !== RAIL) corner |= 1 << k;
    }
    return tileImage(`rail${mask},${corner},${variant}`, (x, y) => {
      const edges = [y, 15 - x, 15 - y, x];
      let near = 99;
      edges.forEach((e, d) => {
        if (mask & (1 << d)) near = Math.min(near, e);
      });
      [[x, y], [15 - x, y], [15 - x, 15 - y], [x, 15 - y]].forEach(([a, b], k) => {
        if (corner & (1 << k)) near = Math.min(near, Math.max(a as number, b as number));
      });
      if (near < 2) return CURB;
      if (near < 5) return (x + y) % 8 < 2 ? 3 : WALK;
      if (near < 7) return 2;
      if (near < 9) return hash(x, y, 9) < 0.6 ? WATER + 3 : WATER + 2;
      return hash(x, y, variant) < 0.08 ? WATER + 2 : WATER + 1;
    });
  }
  if (kind === ROAD) {
    const i = RX.findIndex((v) => c >= v && c < v + 4);
    const j = RY.findIndex((v) => r >= v && r < v + 4);
    const crossing = i >= 0 && j >= 0;
    const vertical = i >= 0 && !crossing;
    const k = vertical ? c - (RX[i] as number) : r - (RY[j] as number);
    const step = vertical ? r % 2 : c % 2;
    return tileImage(crossing ? `cross${variant}` : `road${vertical},${k},${step},${variant}`, (x, y) => {
      const across = vertical ? x : y;
      const along = vertical ? y : x;
      if (!crossing) {
        if (k === 1 && across === 15 && step === 0) return YELLOW_MARK;
        if (k === 2 && across === 0 && step === 0) return YELLOW_MARK;
        if (((k === 0 && across === 0) || (k === 3 && across === 15)) && along >= 0) return ASPHALT;
      }
      return grain(x, y, 30 + variant, ASPHALT);
    });
  }
  if (kind === ZEBRA) {
    const vertical = RX.some((v) => c >= v && c < v + 4);
    return tileImage(`zebra${vertical}`, (x, y) => {
      const across = vertical ? x : y;
      const along = vertical ? y : x;
      return across % 8 >= 2 && across % 8 < 6 && along > 2 && along < 13 ? MARK : grain(x, y, 31, ASPHALT);
    });
  }
  if (kind === SIDEWALK) {
    let mask = 0;
    for (let d = 0; d < 4; d++) if (paved(at(c + (DX[d] as number), r + (DY[d] as number)))) mask |= 1 << d;
    return tileImage(`walk${mask},${shade},${variant & 1}`, (x, y) => {
      const edges = [y, 15 - x, 15 - y, x];
      for (let d = 0; d < 4; d++) if (mask & (1 << d) && (edges[d] as number) < 2) return (edges[d] as number) < 1 ? 4 : CURB;
      if (dark(x, y)) return SHADE;
      if (x % 8 === 0 || y % 8 === 0) return WALK;
      return hash(x, y, 40 + (variant & 1)) < 0.1 ? WALK + 2 : WALK + 1;
    });
  }
  if (kind === LAWN) {
    return tileImage(`lawn${variant},${shade}`, (x, y) => (dark(x, y) ? SHADE + 2 : grain(x, y, 50 + variant, GRASS)));
  }
  if (kind === TRAIL) {
    return tileImage(`trail${variant}`, (x, y) => (hash(x, y, 60 + variant) < 0.25 ? PATH + 1 : PATH));
  }
  if (kind === DOCK) {
    return tileImage(`dock${variant & 1},${shade}`, (x, y) =>
      dark(x, y) || y % 5 === 4 ? PLANK : hash(Math.floor(x / 6), y, 70 + (variant & 1)) < 0.3 ? PLANK + 2 : PLANK + 1);
  }
  if (kind === YARD) {
    return tileImage(`yard${variant},${shade}`, (x, y) => (dark(x, y) ? SHADE + 1 : grain(x, y, 80 + variant, PAVE)));
  }
  return tileImage("house", () => 2);
}

export function initCity(): void {
  makeGround();
  const cells: number[] = [];
  for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) cells.push(groundImage(c, r));
  planeTiles(0, COLS, ROWS, 16);
  setMap(0, cells);
  makeRoutes();
}

// ---- Finding one's way ----

const INFINITE = 1e9;
const routes = new Float64Array(NODES ** 4);

function makeRoutes(): void {
  const count = NODES * NODES;
  routes.fill(INFINITE);
  for (let j = 0; j < NODES; j++) {
    for (let i = 0; i < NODES; i++) {
      const a = j * NODES + i;
      routes[a * count + a] = 0;
      if (street(i, j, 1)) {
        const length = nodeX(i + 1) - nodeX(i);
        routes[a * count + a + 1] = length;
        routes[(a + 1) * count + a] = length;
      }
      if (street(i, j, 2)) {
        const length = nodeY(j + 1) - nodeY(j);
        routes[a * count + a + NODES] = length;
        routes[(a + NODES) * count + a] = length;
      }
    }
  }
  for (let k = 0; k < count; k++) {
    for (let a = 0; a < count; a++) {
      const first = routes[a * count + k] as number;
      if (first === INFINITE) continue;
      for (let b = 0; b < count; b++) {
        const length = first + (routes[k * count + b] as number);
        if (length < (routes[a * count + b] as number)) routes[a * count + b] = length;
      }
    }
  }
}
/** Length of the drive between two crossings. */
export function route(i0: number, j0: number, i1: number, j1: number): number {
  return routes[(j0 * NODES + i0) * NODES * NODES + j1 * NODES + i1] as number;
}
export function nearestNode(x: number, y: number): [number, number] {
  let best = INFINITE;
  let found: [number, number] = [0, 0];
  for (let j = 0; j < NODES; j++) {
    for (let i = 0; i < NODES; i++) {
      const d = Math.abs(nodeX(i) - x) + Math.abs(nodeY(j) - y);
      if (d < best) {
        best = d;
        found = [i, j];
      }
    }
  }
  return found;
}
/** Direction to take at crossing (i, j) to drive to a point, or -1 when it is the closest crossing. */
export function routeDirection(i: number, j: number, x: number, y: number, avoid = -1): number {
  const [ti, tj] = nearestNode(x, y);
  let best = INFINITE;
  let found = -1;
  for (let d = 0; d < 4; d++) {
    if (!street(i, j, d) || d === avoid) continue;
    const ni = i + (DX[d] as number);
    const nj = j + (DY[d] as number);
    const length = Math.abs(nodeX(ni) - nodeX(i)) + Math.abs(nodeY(nj) - nodeY(j)) + route(ni, nj, ti, tj);
    if (length < best) {
      best = length;
      found = d;
    }
  }
  return i === ti && j === tj ? -1 : found;
}

/** Name of the district around a point. */
export function district(x: number, y: number): string {
  const c = x / T;
  const r = y / T;
  if (r < 7 || r > 103 || c < 7 || c > 107) return "THE BAY";
  if (r > 40 && r < 51) return "RUST RIVER";
  if (r < 46) return c < 40 ? "GULL HEIGHTS" : c < 74 ? "MIDTOWN" : "COPPERGATE";
  if (r > 84 && c > 74) return "SALT DOCKS";
  if (r < 68 && c > 40 && c < 74) return "LANTERN PARK";
  return c < 40 ? "TIN ROW" : c < 74 ? "BANKSIDE" : "EASTMOOR";
}
