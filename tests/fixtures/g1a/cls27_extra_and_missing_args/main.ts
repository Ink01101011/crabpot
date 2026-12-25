export function probe(): string {
  class Pair {
    a: unknown;
    b: unknown;
    constructor(a?: unknown, b?: unknown) {
      this.a = a;
      this.b = b;
    }
  }
  const xs = [1, 2, 3];
  const p = new (Pair as any)(1, 2, 3);
  const q = new Pair();
  const r = new Pair(...xs);
  return `${p.a}${p.b} ${q.a} ${q.b} ${r.a}${r.b}`;
}
