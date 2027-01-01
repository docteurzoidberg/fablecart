// How far functions call themselves before the engine stops them: the same number in every host, or a game would only work in some of them.
let most = 0;

function plain(n: number): number {
  most = n;
  return plain(n + 1) * 3 + n;
}

function mapped(n: number): number {
  most = n;
  return [n].map((value) => mapped(value + 1))[0];
}

function replaced(n: number): string {
  most = n;
  return "a".replace(/a/, () => replaced(n + 1));
}

export function init() {}

export function update() {
  const reached = [plain, mapped, replaced].map((call) => {
    try {
      call(0);
    } catch (error) {
      if (error instanceof RangeError) return most;
    }
    return -1;
  });
  throw new Error(`reached ${reached.join(" ")}.`);
}
