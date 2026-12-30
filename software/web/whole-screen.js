// Not named after the feature: ad blockers refuse any script called "fullscreen", and the page would not start (2026-12-29).
// The button that shows the picture on the whole screen. Escape leaves it: browsers do that by themselves.

const WIDTH = 320, HEIGHT = 240;

/** Width of the picture on the page: a whole number of real pixels for each one of the console, so that all are square. */
export function wholeWidth(width, height, ratio) {
  return (Math.max(1, Math.floor(Math.min((width * ratio) / WIDTH, (height * ratio) / HEIGHT))) * WIDTH) / ratio;
}

/** `frame` holds the picture and what is written over it. */
export function openFullscreen(button, frame, canvas) {
  // Phones of Apple only allow it for videos.
  if (!document.fullscreenEnabled) return;
  button.hidden = false;
  button.addEventListener("click", () => {
    // Otherwise, the space bar would press it again during the game.
    button.blur();
    frame.requestFullscreen().catch(() => {});
  });
  const fit = () => {
    const full = document.fullscreenElement === frame;
    canvas.style.width = full ? `${wholeWidth(innerWidth, innerHeight, devicePixelRatio)}px` : "";
  };
  document.addEventListener("fullscreenchange", fit);
  addEventListener("resize", fit);
}
