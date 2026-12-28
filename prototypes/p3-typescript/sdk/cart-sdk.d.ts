// Console functions available to TypeScript cartridges.
// main.ts must export init(), called once, and update(), called 60 times per second.

declare module "cart-sdk" {
  export type Button = "left" | "right" | "up" | "down" | "a" | "b" | "start" | "select";

  /**
   * The picture is made of planes, back to front: 0, 1, 2, 3, then WINDOW, which never scrolls.
   * Color 0 is transparent; behind everything, palette entry 0 is the backdrop.
   * At the start, planes 0 and WINDOW are bitmaps and the others are off.
   */
  export type Plane = 0 | 1 | 2 | 3 | 4;
  /** The fixed plane, for scores and dialogs. */
  export const WINDOW: 4;

  /** Changes a palette entry (0 to 255). `rgb` is 0xRRGGBB. */
  export function setColor(index: number, rgb: number): void;

  /** Loads an image (0 to 1023) drawn as text: "." is transparent, 0-9 and a-z are colors 0 to 35. */
  export function loadImage(image: number, rows: readonly string[]): void;
  /** Loads an image from palette indices, row by row. */
  export function loadPixels(image: number, width: number, height: number, pixels: readonly number[]): void;

  export interface Flip {
    flipX?: boolean;
    flipY?: boolean;
  }
  export interface SpriteOptions extends Flip {
    /** The plane just behind the sprite. 3 by default: in front of every scrolling plane. */
    priority?: Plane;
    /** Degrees, clockwise, around the center of the image. */
    angle?: number;
    /** 1 is the normal size. The center of the image stays in place. */
    zoom?: number;
  }
  /** Shows an image for this frame only. (x, y) is its top left corner. At most 512 per frame. */
  export function sprite(image: number, x: number, y: number, options?: SpriteOptions): void;

  /** Hides a plane and forgets its content. */
  export function planeOff(plane: Plane): void;
  /** Turns a plane into a 320x240 bitmap for clear, rect and text. It keeps its content between frames. */
  export function planeBitmap(plane: Plane): void;
  /** Turns a plane into a map of 8x8 or 16x16 tiles, which repeats endlessly. */
  export function planeTiles(plane: Plane, columns: number, rows: number, tileSize: 8 | 16): void;
  /** Fills the whole map with image numbers, row by row. -1 is an empty cell. */
  export function setMap(plane: Plane, cells: readonly number[]): void;
  export function setTile(plane: Plane, column: number, row: number, image: number, flip?: Flip): void;
  /** Image number of a cell, or -1 when it is empty or outside of the map. */
  export function getTile(plane: Plane, column: number, row: number): number;

  /** Shows the plane from its pixel (x, y). Cancels transform and floor. */
  export function scroll(plane: Plane, x: number, y: number): void;
  /** Shifts one screen line (0 to 239) of a plane, for waves and parallax. Stays until changed. */
  export function scrollLine(plane: Plane, line: number, offset: number): void;
  /**
   * Shows a plane through a camera above its pixel (x, y), which is at the center of the screen.
   * `angle` turns the camera clockwise, so the picture turns the other way: 0 has the top of the map up,
   * 90 has its right side up. A zoom of 2 doubles the size.
   */
  export function transform(plane: Plane, x: number, y: number, angle: number, zoom: number): void;
  /**
   * Shows a plane as a floor in perspective, below the screen line `horizon`.
   * The camera is above pixel (x, y) and looks towards `angle`: 0 is up on the map, 90 is right.
   */
  export function floor(plane: Plane, x: number, y: number, angle: number, height: number, horizon: number): void;

  /** Selects the bitmap plane that receives clear, rect and text. Every frame starts with plane 0. */
  export function drawTo(plane: Plane): void;
  export function clear(color: number): void;
  export function rect(x: number, y: number, width: number, height: number, color: number): void;
  /** Each character is 4 pixels wide and 5 high. */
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
