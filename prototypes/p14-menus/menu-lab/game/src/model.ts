/** What the menus show, and what their buttons do. The three layouts only draw it. */
import { playSound } from "cart-sdk";

export interface Game {
  key: string;
  title: string;
  author: string;
  players: number;
  played: string;
  /** Its sources are in the repository of the player: it has the tools. */
  mine?: boolean;
  states?: boolean;
  plastic: Plastic;
}
/** Never yellow, which is the color of what is selected. */
export type Plastic = "red" | "green" | "blue" | "orange" | "purple" | "slate";

export const GAMES: readonly Game[] = [
  { key: "lantern", title: "LANTERN KEEP", author: "CLAUDE", players: 2, played: "TODAY", mine: true, states: true, plastic: "purple" },
  { key: "time", title: "SMALL TIME", author: "AN AGENT", players: 1, played: "YESTERDAY", states: true, plastic: "orange" },
  { key: "strike", title: "VOXEL STRIKE", author: "AN AGENT", players: 1, played: "DEC 28", states: true, plastic: "red" },
  { key: "airship", title: "AIRSHIP", author: "FABLECART", players: 1, played: "DEC 27", plastic: "blue" },
  { key: "flight", title: "VOXEL FLIGHT", author: "FABLECART", players: 1, played: "DEC 27", plastic: "green" },
  { key: "living", title: "LIVING COLORS", author: "FABLECART", players: 1, played: "NEVER", plastic: "purple" },
  { key: "", title: "SOUND ROOM", author: "FABLECART", players: 1, played: "NEVER", plastic: "slate" },
  { key: "rock", title: "ROCK SHOOTER", author: "FABLECART", players: 1, played: "NEVER", plastic: "blue" },
];

export interface State {
  name: string;
  /** Its picture, or nothing when the slot is free. */
  picture: string;
  date: string;
  /** Made by another version of the game: it cannot be loaded. */
  old?: boolean;
}

export interface Item {
  id: string;
  label: string;
}
export type Screen = "main" | "games" | "online" | "options" | "play" | "pause" | "save" | "load" | "ask";

