class Counter { for = 1; if: number[] = []; }
export function probe(): string {
  const c = new Counter();
  c.for += 5;
  c.for *= 2;
  c.if.push(c.for);
  c.for++;
  const r = c.for--;
  return JSON.stringify([c.for, r, c.if, c]);
}
