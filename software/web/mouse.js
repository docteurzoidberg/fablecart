// The mouse on the page: its place in pixels of the console, its buttons, and its capture for the games that ask for it.
// A finger is not a mouse: it does nothing here yet.

const WIDTH = 320, HEIGHT = 240;
// Buttons of player 1, after the 12 of the gamepad.
const CLICK = 1 << 12, RIGHT_CLICK = 1 << 13;

/** The pixel of the console under a point of the page. Outside of the picture, the nearest one. */
export function toPixel(x, y, { left, top, width, height }) {
  const inside = (value, size) => Math.min(size - 1, Math.max(0, Math.floor(value)));
  return [inside(((x - left) * WIDTH) / width, WIDTH), inside(((y - top) * HEIGHT) / height, HEIGHT)];
}

/** `buttons` of a browser event, as buttons of the console. */
export const mouseButtons = (buttons) => (buttons & 1 ? CLICK : 0) | (buttons & 2 ? RIGHT_CLICK : 0);

/**
 * `onMove` receives { x, y, dx, dy, held }, `onButtons` a mask, `onWaiting` true while the game asks for the mouse and
 * needs a click of the player to get it: a rule of the browsers. `onLost` is called when the player or the system takes back a mouse
 * that the game holds, before the game knows it.
 */
export function openMouse(canvas, { onMove, onButtons, onWaiting, onLost }) {
  const state = { x: -1, y: -1, held: false };
  let wanted = false;
  // The button went down on the picture, or on a picture that was only waiting for a click.
  let pressed = false, ignored = false;
  const supported = typeof canvas.requestPointerLock === "function";

  const move = (dx = 0, dy = 0) => onMove({ ...state, dx, dy });
  const request = async () => {
    try {
      // Without the acceleration of the system, the same gesture always gives the same turn.
      await canvas.requestPointerLock({ unadjustedMovement: true });
    } catch (error) {
      // Any other refusal is normal without a recent click: the next one tries again.
      if (error.name === "NotSupportedError") await Promise.resolve(canvas.requestPointerLock()).catch(() => {});
    }
  };
  const follow = (event) => {
    if (event.pointerType === "touch") return;
    if (state.held) {
      if (event.movementX || event.movementY) move(event.movementX, event.movementY);
    } else if (state.x >= 0 || event.target === canvas) {
      const [x, y] = toPixel(event.clientX, event.clientY, canvas.getBoundingClientRect());
      if (x !== state.x || y !== state.y) {
        Object.assign(state, { x, y });
        move();
      }
    }
    if (event.buttons === 0) pressed = ignored = false;
    onButtons(pressed && !ignored ? mouseButtons(event.buttons) : 0);
  };

  canvas.style.cursor = "none";
  canvas.addEventListener("contextmenu", (event) => event.preventDefault());
  canvas.addEventListener("pointerdown", (event) => {
    if (event.pointerType === "touch") return;
    pressed = true;
    if (wanted && !state.held && supported) {
      ignored = true;
      request();
    } else if (!state.held) {
      // A movement that begins on the picture goes on outside of it, and of the window.
      canvas.setPointerCapture(event.pointerId);
    }
  });
  for (const type of ["pointerdown", "pointermove", "pointerup", "pointercancel"]) addEventListener(type, follow);
  addEventListener("blur", () => {
    pressed = false;
    onButtons(0);
  });
  document.addEventListener("pointerlockchange", () => {
    const held = document.pointerLockElement === canvas;
    if (state.held && !held && wanted) onLost();
    state.held = held;
    move();
    onWaiting(wanted && !state.held);
  });

  return {
    /** The game asks for the mouse, or gives it back. */
    want(on) {
      wanted = on;
      if (on && !state.held && supported) request();
      if (!on && state.held) document.exitPointerLock();
      onWaiting(wanted && !state.held);
    },
    /** After a pause, during a click or a key of the player: holds the mouse again if the game wants it. Browsers can refuse. */
    async takeBack() {
      if (wanted && !state.held && supported) await request();
    },
  };
}
