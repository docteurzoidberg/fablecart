// Records the buttons of the player as an input script, and sends it to the server of `fablecart play`:
// an agent can then replay the very same game, and see what the player saw.
const NAMES = ["left", "right", "up", "down", "a", "b", "start", "select", "x", "y", "l", "r", "click", "rightclick"];
const EVERY_MS = 1000;

/** `right+2:a` for a mask of two players, 16 bits each. `first` is the player of the low bits. */
const names = (mask, first) =>
  [0, 1].flatMap((player) => NAMES.filter((_, bit) => mask & (1 << (bit + player * 16))).map((name) => (first + player > 1 ? `${first + player}:${name}` : name)));

export function openRecorder() {
  const page = crypto.randomUUID();
  const rules = [];
  let from = 0, held = [0, 0], place = "-1,-1", refusedFrom = -1, last = 0, sent = "", reason = "", save = "", language = "", seed = "", devices = Array(4).fill("gamepad");
  // What the player holds is not a game yet.
  let played = false;

  const holding = () => held[0] !== 0 || held[1] !== 0;
  const close = () => (holding() ? [`${from}-${last} ${[...names(held[0], 1), ...names(held[1], 3)].join("+")}`] : []);
  const closeRefusal = () => (refusedFrom < 0 ? [] : [`${refusedFrom}-${last} uncaptured`]);
  // The server writes the beginning of the first line, which ends with the number of frames.
  const script = () => `${last + 1}\n${reason}${save}${language}${seed}${[...rules, ...close(), ...closeRefusal()].join("\n")}\n`;
  const send = () => {
    // A page where nobody plays is not worth a file.
    if (!played && !holding()) return;
    const text = script();
    if (text === sent) return;
    sent = text;
    // Unlike fetch, a beacon also leaves when the page is closed.
    // It refuses more than 64 KB, which a long game or a large save can reach.
    if (!navigator.sendBeacon(`/played?page=${page}`, text)) fetch(`/played?page=${page}`, { method: "POST", body: text }).catch(() => {});
  };
  const rule = (...lines) => {
    rules.push(...lines);
    played ||= lines.length > 0;
  };
  setInterval(send, EVERY_MS);
  addEventListener("pagehide", send);

  return {
    /** The game starts with this save, in base 64. */
    found(text) {
      save = `save ${text}\n`;
    },
    /** The game was given this language. */
    speaks(name) {
      language = name ? `language ${name}\n` : "";
    },
    /** The random numbers of the game start there. */
    starts(number) {
      seed = `seed ${number}\n`;
    },
    /** The game is about to play this frame, with these buttons, on these devices. `wanted` is true when it asks to hold the mouse. */
    hold(frame, buttons, mouse, wanted, onDevices) {
      onDevices.forEach((device, player) => {
        if (device !== devices[player]) rules.push(`${frame} device ${player === 0 ? "" : `${player + 1}:`}${device}`);
      });
      devices = onDevices;
      const refused = wanted && !mouse.held;
      if (!refused) rule(...closeRefusal());
      if (refused !== refusedFrom >= 0) refusedFrom = refused ? frame : -1;
      if (wanted && mouse.held) {
        if (mouse.dx || mouse.dy) rule(`${frame} move ${mouse.dx},${mouse.dy}`);
      } else if (`${mouse.x},${mouse.y}` !== place) {
        place = `${mouse.x},${mouse.y}`;
        rule(`${frame} mouse ${place}`);
      }
      if (buttons[0] !== held[0] || buttons[1] !== held[1]) {
        last = Math.max(from, frame - 1);
        rule(...close());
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
