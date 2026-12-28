// The P2 shooter, written in TypeScript.
import { WINDOW, button, buttonPressed, clear, drawTo, frame, loadSounds, log, playMusic, playSound, random, rect, sprite, stopMusic, text } from "cart-sdk";
import { BLACK, ROCK, SHIP, WHITE, loadArt } from "./art.ts";

interface Point {
  x: number;
  y: number;
}

interface Rock extends Point {
  speed: number;
  phase: number;
}

interface Star extends Point {
  speed: number;
}

class Game {
  x = 152;
  velocity = 0;
  shots: Point[] = [];
  rocks: Rock[] = [];
  stars: Star[] = Array.from({ length: 80 }, () => ({
    x: random(320),
    y: random(240),
    speed: 0.3 + random(100) / 60,
  }));
  score = 0;
  lives = 3;
  invincible = 0;

  update(): void {
    const push = Number(button("right")) - Number(button("left"));
    this.velocity = (this.velocity + push * 0.4) * 0.9;
    this.x = Math.min(304, Math.max(0, this.x + this.velocity));
    if (buttonPressed("a")) {
      this.shots.push({ x: this.x + 7, y: 208 });
      playSound("shoot", { pan: this.pan(this.x) });
    }
    for (const shot of this.shots) shot.y -= 4.5;
    this.shots = this.shots.filter((shot) => shot.y > -6);
    if (frame() % 24 === 0) {
      this.rocks.push({ x: 20 + random(270), y: -16, speed: 0.8 + random(100) / 80, phase: random(628) / 100 });
    }
    for (const star of this.stars) star.y = (star.y + star.speed) % 240;
    this.invincible = Math.max(0, this.invincible - 1);
    this.rocks = this.rocks.filter((rock) => this.updateRock(rock));
  }

  /** Returns false when the rock leaves the game. */
  updateRock(rock: Rock): boolean {
    rock.y += rock.speed;
    rock.phase += 0.05;
    rock.x += Math.sin(rock.phase) * 0.8;
    const center: Point = { x: rock.x + 8, y: rock.y + 8 };
    const hit = this.shots.findIndex((shot) => distance(shot, center) < 9);
    if (hit >= 0) {
      this.shots.splice(hit, 1);
      this.score += 10;
      playSound("explosion", { pan: this.pan(rock.x) });
      return false;
    }
    if (distance({ x: this.x + 8, y: 216 }, center) < 13) {
      if (this.invincible === 0) {
        this.lives--;
        this.invincible = 60;
        playSound("hurt");
        if (this.lives === 0) stopMusic();
        log(`ship hit at frame ${frame()}, ${this.lives} lives left`);
      }
      return false;
    }
    return rock.y < 240;
  }

  /** Sounds come from where things are. */
  pan(x: number): number {
    return (x - 152) / 2.5;
  }

  draw(): void {
    clear(BLACK);
    for (const star of this.stars) rect(star.x, star.y, 1, 1, star.speed > 1.2 ? WHITE : 6);
    for (const rock of this.rocks) sprite(ROCK, rock.x, rock.y, { flipX: (rock.phase & 1) !== 0, flipY: (rock.phase & 2) !== 0 });
    for (const shot of this.shots) rect(shot.x, shot.y, 2, 6, 4);
    if (this.invincible % 8 < 4) sprite(SHIP, this.x, 208);
    drawTo(WINDOW);
    clear(0);
    text(`SCORE ${String(this.score).padStart(5, "0")}`, 4, 4, WHITE);
    text(`LIVES ${this.lives}`, 288, 4, WHITE);
    if (this.lives === 0) text("GAME OVER - PRESS START", 114, 116, 3);
  }
}

function distance(a: Point, b: Point): number {
  return Math.hypot(a.x - b.x, a.y - b.y);
}

let game: Game;

export function init(): void {
  loadArt();
  game = new Game();
  loadSounds("sounds.txt");
  playMusic("theme");
  log("shooter ready");
}

export function update(): void {
  if (game.lives > 0) game.update();
  else if (buttonPressed("start")) {
    game = new Game();
    playMusic("theme");
  }
  game.draw();
}
