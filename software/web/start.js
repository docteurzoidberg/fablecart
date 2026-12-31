// Runs before everything else, even when a file of the page is refused: the message for the player, and the signal for the page that shows this one.
// Not a module: a module that cannot be loaded says nothing.
//
// A page of the same site that opens this one in a frame receives { from: "fablecart", state: "started" } after the first picture of the game, then
// { from: "fablecart", state: "stopped", message } if it ends by a mistake: once, and nothing afterwards.
(() => {
  const LONGEST = 500;
  const query = new URLSearchParams(location.search);
  const status = document.querySelector("#status");
  let last = "";

  const tell = (state, more = {}) => {
    if (parent === window || last === "stopped" || last === state) return false;
    try {
      // A page of another site has no origin to compare: the browser throws, and this one says everything itself.
      if (parent.location.origin !== location.origin) return false;
    } catch {
      return false;
    }
    parent.postMessage({ from: "fablecart", state, ...more }, location.origin);
    last = state;
    return true;
  };
  const stopped = (message) => {
    // With the look of a site, the message is only written when nobody else can show it.
    if (tell("stopped", { message: message.slice(0, LONGEST) })) status.classList.add("told");
  };
  const failed = () => {
    status.textContent = query.get("lang") === "fr"
      ? "Un fichier de cette page n'a pas pu être chargé. Recharge la page, ou coupe ton bloqueur de publicités pour ce site."
      : "A file of this page could not be loaded. Reload the page, or turn off your ad blocker for this site.";
    status.className = "error";
    stopped(status.textContent);
  };

  document.documentElement.classList.toggle("site", query.get("view") === "site");
  // The errors of files do not go up to the window: they are caught on their way down. Without this, a file refused by an ad blocker leaves the
  // page on "loading" for ever.
  addEventListener("error", (event) => event.target instanceof HTMLScriptElement && failed(), true);
  window.fablecart = { started: () => tell("started"), stopped, failed };
})();
