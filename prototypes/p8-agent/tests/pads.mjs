// The keyboard, the gamepads, the mouse and the size of the picture, without a browser.
import { wholeWidth } from "../../../software/web/whole-screen.js";
import { allButtons, describe, padButtons, padPlayers } from "../../../software/web/gamepads.js";
import { mouseButtons, toPixel } from "../../../software/web/mouse.js";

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
  ["the page tells that a game has a mouse", describe(0, 1, true).startsWith("Mouse: move and click") && !describe(0, 1).includes("ouse")],
  ["the mouse gives a pixel of the console", toPixel(100, 50, { left: 100, top: 50, width: 960, height: 720 }).join() === "0,0" && toPixel(1059.9, 769.9, { left: 100, top: 50, width: 960, height: 720 }).join() === "319,239"],
  ["and stays on the border outside", toPixel(-5, 9000, { left: 0, top: 0, width: 640, height: 480 }).join() === "0,239"],
  ["its buttons follow those of the gamepad", mouseButtons(1) === 1 << 12 && mouseButtons(2) === 1 << 13 && mouseButtons(4) === 0],
  ["the full screen keeps square pixels", wholeWidth(1920, 1080, 1) === 1280 && wholeWidth(1280, 720, 1.5) * 1.5 === 1280 && wholeWidth(1280, 720, 1) === 960 && wholeWidth(100, 100, 1) === 320],
];
