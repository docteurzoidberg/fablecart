/** One way to place the menus. All of them have the same style, the same words and the same buttons. */
import type { Screen } from "./model.ts";

export interface Layout {
  /** How many things are side by side on a screen: 1 for a list. */
  columns(screen: Screen): number;
  main(): void;
  games(): void;
  pause(): void;
  states(title: string): void;
  /** Buttons that this layout reads by itself. True when nothing is left to do. */
  input?(): boolean;
}
