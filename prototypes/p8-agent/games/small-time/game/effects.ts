// Bullets, explosions, smoke, marks on the ground, and floating texts.
import { playSound, random, text } from "cart-sdk";
import { BULLET, FIRE, SKID, SMOKE, SPARK, SPLASH, person } from "./art.ts";
import { hurtCar } from "./cars.ts";
import { kindAt, HOUSE } from "./city.ts";
import { alarm, hurtPerson, hurtPlayer } from "./people.ts";
import { cars, game, people, player, WRECK } from "./state.ts";
import { cos, dist, heading, sin } from "./util.ts";
import { screenX, screenY, show, view } from "./view.ts";

interface Particle {
  kind: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
  angle: number;
  life: number;
  total: number;
  size: number;
  gone: boolean;
}
const BODY = 100;
const particles: Particle[] = [];
const marks: Particle[] = [];

interface Bullet {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  mine: boolean;
}
const bullets: Bullet[] = [];

interface Popup {
  message: string;
  x: number;
  y: number;
  life: number;
  color: number;
}
const popups: Popup[] = [];

export function clearEffects(): void {
  particles.length = 0;
  marks.length = 0;
  bullets.length = 0;
  popups.length = 0;
}

function add(kind: number, x: number, y: number, vx: number, vy: number, life: number, size: number, angle = 0): void {
  if (particles.length > 120) return;
  particles.push({ kind, x, y, vx, vy, angle, life, total: life, size, gone: false });
}
export function smoke(x: number, y: number, dark = false): void {
  add(dark ? SMOKE + 1 : SMOKE, x, y, random(7) / 20 - 0.15, -0.3 - random(5) / 20, 40, 0.5);
}
export function flame(x: number, y: number): void {
  add(FIRE + random(2), x + random(9) - 4, y + random(9) - 4, random(5) / 10 - 0.2, -0.4, 16, 0.5);
}
export function sparks(x: number, y: number): void {
  for (let k = 0; k < 5; k++) add(SPARK, x, y, random(31) / 10 - 1.5, random(31) / 10 - 1.5, 12, 1);
}
export function splash(x: number, y: number): void {
  add(SPLASH, x, y, 0, 0, 30, 1);
  add(SPLASH, x, y, 0, 0, 50, 0.5);
}
export function skid(x: number, y: number, angle: number): void {
  if (marks.length > 90) marks.shift();
  marks.push({ kind: SKID, x, y, vx: 0, vy: 0, angle, life: 400, total: 400, size: 1, gone: false });
}
export function body(x: number, y: number, look: number, angle: number): void {
  if (marks.length > 90) marks.shift();
  marks.push({ kind: BODY + look, x, y, vx: 0, vy: 0, angle, life: 900, total: 900, size: 1, gone: false });
}
export function popup(message: string, x: number, y: number, color = 13): void {
  if (popups.length > 6) popups.shift();
  popups.push({ message, x, y, life: 60, color });
}

export function shoot(x: number, y: number, angle: number, mine: boolean): void {
  if (bullets.length > 40) return;
  bullets.push({ x: x + sin(angle) * 8, y: y - cos(angle) * 8, vx: sin(angle) * 6, vy: -cos(angle) * 6, life: 30, mine });
  playSound("shot", { volume: mine ? 100 : 70, pan: (x - view.x) / 3 });
}

export function explode(x: number, y: number): void {
  for (let k = 0; k < 9; k++) {
    const a = k * 40 + random(30);
    const v = 0.4 + random(12) / 10;
    add(FIRE + (k % 3), x, y, sin(a) * v, cos(a) * v, 24 + random(16), 1.1);
  }
  add(FIRE, x, y, 0, 0, 20, 2.6);
  for (let k = 0; k < 5; k++) add(SMOKE + 1, x, y, random(11) / 10 - 0.5, -random(10) / 10, 70, 1.3);
  view.shake = 14;
  playSound("boom");
  alarm(x, y, 170);
  for (const p of people) if (dist(p.x, p.y, x, y) < 44) hurtPerson(p, 5, true, heading(p.x - x, p.y - y));
  for (const car of cars) {
    const d = dist(car.x, car.y, x, y);
    if (d > 0 && d < 50 && car.role !== WRECK) hurtCar(car, 70 - d, true);
  }
  if (!player.car && dist(player.x, player.y, x, y) < 40) hurtPlayer(4);
}

function moveBullets(): void {
  let kept = 0;
  for (const b of bullets) {
    let alive = --b.life > 0;
    for (let half = 0; half < 2 && alive; half++) {
      b.x += b.vx / 2;
      b.y += b.vy / 2;
      if (kindAt(b.x, b.y) === HOUSE) {
        sparks(b.x, b.y);
        alive = false;
      }
      for (const car of cars) {
        if (!alive || (b.mine && car === player.car)) continue;
        const dx = b.x - car.x;
        const dy = b.y - car.y;
        if (dx * dx + dy * dy > 120) continue;
        // The bullets of the police and of the gangs only hit the car of the player.
        if (!b.mine && car !== player.car) continue;
        sparks(b.x, b.y);
        hurtCar(car, b.mine ? 22 : 7, b.mine);
        playSound("ping");
        alive = false;
      }
      if (alive && b.mine) {
        for (const p of people) {
          if (alive && !p.gone && Math.abs(p.x - b.x) < 7 && Math.abs(p.y - b.y) < 7) {
            hurtPerson(p, 2, true, heading(b.vx, b.vy));
            alive = false;
          }
        }
      } else if (alive && !player.car && Math.abs(player.x - b.x) < 5 && Math.abs(player.y - b.y) < 5) {
        hurtPlayer(1);
        alive = false;
      }
    }
    if (alive) bullets[kept++] = b;
  }
  bullets.length = kept;
}

export function updateEffects(): void {
  moveBullets();
  for (const list of [particles, marks]) {
    let kept = 0;
    for (const p of list) {
      p.x += p.vx;
      p.y += p.vy;
      if (--p.life > 0) list[kept++] = p;
    }
    list.length = kept;
  }
  let kept = 0;
  for (const p of popups) if (--p.life > 0) popups[kept++] = p;
  popups.length = kept;
}

export function drawMarks(): void {
  for (const m of marks) {
    if (m.kind === SKID) show(SKID, 9, 3, m.x, m.y, m.angle);
    else show(person(m.kind - BODY, 5), 14, 13, m.x, m.y, m.angle);
  }
}
const SIZES: Record<number, [number, number]> = {
  [FIRE]: [20, 20], [FIRE + 1]: [22, 22], [FIRE + 2]: [24, 24], [SMOKE]: [14, 14], [SMOKE + 1]: [14, 14],
  [SPARK]: [2, 2], [SPLASH]: [24, 24],
};
export function drawEffects(): void {
  for (const b of bullets) show(BULLET, 3, 4, b.x, b.y, heading(b.vx, b.vy));
  for (const p of particles) {
    const [w, h] = SIZES[p.kind] as [number, number];
    const age = 1 - p.life / p.total;
    const zoom = p.kind === SPARK ? 1 : p.size * (0.5 + age * 0.9);
    show(p.kind, w, h, p.x, p.y, 0, zoom);
  }
}
/** Amounts that float above the ground: drawn with the score. */
export function drawPopups(): void {
  for (const p of popups) {
    const x = Math.round(screenX(p.x) - p.message.length * 2);
    const y = Math.round(screenY(p.y) - 14 - (60 - p.life) / 3);
    text(p.message, x + 1, y + 1, 1);
    text(p.message, x, y, p.life > 15 || game.tick % 4 < 2 ? p.color : 1);
  }
}