const MAIN: readonly Item[] = [
  { id: "open", label: "OPEN" },
  { id: "online", label: "ONLINE" },
  { id: "options", label: "OPTIONS" },
  { id: "quit", label: "QUIT" },
];
const PAUSE: readonly Item[] = [
  { id: "continue", label: "CONTINUE" },
  { id: "save", label: "SAVE" },
  { id: "load", label: "LOAD" },
  { id: "restart", label: "RESTART" },
  { id: "options", label: "OPTIONS" },
  { id: "report", label: "REPORT" },
  { id: "tools", label: "TOOLS" },
  { id: "home", label: "MAIN MENU" },
];
export interface Option {
  label: string;
  values: readonly string[];
  value: number;
}
export const OPTIONS: Option[] = [
  { label: "FULL SCREEN", values: ["OFF", "ON"], value: 1 },
  { label: "VOLUME", values: ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"], value: 7 },
  { label: "PICTURES SHOWN", values: ["60 A SECOND", "30 A SECOND"], value: 0 },
  { label: "OPEN THE MENU", values: ["START+SELECT", "SELECT 1 SECOND", "ESCAPE ONLY"], value: 0 },
  { label: "START ANIMATION", values: ["OFF", "ON"], value: 1 },
];

export interface Question {
  title: string;
  lines: readonly string[];
  /** The safe answer comes first. */
  answers: readonly { label: string; act: () => void }[];
  color: "red" | "green" | "blue";
  /** One of the answers must be chosen: there is nothing to go back to. */
  forced?: boolean;
}

export const model = {
  screen: "main" as Screen,
  /** What is selected on each screen, kept when the player comes back. */
  focus: {} as Partial<Record<Screen, number>>,
  game: 0,
  /** The shelf shows games and menu on the same screen: true when the menu below is selected. */
  low: false,
  question: undefined as Question | undefined,
  toast: "",
  toastEnd: 0,
  /** Frame of the last change, for the movements. */
  changed: 0,
  now: 0,
  states: [] as State[],
};
const path: Screen[] = [];

export const game = (): Game => GAMES[model.game]!;
/** A menu over a game, and not over the start menu. */
export const inGame = (): boolean => path.includes("play");
export const focus = (screen: Screen = model.screen): number => model.focus[screen] ?? 0;

export function select(index: number, quiet = false): void {
  if (index === focus()) return;
  model.focus[model.screen] = index;
  model.changed = model.now;
  if (!quiet) playSound("move");
}

export function items(): readonly Item[] {
  if (model.screen === "main") return MAIN;
  if (model.screen === "pause") return game().mine ? PAUSE : PAUSE.filter((item) => item.id !== "tools");
  return [];
}

/** How many things can be selected. */
export function count(): number {
  switch (model.screen) {
    case "main": case "pause": return items().length;
    case "games": return GAMES.length;
    case "options": return OPTIONS.length;
    case "save": case "load": return model.states.length;
    case "ask": return model.question!.answers.length;
    default: return 0;
  }
}

function go(screen: Screen, first?: number): void {
  path.push(model.screen);
  model.screen = screen;
  if (first !== undefined) model.focus[screen] = first;
  model.changed = model.now;
}

export function say(message: string): void {
  model.toast = message;
  model.toastEnd = model.now + 110;
}

function ask(question: Question): void {
  model.question = question;
  go("ask", 0);
}

export function back(): void {
  if (model.screen === "main") return;
  playSound("back");
  model.screen = path.pop() ?? "main";
  model.changed = model.now;
}

function home(): void {
  path.length = 0;
  model.screen = "main";
  model.low = false;
  model.changed = model.now;
}

export function start(index: number): void {
  model.game = index;
  const { key, states } = game();
  const picture = (number: number) => (states ? `${key}${number}` : key);
  model.states = [
    { name: "AUTO", picture: picture(1), date: "TODAY 18:22" },
    { name: "1", picture: picture(2), date: "TODAY 17:05" },
    { name: "2", picture: picture(3), date: "DEC 29 21:40" },
    { name: "3", picture: picture(2), date: "DEC 21 10:12", old: true },
    { name: "4", picture: "", date: "" },
  ];
  playSound("accept");
  go("play");
}

export function pause(): void {
  playSound("accept");
  go("pause", 0);
}

export function crash(): void {
  playSound("error");
  ask({
    title: "THE GAME STOPPED",
    lines: ["YOUR PROGRESS IS SAFE.", "", "FOR ITS AUTHOR: TYPEERROR, MAIN.TS LINE 212"],
    color: "red",
    forced: true,
    answers: [
      { label: "RESTART", act: () => { back(); say("RESTARTED"); } },
      { label: "REPORT", act: () => { back(); say("REPORT-1.TXT WRITTEN"); } },
      { label: "MAIN MENU", act: home },
    ],
  });
}

function write(index: number): void {
  const state = model.states[index]!;
  Object.assign(state, { picture: model.states[0]!.picture, date: "TODAY 18:47", old: false });
  playSound("done");
  back();
  say(`SAVED IN ${state.name}`);
}

/** Button A, or a click. */
export function accept(): void {
  const index = focus();
  switch (model.screen) {
    case "main": case "pause": return choose(items()[index]!.id);
    case "games": return start(index);
    case "save": {
      const state = model.states[index]!;
      if (index === 0) return refuse("AUTO IS WRITTEN WHEN YOU LEAVE");
      if (!state.picture) return write(index);
      playSound("accept");
      return ask({
        title: `REPLACE STATE ${state.name}?`,
        lines: [`IT WAS SAVED ${state.date}.`],
        color: "red",
        answers: [{ label: "KEEP IT", act: back }, { label: "REPLACE", act: () => { back(); write(index); } }],
      });
    }
    case "load": {
      const state = model.states[index]!;
      if (!state.picture) return refuse("NOTHING IS SAVED HERE");
      if (state.old) return refuse("MADE BY AN OLDER VERSION OF THE GAME");
      playSound("done");
      path.length = 0;
      path.push("main");
      model.screen = "play";
      return say(state.name === "AUTO" ? "LAST GAME LOADED" : `STATE ${state.name} LOADED`);
    }
    case "options": return change(1);
    case "ask": return model.question!.answers[index]!.act();
  }
}

function refuse(message: string): void {
  playSound("error");
  say(message);
}

/** Left and right on an option. */
export function change(by: number): void {
  const option = OPTIONS[focus()]!;
  option.value = (option.value + by + option.values.length) % option.values.length;
  playSound("move");
}

function choose(id: string): void {
  if (id === "tools") return refuse("THE TOOLS COME IN A SECOND PHASE");
  playSound(id === "continue" ? "back" : "accept");
  switch (id) {
    case "open": return go("games");
    case "online": return go("online");
    case "options": return go("options", 0);
    case "quit": return say("HERE, THE WINDOW CLOSES");
    case "continue": model.screen = path.pop() ?? "main"; return;
    case "save": return go("save", Math.max(1, model.states.findIndex((state) => !state.picture)));
    case "load": return go("load", 0);
    case "restart": return ask({
      title: "RESTART THE GAME?",
      lines: ["WHAT YOU PLAYED SINCE THE LAST SAVE IS LOST."],
      color: "red",
      answers: [{ label: "GO BACK", act: back }, { label: "RESTART", act: () => { back(); back(); say("RESTARTED"); } }],
    });
    case "report": return ask({
      title: "REPORT A PROBLEM",
      lines: ["YOUR GAME IS WRITTEN IN REPORT-1.TXT.", "GIVE IT TO THE AUTHOR, OR TO YOUR AGENT:", "THE CONSOLE PLAYS IT AGAIN, AND SHOWS THE PROBLEM."],
      color: "blue",
      answers: [{ label: "OK", act: back }],
    });
    case "home": return home();
  }
}
