// How many frames to compute before the next picture of the screen.
//
// The console has 60 frames a second, a screen may have 59.9 of them, or 144. With a clock alone, a screen close to 60 sometimes
// gets no new frame, then two. When the screen is that close, one frame follows each of its pictures: the speed changes by less
// than half a percent, and the sound follows (see speaker-worklet.js).

export const FRAME = 1000 / 60;
/** Farther from 60 than this part, the clock decides. */
const CLOSE = 0.005;
const PICTURES_TO_LEARN = 60;
/** After a longer stop, the game does not catch up. */
const MOST = 4;

export class Pace {
  followsScreen = false;
  /** Time that no frame has used yet, in milliseconds. */
  #late = 0;
  #pictures = 0;
  #time = 0;
  #frames = 0;

  /** `elapsed` is the time since the last picture of the screen, in milliseconds. */
  frames(elapsed) {
    const nearest = Math.round(elapsed / FRAME);
    if (nearest >= 1 && nearest <= MOST) {
      this.#pictures++;
      this.#time += elapsed;
      this.#frames += nearest;
      if (this.#pictures === PICTURES_TO_LEARN) {
        const follows = Math.abs(this.#time / (this.#frames * FRAME) - 1) < CLOSE;
        if (follows && !this.followsScreen) this.#late = 0;
        this.followsScreen = follows;
        this.#learnAgain();
      }
      if (this.followsScreen) return nearest;
    } else if (nearest < 1) {
      // A faster screen: 144 pictures a second, for example.
      this.followsScreen = false;
      this.#learnAgain();
    }
    this.#late += elapsed;
    const ready = Math.floor(this.#late / FRAME);
    if (ready > MOST) {
      this.#late = 0;
      return MOST;
    }
    this.#late -= ready * FRAME;
    return ready;
  }

  #learnAgain() {
    this.#pictures = this.#time = this.#frames = 0;
  }
}
