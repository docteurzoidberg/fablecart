/**
 * Landscape seen from above ground, drawn from a map of heights: a smooth ground, or cubes.
 *
 * The map has 256x256 cells and repeats endlessly. x goes right and y goes down on the map,
 * z goes up. Angles are in degrees: 0 looks towards the top of the map, 90 towards its right.
 */
declare module "voxel" {
  /** Invents a landscape with lakes and mountains. It takes 56 palette entries, from `firstColor`. */
  export function landscape(seed: number, firstColor: number): void;
  /**
   * Uses your own map: two images of 256x256 pixels, loaded with loadPixels.
   * One holds the heights, the other one the colors. `scale` multiplies the heights (0.25 is a good start).
   */
  export function load(heightsImage: number, colorsImage: number, scale: number): void;
  /**
   * Chooses how the ground looks: 0 for a smooth ground (at the start), or cubes of 2, 4, 8 or 16 cells.
   * With your own map, the color of a cell is the top of the cube. Its sides use the palette entries
   * 3 and 5 places before, and the edges 2 places before their face: give each material 8 entries,
   * from dark to light, and use the last one in the map.
   */
  export function blocks(size: 0 | 2 | 4 | 8 | 16): void;
  /** Height of the ground at (x, y), as it is drawn. */
  export function height(x: number, y: number): number;
  /**
   * Draws the landscape in the bitmap plane selected with drawTo. The sky stays transparent.
   * `horizon` is the screen line at eye level: move it to look up or down.
   * `distance` is how far one can see, up to 400: 200 is a good start.
   */
  export function draw(x: number, y: number, z: number, angle: number, horizon: number, distance: number): void;
  /**
   * Finds where a point of the world is in the last picture drawn. Returns 0 when it is hidden
   * or out of sight. After a 1, read screenX, screenY and scale to place a sprite.
   */
  export function project(x: number, y: number, z: number): 0 | 1;
  export function screenX(): number;
  export function screenY(): number;
  /** Size on the screen of one map cell, in pixels: use it as a zoom. */
  export function scale(): number;
}
