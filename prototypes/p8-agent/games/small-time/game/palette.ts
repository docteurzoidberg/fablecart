// The colors of the game. 0 to 35 can be used in images written as text; the city uses the ones above.
import { setColor } from "cart-sdk";

const BASE = [
  0x10131f, 0x0b0c14, 0x23263a, 0x3f4556, 0x626b7e, 0x959daf, 0xcdd4dc, 0xfaf9f2, // 0-7 black to white
  0x771c2b, 0xcf2f3c, 0xff7466, // 8-a red
  0xc9641f, 0xf4b52e, 0xffe88f, // b-d orange, yellow
  0x1d5236, 0x36944a, 0x86cf62, // e-g green
  0x1d2f70, 0x2f66cc, 0x7cbcf5, // h-j blue
  0x4b2467, 0x9148b8, 0xe98bcb, // k-m purple
  0xf2bd92, 0x9c6238, 0x5a3724, // n-p skin and brown
  0x1b2f45, 0x6da3b8, // q-r glass
  0x125059, 0x25a39a, 0x86e3d2, // s-u teal
  0x7f1420, 0xffffff, 0x000000, 0x2b1a14, 0xff9b3a, // v-z blood, white, black, dark brown, fire
];

export const ASPHALT = 40;
export const MARK = 43;
export const YELLOW_MARK = 44;
export const WALK = 45;
export const CURB = 48;
export const GRASS = 49;
export const WATER = 52;
export const PLANK = 56;
export const PAVE = 59;
export const PATH = 62;
export const SHADE = 64;

const CITY = [
  0x44464f, 0x4d4f59, 0x575a65, // 40 asphalt
  0xd9d6c4, 0xe0a83a, // 43 paint
  0x8b8478, 0x9f988a, 0xaea798, 0xc9c3b2, // 45 sidewalk, curb
  0x457a3a, 0x528b42, 0x64a04d, // 49 grass
  0x1d4f80, 0x24609a, 0x2f74b0, 0x8fc4dd, // 52 water, foam
  0x6b4c34, 0x7f5c3e, 0x926c4a, // 56 planks
  0x6f7078, 0x7c7d85, 0x898a92, // 59 yards
  0xc2a878, 0xd0b888, // 62 paths
  0x6c665d, 0x55565e, 0x376231, 0x35373f, // 64 shade of the sidewalk, yard, grass, asphalt
];

/** Each material has 8 colors: glass, dark wall, wall, light wall, dark roof, roof, light roof, lit glass. */
export const MATERIAL = 80;
const MATERIALS = [
  [0x2a3b52, 0x6e3b32, 0x94503f, 0xb0654e, 0x5c4a48, 0x786260, 0x9a817c, 0xffe08a], // brick
  [0x22384f, 0x77705f, 0x9d957f, 0xbdb49b, 0x7e7867, 0xa29b87, 0xc6bfaa, 0xffe08a], // sandstone
  [0x1d3a5a, 0x3d5a78, 0x527799, 0x7099ba, 0x414f60, 0x576a80, 0x7d92a8, 0xfff0b0], // glass tower
  [0x26303f, 0x54575f, 0x71757f, 0x8f949e, 0x4a4d56, 0x63676f, 0x888c95, 0xffe08a], // concrete
  [0x2b3348, 0x8a5a2c, 0xb87d3c, 0xd79c55, 0x8f5a34, 0xb57544, 0xd49a63, 0xffe9a8], // ochre
  [0x24303a, 0x35605c, 0x47807a, 0x64a198, 0x35534f, 0x4a716b, 0x6f988f, 0xffe08a], // verdigris
  [0x3a2b32, 0x8f8a86, 0xb9b3ac, 0xdcd6cc, 0x8a332c, 0xb04538, 0xcf6650, 0xffe08a], // house, red roof
  [0x3a2b32, 0x8d8b80, 0xb5b3a5, 0xd9d6c6, 0x3b4a66, 0x50638a, 0x7488ae, 0xffe08a], // house, blue roof
  [0x333333, 0x7a2f28, 0xa8443a, 0xc55c4e, 0x9c3d33, 0xbd5144, 0xd77566, 0xffe08a], // red container
  [0x333333, 0x24486e, 0x336496, 0x4a80b4, 0x2f5a88, 0x3f74a9, 0x6496c6, 0xffe08a], // blue container
  [0x333333, 0x80702a, 0xae9a3c, 0xcab656, 0xa08c34, 0xc0aa48, 0xdac872, 0xffe08a], // yellow container
  [0x26303f, 0x9aa0a6, 0xc3c9ce, 0xe6eaec, 0xb0b6bb, 0xd3d8db, 0xf2f4f4, 0xffe08a], // white, public buildings
];

/** Light of the day: how much of red, green and blue remains. */
const LIGHTS = [
  [1, 1, 1],
  [1.06, 0.86, 0.72],
  [0.46, 0.5, 0.78],
];

let applied = -1;

/** 0 is the day, 1 the sunset, 2 the night. */
export function setLight(light: number): void {
  if (light === applied) return;
  applied = light;
  const [r, g, b] = LIGHTS[light] as [number, number, number];
  const mix = (rgb: number, strength: number): number => {
    const part = (shift: number, k: number): number =>
      Math.min(255, Math.round(((rgb >> shift) & 255) * (1 + (k - 1) * strength))) << shift;
    return part(16, r) | part(8, g) | part(0, b);
  };
  BASE.forEach((rgb, i) => setColor(i, mix(rgb, 0.25)));
  CITY.forEach((rgb, i) => setColor(ASPHALT + i, mix(rgb, 1)));
  MATERIALS.forEach((material, m) =>
    material.forEach((rgb, i) => {
      // Windows are lit from the sunset on.
      const lit = i === 7 && light > 0;
      setColor(MATERIAL + m * 8 + i, lit ? rgb : i === 7 ? mix(material[0] as number, 1) : mix(rgb, 1));
    }),
  );
}
