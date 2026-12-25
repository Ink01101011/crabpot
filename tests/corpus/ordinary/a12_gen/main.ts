class Ring<T> {
  items: T[] = [];
  head = 0;
  cap: number;
  constructor(cap: number) { this.cap = cap; }
  push(v: T) { if (this.items.length < this.cap) this.items.push(v); else { this.items[this.head] = v; this.head = (this.head + 1) % this.cap; } return this; }
  *[Symbol.iterator]() { for (let i = 0; i < this.items.length; i++) yield this.items[(this.head + i) % this.items.length]; }
}
function* fib() { let [a, b] = [0n, 1n]; for (;;) { yield a; [a, b] = [b, a + b]; } }
function* chunks<T>(xs: Iterable<T>, n: number) { let c: T[] = []; for (const x of xs) { c.push(x); if (c.length === n) { yield c; c = []; } } if (c.length) yield c; }
export function probe() {
  const r = new Ring<number>(3);
  const out: unknown[] = [];
  for (let i = 1; i <= 7; i++) { r.push(i); out.push([...r].join('')); }
  const rings = [new Ring<string>(2), new Ring<string>(4)];
  for (const ch of 'abcdef') for (const x of rings) x.push(ch);
  out.push(rings.map((x) => Array.from(x)), Math.max(...r), [...chunks(r, 2)], [...chunks('hello', 2)].map((c) => c.join('')));
  let n = 0;
  for (const f of fib()) { if (f > 10n ** 18n) { out.push(n, String(f)); break; } n++; }
  const g = fib();
  const [x, y, z] = g;
  out.push(`${x}${y}${z}`, g.next());
  const [first, ...rest] = chunks([1, 2, 3, 4, 5], 2);
  out.push(first, rest);
  for (const v of r) { if (r.items.length < 5) { r.cap = 5; r.push(v * 10); } out.push(v); }
  return JSON.stringify(out);
}
