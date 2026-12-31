// What the page says to a player, in the language of ?lang=. The messages for the author of a game stay in English.
const TEXTS = {
  en: {
    controls: { keys: "arrows, X: A, C: B, S: X, D: Y, E: L, R: R, Enter: START, right Shift: SELECT", keyboard: "Keyboard", mouse: "Mouse", player: "Player", gamepad: "gamepad", click: "move and click", moveMouse: "move the mouse and click", plug: "plug a gamepad and press one of its buttons for player" },
    mouse: "Click to play with the mouse. Escape gives it back.",
    pause: "Pause",
    fullscreen: "Full screen",
    paused: "PAUSED",
    resume: "Click or press a key to go on",
    silent: "Press a key or click to hear the sound",
  },
  fr: {
    controls: { keys: "flèches, X : A, C : B, S : X, D : Y, E : L, R : R, Entrée : START, Maj droite : SELECT", keyboard: "Clavier", mouse: "Souris", player: "Joueur", gamepad: "manette", click: "bouger et cliquer", moveMouse: "bouger la souris et cliquer", plug: "branche une manette et appuie sur un de ses boutons pour le joueur" },
    mouse: "Clique pour jouer à la souris. Échap la rend.",
    pause: "Pause",
    fullscreen: "Plein écran",
    paused: "PAUSE",
    resume: "Clique ou appuie sur une touche pour continuer",
    silent: "Appuie sur une touche ou clique pour entendre le son",
  },
};

/** An unknown language is English. */
export const textsOf = (language) => (Object.hasOwn(TEXTS, language) ? TEXTS[language] : TEXTS.en);
