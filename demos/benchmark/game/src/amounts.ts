// How many things each scene of the speed part holds. Made by prototypes/p10-speed/standard.py.
import type { SceneName } from "./scenes.ts";

/** Pages that call every function of the console come first. */
export const WITH_PAGES = true;
/** Frames of each scene. */
export const LENGTH = 600;
export const AMOUNTS: readonly { name: SceneName; count: number }[] = [
  { name: "platforms", count: 323 },
  { name: "swarm", count: 345 },
  { name: "race", count: 1019 },
  { name: "flight", count: 398 },
  { name: "paths", count: 727 },
];
