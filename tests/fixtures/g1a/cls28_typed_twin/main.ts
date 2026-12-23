export function sum(n: number): string {
  class Acc {
    total: number;
    constructor(start: number) {
      this.total = start;
    }
    add(k: number): this {
      this.total += k;
      return this;
    }
  }
  const a = new Acc(0);
  for (let i = 0; i < n; i++) a.add(i);
  return `${a.total} ${typeof a.total}`;
}
export function probe(): string {
  return `${sum(4)} | ${sum('3' as any)} | ${sum(2.5)}`;
}
