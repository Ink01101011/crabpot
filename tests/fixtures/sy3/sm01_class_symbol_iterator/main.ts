class Bag {
  items = [3, 1, 2];
  *[Symbol.iterator]() { for (const x of this.items) yield x * 10; }
}
export function probe(): string {
  const b = new Bag();
  const out: number[] = [];
  for (const x of b) out.push(x);
  return JSON.stringify([out, [...b], Array.from(b)]);
}
