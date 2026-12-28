// Plays the blocks of sound sent by the worker.
// Frames follow the screen, sound follows its own clock: a short queue absorbs the
// difference, and the speed is changed by at most 0.5% to keep the queue at its length.

const BLOCK = 800;
const QUEUE = 16 * BLOCK;
const MOST_WAITING = 6 * BLOCK;
/** A longer pause means that the game stopped, not that it was late. */
const PAUSE = 12000;

class Speaker extends AudioWorkletProcessor {
  queue = new Float32Array(QUEUE * 2);
  written = 0;
  read = 0;
  target = 2 * BLOCK;
  average = this.target;
  playing = false;
  silence = PAUSE; // nothing was late before the first block
  gaps = 0;
  peak = 0;
  untilReport = sampleRate;
  last = [0, 0];

  constructor() {
    super();
    this.port.onmessage = ({ data: port }) => (port.onmessage = ({ data }) => this.receive(data));
  }

  receive(block) {
    for (let i = 0; i < block.length; i++) this.queue[(this.written * 2 + i) % this.queue.length] = block[i] / 32768;
    this.written += block.length / 2;
    if (this.written - this.read > this.target + 4 * BLOCK) this.read = this.written - this.target;
  }

  process(_, [[left, right]]) {
    const waiting = this.written - this.read;
    if (!this.playing && waiting >= this.target) {
      // Late frames made a hole: wait a little longer from now on.
      if (this.silence > 0 && this.silence < PAUSE) {
        this.gaps++;
        this.target = Math.min(this.target + BLOCK / 2, MOST_WAITING);
      }
      this.playing = true;
      this.average = waiting;
    }
    this.average += (waiting - this.average) * 0.005;
    const drift = (this.average - this.target) / sampleRate;
    const speed = 1 + Math.max(-0.005, Math.min(0.005, drift));
    for (let i = 0; i < left.length; i++) {
      if (this.playing && this.written - this.read < 2) {
        this.playing = false;
        this.silence = 0;
      }
      if (this.playing) {
        const index = Math.floor(this.read);
        const part = this.read - index;
        for (const side of [0, 1]) {
          const a = this.queue[(index * 2 + side) % this.queue.length];
          const b = this.queue[(index * 2 + 2 + side) % this.queue.length];
          this.last[side] = a + (b - a) * part;
        }
        this.read += speed;
      } else {
        // Fades instead of stopping short, which would click.
        this.last[0] *= 0.99;
        this.last[1] *= 0.99;
        this.silence++;
      }
      left[i] = this.last[0];
      if (right) right[i] = this.last[1];
      this.peak = Math.max(this.peak, Math.abs(this.last[0]));
    }
    this.untilReport -= left.length;
    if (this.untilReport <= 0) {
      this.untilReport = sampleRate;
      this.port.postMessage({ waiting: (this.average / sampleRate) * 1000, gaps: this.gaps, peak: this.peak });
    }
    return true;
  }
}

registerProcessor("speaker", Speaker);
