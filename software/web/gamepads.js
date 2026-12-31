// Who holds what: the keyboard and the gamepads of the browser, as the buttons of the console.
// Each player has 16 bits: left, right, up, down, A, B, START, SELECT, X, Y, L, R, then the buttons of the mouse.

/** Keys with the same place and the same letter on most keyboards, for player 1. */
export const KEYS = {
  ArrowLeft: 0, ArrowRight: 1, ArrowUp: 2, ArrowDown: 3, KeyX: 4, KeyC: 5, Enter: 6, ShiftRight: 7, KeyS: 8, KeyD: 9, KeyE: 10, KeyR: 11,
};
// Standard layout of the browsers, with the four buttons at the places of the console: B down, A right, Y left, X up.
const PAD = { 14: 0, 15: 1, 12: 2, 13: 3, 1: 4, 0: 5, 9: 6, 8: 7, 3: 8, 2: 9, 4: 10, 5: 11, 6: 10, 7: 11 };
const TILT = 0.5;

/** Buttons of one gamepad. The left stick is also the cross. */
export function padButtons(pad) {
  let mask = 0;
  pad.buttons.forEach((button, index) => {
    if (index in PAD && (button.pressed || button.value > TILT)) mask |= 1 << PAD[index];
  });
  const [x = 0, y = 0] = pad.axes;
  if (x < -TILT) mask |= 1;
  if (x > TILT) mask |= 2;
  if (y < -TILT) mask |= 4;
  if (y > TILT) mask |= 8;
  return mask;
}

/**
 * Player of each gamepad, from 0. With enough gamepads for everybody, the first one is for player 1, who also has the
 * keyboard. Otherwise the keyboard is a player too, and the gamepads are for the next ones.
 */
export function padPlayers(count, players) {
  const first = count < players ? 1 : 0;
  return Array.from({ length: Math.min(count, players) }, (_, index) => index + first);
}

/** What a gamepad is, for the names of its buttons: a key of `DEVICES`. Browsers only give a text, each one its own. */
export function padDevice({ id = "", mapping = "" }) {
  const text = id.toLowerCase();
  if (/0ce6|0df2|dualsense/.test(text)) return "playstation5";
  if (/054c|playstation|dualshock/.test(text)) return "playstation";
  if (/057e|nintendo|joy-con/.test(text)) return "nintendo";
  // Without the usual layout, it has the places of the console, and most likely its names. The others follow the Xbox.
  return mapping === "standard" ? "xbox" : "gamepad";
}

/** What each player holds: a gamepad comes before the keyboard. */
export function heldDevices(pads, players) {
  const devices = ["keyboard", "gamepad", "gamepad", "gamepad"];
  padPlayers(pads.length, players).forEach((player, index) => (devices[player] = padDevice(pads[index])));
  return devices;
}

/** Buttons of players 1 and 2, then of players 3 and 4. `keyboard` holds those of the mouse too. */
export function allButtons(keyboard, pads, players) {
  const masks = [keyboard, 0, 0, 0];
  padPlayers(pads.length, players).forEach((player, index) => (masks[player] |= padButtons(pads[index])));
  return [(masks[0] | (masks[1] << 16)) >>> 0, (masks[2] | (masks[3] << 16)) >>> 0];
}

/** One line for the players. `words` are the `controls` of texts.js. */
export function describe(count, players, mouse, words) {
  const colon = words.keys.includes(" :") ? " :" : ":";
  const pads = padPlayers(count, players);
  const keyboard = `${players > 1 ? `${words.player} 1` : words.keyboard}${colon} ${words.keys}`;
  const others = pads.map((player) => `${words.player} ${player + 1}${colon} ${words.gamepad}`);
  const missing = players - Math.max(1, pads.length + (pads[0] === 1 ? 1 : 0));
  return [...(mouse ? [players > 1 ? `${words.player} 1${colon} ${words.moveMouse}` : `${words.mouse}${colon} ${words.click}`] : []), keyboard, ...others, ...(missing > 0 ? [`${words.plug} ${players - missing + 1}`] : [])].join(" · ");
}
