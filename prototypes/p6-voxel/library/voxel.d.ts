/**
 * Landscape seen from above ground, drawn from a map of heights: a smooth ground, or cubes.
 * On top of it, objects made of cubes: ships, trees, characters, pieces of an explosion.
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
   * A point `ahead` cells in front of the eye, `right` cells to the right and at height `h` is drawn at
   * column 160 + right * 160 / ahead, line horizon + (z - h) * 160 / ahead.
   */
  export function draw(x: number, y: number, z: number, angle: number, horizon: number, distance: number): void;
  /** Same as `draw`, without the ground: an empty picture, seen from there. For games that only use models. */
  export function look(x: number, y: number, z: number, angle: number, horizon: number, distance: number): void;

  /**
   * Prepares a material for the models and the cubes: 8 shades of a color, in the palette entries from `firstColor`.
   * `number` is the pixel that stands for it in the images of the models: 1 to 35 for the characters `1` to `z`.
   */
  export function material(number: number, firstColor: number, rgb: number): void;
  /**
   * Draws an object made of cubes, where it stands in the world. The ground and the other models hide what is behind them.
   *
   * The object is an image, cut into `layers` of the same height, one below the other: the first one is the top of the
   * object, the last one its bottom. A layer is seen from above, its first row is the front. Pixel 0 (`.`) is empty,
   * the others are numbers of materials. This little plane has 3 layers of 5x4 cubes:
   *
   *     loadImage(20, [
   *       ".....", ".....", ".....", "..1..",
   *       "..2..", "..3..", "11111", "..1..",
   *       ".....", "..1..", "..1..", ".....",
   *     ]);
   *     drawModel(20, 3, x, y, z, 1, angle, 0, 0, 0);
   *
   * x, y and z are the center of the object, `size` is the side of a cube, in cells of the map.
   * `angle` turns it like the camera, `pitch` raises its front, `roll` lowers its right side, in degrees.
   * `flash` paints it with a single material, for a hit; 0 keeps its own.
   *
   * Call it after `draw` or `look`, with the same plane selected, and before drawing anything else in that plane.
   */
  export function drawModel(
    image: number, layers: number, x: number, y: number, z: number, size: number, angle: number, pitch: number, roll: number, flash: number,
  ): void;
  /** Draws one cube, with the same rules: pieces of an explosion, bullets, smoke. */
  export function drawCube(x: number, y: number, z: number, size: number, material: number): void;

  /**
   * Finds where a point of the world is in the last picture drawn. Returns 0 when it is hidden
   * or out of sight. After a 1, read screenX, screenY and scale to place a sprite.
   * The map repeats: a point more than 400 cells away stands for its nearest copy.
   */
  export function project(x: number, y: number, z: number): 0 | 1;
  export function screenX(): number;
  export function screenY(): number;
  /** Size on the screen of one map cell, in pixels: use it as a zoom. */
  export function scale(): number;
}
