// Console functions available to TypeScript cartridges.
// main.ts must export init(), called once, and update(), called 60 times per second.

declare module "cart-sdk" {
  export type Button = "left" | "right" | "up" | "down" | "a" | "b" | "start" | "select";

  /** Fills the screen (320x240) with a palette color. */
  export function clear(color: number): void;
  /** Changes a palette entry (0 to 255). `rgb` is 0xRRGGBB. */
  export function setColor(index: number, rgb: number): void;
  /** Draws a filled rectangle. */
  export function rect(x: number, y: number, width: number, height: number, color: number): void;
  /** Loads a sprite (id 0 to 255) drawn as text: "." is transparent, 0-9 and a-z are colors 0 to 35. */
  export function loadSprite(id: number, rows: readonly string[]): void;
  /** Draws a sprite. `flags`: 1 flips horizontally, 2 vertically, 3 both. */
  export function sprite(id: number, x: number, y: number, flags?: number): void;
  /** Draws text. Each character is 4 pixels wide and 5 high. */
  export function text(message: string, x: number, y: number, color: number): void;
  /** True while the button is held. */
  export function button(button: Button): boolean;
  /** True only on the frame where the button goes down. */
  export function buttonPressed(button: Button): boolean;
  /** Number of frames since the start. */
  export function frame(): number;
  /** Random integer from 0 to `limit` - 1. Replays give the same numbers. */
  export function random(limit: number): number;
  /** Writes a line to the log. */
  export function log(...values: unknown[]): void;
}

declare const console: { log(...values: unknown[]): void };
