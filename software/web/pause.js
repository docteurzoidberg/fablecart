// The pause of the player, the same for every game: the worker stops between two frames, and the game never knows it.
// It begins when the page loses the keyboard, with Escape, with START and SELECT held for a second, with the button of the page, when the mouse or
// the whole screen is taken back, or when the page around this one asks for it. A key, a click or a button of a gamepad ends it.

const HELD_MS = 1000;
const START_SELECT = (1 << 6) | (1 << 7);
/** Keys of the system: Alt and Tab, for example, only change the window. */
const NOT_FOR_US = /^(Alt|Control|Meta|OS|Tab|CapsLock|NumLock|ScrollLock|PrintScreen|Audio|Volume|Media)/;

/** True when one of the players holds START and SELECT. Each number has the buttons of two players. */
export const asksForPause = (buttons) => buttons.some((mask) => [mask & 0xffff, mask >>> 16].some((player) => (player & START_SELECT) === START_SELECT));

/**
 * `onStop` stops the game and `onResume` starts it again. `said` is read aloud by the programs that help blind players. `beforeResume` can take time, to hold the mouse again: the game waits for it.
 */
export function openPause({ panel, said, button, fullscreen, onStop, beforeResume, onResume }) {
  let ready = false, on = false, closed = false;
  // Asked while the game was loading: it stops on its first picture.
  let wanted;
  let reason, resuming, since;

  const show = () => {
    panel.hidden = !on;
    said.textContent = on ? [...panel.children].map((part) => part.textContent).join(". ") : "";
    document.documentElement.classList.toggle("paused", on);
  };
  const stop = (why) => {
    if (closed) return;
    if (!ready) return void (wanted = why);
    // Asked again before the end of the pause: it goes on.
    resuming = undefined;
    reason = why;
    if (on) return;
    on = true;
    since = undefined;
    onStop();
    show();
  };
  const resume = async () => {
    if (!on || resuming) return;
    const mine = (resuming = {});
    await beforeResume();
    // The listeners of the same key or click have all seen it, and know that it is not for the game.
    await new Promise((resolve) => setTimeout(resolve));
    if (resuming !== mine) return;
    resuming = undefined;
    on = false;
    onResume();
    show();
  };

  addEventListener("blur", () => stop("focus"));
  addEventListener("focus", () => wanted === "focus" && (wanted = undefined));
  document.addEventListener("visibilitychange", () => document.hidden && stop("focus"));
  document.addEventListener("fullscreenchange", () => !document.fullscreenElement && stop("player"));
  addEventListener("keydown", (event) => {
    if (event.repeat || event.ctrlKey || event.altKey || event.metaKey || NOT_FOR_US.test(event.code)) return;
    if (on) resume();
    else if (event.code === "Escape") stop("player");
  });
  // The click that ends the pause goes no further. The buttons of the page have their own action.
  addEventListener("pointerdown", (event) => {
    if (!on || event.target.closest?.("button")) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    // A click whose default action is refused does not give the keyboard to the page.
    window.focus();
    resume();
  }, true);
  button.addEventListener("click", () => {
    // Otherwise, the space bar would press it again during the game.
    button.blur();
    if (on) resume();
    else stop("player");
  });
  fullscreen.addEventListener("click", resume);
  // The page around this one, when it is of the same site.
  addEventListener("message", ({ source, origin, data }) => {
    if (parent !== window && source === parent && origin === location.origin && data?.from === "fablecart-site" && data.action === "pause") stop("player");
  });

  return {
    get on() {
      return on;
    },
    /** The first picture of the game is there. */
    start() {
      ready = true;
      button.hidden = false;
      if (wanted) stop(wanted);
    },
    stop,
    /** A new button, during the pause. Some browsers give the gamepad to a window that is not the one in front. */
    press() {
      if (reason !== "focus" || document.hasFocus()) resume();
    },
    /** Before each picture: the buttons that the game sees. */
    watch(buttons) {
      if (on || !asksForPause(buttons)) return void (since = undefined);
      since ??= performance.now();
      if (performance.now() - since >= HELD_MS) stop("player");
    },
    /** The game has ended: nothing to stop any more. */
    close() {
      closed = true;
      on = false;
      button.hidden = true;
      show();
    },
  };
}
