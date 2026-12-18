type Opt = { a?: number; b?: number };
function msg(f: () => unknown): string {
  try {
    f();
    return "no error";
  } catch (e) {
    return (e as Error).message;
  }
}
class K {
  base: number;
  constructor({ base = 1 }: { base?: number }, [extra]: number[]) {
    this.base = base + extra;
  }
  scale({ by }: { by: number }, { add = 0 }: { add?: number } = {}): number {
    return this.base * by + add;
  }
  static make([a, b]: number[]): K {
    return new K({ base: a }, [b]);
  }
}
export function probe(): string {
  const out: unknown[] = [];
  const k = new K({}, [2]);
  out.push(k.base, k.scale({ by: 3 }), k.scale({ by: 3 }, { add: 4 }), K.make([5, 6]).base);
  out.push(msg(() => k.scale(undefined as unknown as { by: number })), msg(() => new K(null as unknown as Opt, [1])));
  const fns: Array<(o: Opt) => unknown> = [];
  for (const a of [1, 2]) {
    const g = ({ a: inner, b = a }: Opt): unknown => [inner, b, a];
    fns.push(g);
    fns.push(({ b }: Opt) => [b, a]);
  }
  out.push(fns.map((f) => f({ a: 9 })));
  const nested = (items: Array<{ id: number; sub: number[] }>): unknown => {
    const total: number[] = [];
    for (const it of items) {
      total.push(...it.sub.map((s) => s + it.id));
    }
    return items.map(({ id, sub }) => [id, sub.length, total.length]);
  };
  out.push(nested([{ id: 1, sub: [1, 2] }, { id: 2, sub: [] }]));
  return JSON.stringify(out);
}
