// Records the buttons of the player as an input script, and sends it to the server of `console play`:
// an agent can then replay the very same game, and see what the player saw.
const NAMES = ["left", "right", "up", "down", "a", "b", "start", "select"];
const EVERY_MS = 1000;

export function openRecorder() {
  const page = crypto.randomUUID();
  const rules = [];
  let from = 0, held = 0, last = 0, sent = "", reason = "";

  const close = () => {
    if (!held) return [];
    const names = NAMES.filter((_, bit) => held & (1 << bit)).join("+");
    return [`${from}-${last} ${names}`];
  };
  // The server writes the beginning of the first line, which ends with the number of frames.
  const script = () => `${last + 1}\n${reason}${[...rules, ...close()].join("\n")}\n`;
  const send = () => {
    // A page where nobody plays is not worth a file.
    if (rules.length === 0 && !held) return;
    const text = script();
    if (text === sent) return;
    sent = text;
    // Unlike fetch, a beacon also leaves when the page is closed.
    navigator.sendBeacon(`/played?page=${page}`, text);
  };
  setInterval(send, EVERY_MS);
  addEventListener("pagehide", send);

  return {
    /** The game is about to play this frame, with these buttons. */
    hold(frame, buttons) {
      if (buttons !== held) {
        last = Math.max(from, frame - 1);
        rules.push(...close());
        [from, held] = [frame, buttons];
      }
      last = frame;
    },
    stop(message) {
      reason = `# The game stopped: ${message.split("\n")[0].replace(/[^ -~]/g, "?")}\n`;
      send();
    },
  };
}
