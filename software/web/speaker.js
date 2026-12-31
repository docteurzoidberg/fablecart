// Opens the sound output. The worker sends the sound of each frame straight to it, through a port.

/**
 * `label` receives a short description, once per second, and `silent` before the first sound. `measure` adds the delay of the browser itself.
 * Never read outputLatency in a game: Firefox on Linux can wait for its answer for ever, and the page stays still
 * (seen with Firefox 162 and PipeWire, 2026-12-30).
 */
export async function openSpeaker(label, silent, measure = false) {
  const context = new AudioContext({ sampleRate: 48000, latencyHint: "interactive" });
  await context.audioWorklet.addModule(new URL("speaker-worklet.js", import.meta.url));
  const node = new AudioWorkletNode(context, "speaker", { numberOfInputs: 0, outputChannelCount: [2] });
  node.connect(context.destination);
  const { port1, port2 } = new MessageChannel();
  node.port.postMessage(port2, [port2]);

  // Browsers keep the sound off until the player does something.
  const show = (text) => (label.textContent = text);
  const wake = () => context.state === "suspended" && context.resume();
  for (const event of ["keydown", "pointerdown", "pointerup"]) addEventListener(event, wake);
  show(silent);
  let latest = {};
  node.port.onmessage = ({ data }) => {
    const output = measure ? 1000 * (context.outputLatency || context.baseLatency || 0) : undefined;
    latest = { ...data, output, state: context.state };
    show(`Sound delay: ${data.waiting.toFixed(0)} ms in the console${measure ? ` + ${output.toFixed(0)} ms in the browser` : ""}, ${data.gaps} gaps`);
  };
  return { port: port1, latest: () => latest };
}
