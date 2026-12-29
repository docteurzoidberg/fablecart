// The keyboard, the gamepads and the recordings of the page, without a browser.
import { allButtons, describe, padButtons, padPlayers } from "../../p2-abi/web/gamepads.js";

const pad = (pressed, axes = [0, 0]) => ({ axes, buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: pressed.includes(i), value: 0 })) });

/** Pairs of a name and a result, for the caller to report. */
export const padChecks = [
  ["buttons are at the places of the console", padButtons(pad([0, 1, 2, 3])) === (1 << 5) + (1 << 4) + (1 << 9) + (1 << 8)],
  ["cross, shoulders, START and SELECT", padButtons(pad([12, 15, 4, 7, 9, 8])) === (1 << 2) + (1 << 1) + (1 << 10) + (1 << 11) + (1 << 6) + (1 << 7)],
  ["the stick is the cross", padButtons(pad([], [-0.9, 0.7])) === 1 + 8 && padButtons(pad([], [0.2, -0.2])) === 0],
  ["one gamepad for two players leaves the keyboard to player 1", padPlayers(1, 2).join() === "1" && padPlayers(2, 2).join() === "0,1" && padPlayers(1, 1).join() === "0"],
  ["each player has their own buttons", allButtons(1, [pad([14]), pad([15]), pad([12])], 4).join() === `${1 + 65536},${2 + 4 * 65536}`],
  ["bit 31 stays positive", allButtons(0, [pad([3, 4, 5]), pad([])], 4)[0] > 0],
  ["the page tells who plays with what", describe(1, 2).includes("Player 2: gamepad") && !describe(1, 2).includes("plug") && describe(0, 2).includes("for player 2") && describe(1, 3).includes("for player 3")],
];
