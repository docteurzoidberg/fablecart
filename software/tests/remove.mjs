import { rmSync } from "node:fs";

/**
 * Removes a folder in which a program that was just stopped may still write: Chrome has several processes, and they end one by one.
 * The option maxRetries of rmSync is not enough: it does not look for the files that arrived since.
 */
export function removeFolder(folder) {
  for (let left = 50; ; left--) {
    try {
      return rmSync(folder, { recursive: true, force: true });
    } catch (error) {
      if (left === 0) throw error;
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 200);
    }
  }
}
