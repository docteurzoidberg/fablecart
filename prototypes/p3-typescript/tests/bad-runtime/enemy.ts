export interface Enemy {
  life: number;
}

export function hurt(enemy: Enemy, amount: number): void {
  const before: number = enemy.life;
  enemy.life = before - amount;
}
