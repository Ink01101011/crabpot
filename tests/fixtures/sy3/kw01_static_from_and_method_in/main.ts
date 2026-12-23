class Coll {
  items: number[] = [];
  static from(xs: number[]): Coll { const c = new Coll(); for (const x of xs) c.items.push(x); return c; }
  in(x: number): boolean { return this.items.includes(x); }
}
export function probe(): string {
  const c = Coll.from([1, 2]);
  return JSON.stringify([c.in(1), c.in(5), c.items, typeof Coll.from, Coll.from.name, Object.keys(c)]);
}
