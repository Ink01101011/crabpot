interface Hooks {
  tieBreaker?: (a: number, b: number) => number;
  label: (n: number) => string;
  inner: { twice: (n: number) => number };
}

class Holder {
  options: Hooks;
  constructor(options: Hooks) {
    this.options = options;
  }
  run(a: number, b: number): unknown[] {
    const out: unknown[] = [];
    if (this.options.tieBreaker) {
      out.push(this.options.tieBreaker(a, b));
    }
    out.push(this.options.label(a), this.options.inner.twice(b));
    return out;
  }
}

export function probe(): string {
  const h = new Holder({ tieBreaker: (a, b) => b - a, label: (n) => `n=${n}`, inner: { twice: (n) => n * 2 } });
  const bare = new Holder({ label: (n) => String(n), inner: { twice: (n) => n } });
  const out: unknown[] = [h.run(1, 5), bare.run(2, 3)];
  const o: { f?: unknown } = { f: 3 };
  try {
    (o as { f: () => number }).f();
  } catch (e) {
    out.push(e instanceof TypeError ? `TypeError:${(e as Error).message}` : "?");
  }
  const none: { g: () => number } | undefined = undefined;
  try {
    (none as unknown as { g: () => number }).g();
  } catch (e) {
    out.push(e instanceof TypeError ? `TypeError:${(e as Error).message}` : "?");
  }
  return JSON.stringify(out);
}
