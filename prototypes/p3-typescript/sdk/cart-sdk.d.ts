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
  /**
   * Each character is 4 pixels wide and 5 high, with accents in the 2 lines above `y` and tails in the line below:
   * leave 9 pixels between lines, 7 in capitals without accents.
   */
  export function text(message: string, x: number, y: number, color: number): void;

  /** True while the button is held. */
  export function button(button: Button): boolean;
  /** True only on the frame where the button goes down. */
  export function buttonPressed(button: Button): boolean;
  /**
   * Loads every sound and song of the game from a text file of its folder, usually "sounds.txt".
   * One line per sound, then songs with one line per track:
   *
   *   echo delay=250 feedback=35 volume=50
   *   sound lead wave=square duty=25 attack=5 decay=80 sustain=60 release=100 echo=30
   *   sound coin wave=square notes=B5,E6 step=70 length=300
   *   sound snare sample=0
   *
   *   song theme tempo=132 beats=2
   *   lead:  C4 - E4 . G4! - - - | A4 - - - G4 - - .
   *   snare: . . . . x . . .     | . . . . x . . x
   *
   * Waves: square, triangle, saw, sine, noise, shape=32 digits from 0 to f, or sample=NUMBER.
   * Settings, with the value used when it is missing: volume=70, pan=0 (-100 to 100), duty=50; attack=2,
   * decay=100, release=60 (ms), sustain=60 (percent); length=100 (ms, or hold); note=C4, or notes=C4,E4 with
   * step=60 (ms each); slide=0 (semitones per second), vibrato=0 (hundredths of a semitone), speed=6 (vibrato
   * waves per second); echo=0 (percent), priority=5 (0 to 9, songs have 3), loop=no (samples).
   * A sample plays to its end, at its own level, unless length= or sustain= says otherwise.
   * A step of a song is a note, "x" for the usual note of the sound, "-" to hold, "." for silence, and "!" after
   * a note makes it louder. There are 4 steps per beat and 4 beats per bar, unless the song says steps= or beats=.
   * Lines with the same name follow each other. "lead#2:" is a second track with the sound "lead".
   * A shorter track repeats. "#" at the start of a word begins a comment.
   */
  export function loadSounds(file: string): void;
  /** Loads a WAV file of the game as sample 0 to 63. Together, samples hold 2 MB: 21 seconds at 48000 Hz. */
  export function loadWav(sample: number, file: string): void;
  /** Loads a computed sample: values from -1 to 1, `rate` of them per second. */
  export function loadSample(sample: number, rate: number, values: readonly number[]): void;

  type Digit = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9;
  export type Note = `${"A" | "B" | "C" | "D" | "E" | "F" | "G"}${"" | "#" | "b"}${Digit}`;
  export interface SoundOptions {
    /** "C4", "F#3", "Bb2", or a number of semitones where 60 is C4. The note of the sound by default. */
    note?: Note | number;
    /** 0 to 100. 100 by default. */
    volume?: number;
    /** -100 is left, 100 is right. */
    pan?: number;
  }
  /**
   * Plays a sound by its name. 16 sounds are heard together, notes of the song included: beyond that, the one with
   * the lowest priority is cut. Returns a number for tuneSound and stopSound, or 0 when the sound was not played.
   */
  export function playSound(name: string, options?: SoundOptions): number;
  /** Changes a sound while it plays: an engine, for example. What is not given stays as it is. */
  export function tuneSound(sound: number, options: SoundOptions): void;
  /** Ends a sound, with its release. Needed for the sounds with length=hold. */
  export function stopSound(sound: number): void;
  /** Plays a song again and again, in place of the current one. */
  export function playMusic(name: string, options?: { loop?: boolean }): void;
  export function stopMusic(): void;

  /** Number of frames since the start. */
  export function frame(): number;
  /** Random integer from 0 to `limit` - 1. Replays give the same numbers. */
  export function random(limit: number): number;
  /**
   * Follows a number of the game: "./console run" then tells how it changed, frame by frame.
   * Call it on every update, with the score, the lives, a position... It changes nothing for the player.
   */
  export function watch(name: string, value: number | boolean): void;
  /** Writes a line to the log. */
  export function log(...values: unknown[]): void;
}

declare const console: { log(...values: unknown[]): void };
