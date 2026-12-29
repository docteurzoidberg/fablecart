// First person: the game holds the mouse to look around, and gives it back for its menu.
import {
  WINDOW, button, buttonPressed, captureMouse, clear, color, cursor, drawTo, loadSprites, mouse, planeBitmap, rect, setColor, sprite, text, usePalette, watch,
} from "cart-sdk";
import { blocks, draw, drawCube, height, landscape, project, screenX, screenY } from "voxel";

const LAND = 1, SKY = 110, LAMPS = 8;
/** Degrees for one unit of the mouse, then lines of the screen. */
const TURN = 0.15, LIFT = 0.5;
const radians = (degrees: number) => (degrees * Math.PI) / 180;

let x = 128, y = 128, angle = 0, horizon = 120;
let menu = false;
const lamps = Array.from({ length: LAMPS }, (_, i) => ({ x: 128 + Math.sin(radians(i * 45)) * 40, y: 128 - Math.cos(radians(i * 45)) * 40, lit: false }));

export function init(): void {
  loadSprites("sprites.txt");
  usePalette("day");
  for (let line = 0; line < 240; line++) {
    const step = Math.min(31, line >> 2);
    setColor(SKY + step, ((40 + step * 5) << 16) | ((60 + step * 4) << 8) | (130 + step * 3));
    rect(0, line, 320, 1, SKY + step);
  }
  planeBitmap(LAND);
  landscape(7, 40);
  blocks(8);
  captureMouse(true);
}

function walk(): void {
  const { dx, dy } = mouse();
  angle += dx * TURN;
  horizon = Math.min(220, Math.max(20, horizon - dy * LIFT));
  const ahead = Number(button("up")) - Number(button("down")), aside = Number(button("right")) - Number(button("left"));
  x += Math.sin(radians(angle)) * ahead * 0.5 + Math.cos(radians(angle)) * aside * 0.5;
  y += Math.sin(radians(angle)) * aside * 0.5 - Math.cos(radians(angle)) * ahead * 0.5;
}

/** Lamps turn on when the player clicks on them, in the middle of the screen. */
function showLamps(): void {
  for (const lamp of lamps) {
    const z = height(lamp.x, lamp.y) + 12;
    drawCube(lamp.x, lamp.y, z, lamp.lit ? 5 : 3, lamp.lit ? color("lamp") : 80);
    const aimed = project(lamp.x, lamp.y, z) && Math.hypot(screenX() - 160, screenY() - 120) < 14;
    if (aimed && playing() && buttonPressed("click")) lamp.lit = true;
  }
}

const playing = () => mouse().captured && !menu;

export function update(): void {
  if (buttonPressed("start") || (menu && buttonPressed("click"))) {
    menu = !menu;
    captureMouse(!menu);
  }
  if (playing()) walk();
  drawTo(LAND);
  draw(x, y, height(x, y) + 14, angle, horizon, 200);
  showLamps();

  drawTo(WINDOW);
  clear(0);
  if (playing()) sprite("aim.idle", 160, 120, { origin: "center", priority: WINDOW });
  else text(menu ? "MENU. CLICK, OR ENTER: GO ON" : "PAUSED", menu ? 104 : 148, 100, color("white"));
  cursor("aim.idle", { origin: "center" });
  const lit = lamps.filter((lamp) => lamp.lit).length;
  text(`LAMPS ${lit}/${LAMPS}`, 4, 4, color("yellow"));
  text("MOUSE: LOOK   CLICK: LIGHT A LAMP   ARROWS: WALK   ENTER: MENU", 34, 230, color("white"));
  watch("lamps", lit);
  watch("captured", Number(mouse().captured));
  watch("angle", Math.round(angle));
}
