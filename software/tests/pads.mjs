// The keyboard, the gamepads, the mouse and the size of the picture, without a browser.
import { wholeWidth } from "../web/whole-screen.js";
import { allButtons, describe, heldDevices, padButtons, padDevice, padPlayers } from "../web/gamepads.js";
import { asksForPause } from "../web/pause.js";
import { textsOf } from "../web/texts.js";
import { mouseButtons, toPixel } from "../web/mouse.js";

const pad = (pressed, axes = [0, 0]) => ({ axes, buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: pressed.includes(i), value: 0 })) });

const told = (count, players, mouse = false, language = "en") => describe(count, players, mouse, textsOf(language).controls);
const shape = (texts) => JSON.stringify(texts, (_, value) => (typeof value === "string" ? "" : value));

/** Pairs of a name and a result, for the caller to report. */
export const padChecks = [
  ["buttons are at the places of the console", padButtons(pad([0, 1, 2, 3])) === (1 << 5) + (1 << 4) + (1 << 9) + (1 << 8)],
  ["cross, shoulders, START and SELECT", padButtons(pad([12, 15, 4, 7, 9, 8])) === (1 << 2) + (1 << 1) + (1 << 10) + (1 << 11) + (1 << 6) + (1 << 7)],
  ["the stick is the cross", padButtons(pad([], [-0.9, 0.7])) === 1 + 8 && padButtons(pad([], [0.2, -0.2])) === 0],
  ["one gamepad for two players leaves the keyboard to player 1", padPlayers(1, 2).join() === "1" && padPlayers(2, 2).join() === "0,1" && padPlayers(1, 1).join() === "0"],
  ["each player has their own buttons", allButtons(1, [pad([14]), pad([15]), pad([12])], 4).join() === `${1 + 65536},${2 + 4 * 65536}`],
  ["a gamepad is known by the text of the browser", [
    ["Xbox 360 Controller (XInput STANDARD GAMEPAD)", "xbox"], ["045e-028e-Microsoft X-Box 360 pad", "xbox"], ["DualSense Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 0ce6)", "playstation5"],
    ["Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 09cc)", "playstation"], ["057e-2009-Pro Controller", "nintendo"],
  ].every(([id, device]) => padDevice({ id, mapping: "standard" }) === device) && padDevice({ id: "1eaf-0024-ClockworkPI uConsole", mapping: "" }) === "gamepad"],
  ["a gamepad comes before the keyboard, for the names", heldDevices([], 1)[0] === "keyboard" && heldDevices([pad([])], 1)[0] === "gamepad" && heldDevices([pad([])], 2).slice(0, 2).join() === "keyboard,gamepad"],
  ["bit 31 stays positive", allButtons(0, [pad([3, 4, 5]), pad([])], 4)[0] > 0],
  ["the page tells who plays with what", told(1, 2).includes("Player 2: gamepad") && !told(1, 2).includes("plug") && told(0, 2).includes("for player 2") && told(1, 3).includes("for player 3")],
  ["the page tells that a game has a mouse", told(0, 1, true).startsWith("Mouse: move and click") && !told(0, 1).includes("ouse")],
  ["in French too", told(1, 2, true, "fr").startsWith("Joueur 1 : bouger la souris") && told(1, 2, true, "fr").includes("Joueur 2 : manette") && told(0, 1, false, "fr").startsWith("Clavier : flèches")],
  ["both languages have the same texts, and an unknown one is English", shape(textsOf("fr")) === shape(textsOf("en")) && textsOf("xx") === textsOf("en") && textsOf("constructor") === textsOf("en") && textsOf(null) === textsOf("en")],
  ["START and SELECT of one player ask for the pause", asksForPause([0xc0, 0]) && asksForPause([0, 0xc0 * 65536]) && !asksForPause([0x40, 0x80]) && !asksForPause([0x40 + 0x80 * 65536, 0])],
  ["the mouse gives a pixel of the console", toPixel(100, 50, { left: 100, top: 50, width: 960, height: 720 }).join() === "0,0" && toPixel(1059.9, 769.9, { left: 100, top: 50, width: 960, height: 720 }).join() === "319,239"],
  ["and stays on the border outside", toPixel(-5, 9000, { left: 0, top: 0, width: 640, height: 480 }).join() === "0,239"],
  ["its buttons follow those of the gamepad", mouseButtons(1) === 1 << 12 && mouseButtons(2) === 1 << 13 && mouseButtons(4) === 0],
  ["the full screen keeps square pixels", wholeWidth(1920, 1080, 1) === 1280 && wholeWidth(1280, 720, 1.5) * 1.5 === 1280 && wholeWidth(1280, 720, 1) === 960 && wholeWidth(100, 100, 1) === 320],
];
