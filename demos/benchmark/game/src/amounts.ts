// How many things each scene of the speed part holds. Made by tools/speed/standard.py.
import type { SceneName } from "./scenes.ts";

/** Pages that call every function of the console come first. */
export const WITH_PAGES = true;
/** Frames of each scene. */
export const LENGTH = 600;
export const AMOUNTS: readonly { name: SceneName; count: number }[] = [
  { name: "platforms", count: 401 },
  { name: "swarm", count: 415 },
  { name: "race", count: 1401 },
  { name: "flight", count: 473 },
  { name: "paths", count: 914 },
];
