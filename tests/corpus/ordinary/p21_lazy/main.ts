class Lazy<T> implements Iterable<T> {
  #src: () => Iterator<T>;
  constructor(src: () => Iterator<T>) { this.#src = src; }
  static of<T>(it: Iterable<T>) { return new Lazy<T>(() => it[Symbol.iterator]()); }
  static range(a: number, b = Infinity) { return new Lazy<number>(function* () { for (let i = a; i < b; i++) yield i; }); }
  [Symbol.iterator]() { return this.#src(); }
  map<U>(f: (x: T, i: number) => U) {
    const self = this;
    return new Lazy<U>(function* () { let i = 0; for (const x of self) yield f(x, i++); });
  }
  filter(f: (x: T) => unknown) {
    return new Lazy<T>(() => { const it = this[Symbol.iterator](); return (function* () { for (const x of { [Symbol.iterator]: () => it }) if (f(x)) yield x; })(); });
  }
  take(n: number) {
    const self = this;
    return new Lazy<T>(function* () { if (n <= 0) return; let k = n; for (const x of self) { yield x; if (!--k) return; } });
  }
  zip<U>(other: Iterable<U>) {
    const self = this;
    return new Lazy<[T, U]>(function* () {
      const b = other[Symbol.iterator]();
      for (const a of self) { const { value, done } = b.next(); if (done) return; yield [a, value]; }
    });
  }
  toArray() { return [...this]; }
  get first() { const [x] = this; return x; }
}
function* primes() {
  const found: number[] = [];
  for (let n = 2; ; n++) if (found.every((p) => n % p)) { found.push(n); yield n; }
}
export function probe() {
  let pulls = 0;
  const squares = Lazy.range(1).map((x) => (pulls++, x * x));
  const evens = squares.filter((x) => x % 2 === 0).take(4);
  const out: unknown[] = [evens.toArray(), pulls, evens.toArray(), pulls, squares.first, pulls];
  const gen = primes();
  const p = Lazy.of(gen);
  out.push(p.take(5).toArray(), p.take(3).toArray(), gen.next());
  out.push(Lazy.of('h😀i').zip(Lazy.range(0)).toArray(), Lazy.range(0, 3).zip(Lazy.of([9, 8])).toArray());
  out.push(Math.max(...Lazy.range(0, 50).map((x) => (x * 37) % 101)), new Set(Lazy.of([1, 1, 2])).size, Object.fromEntries(Lazy.range(0, 3).map((i) => ['k' + i, i])));
  const [a, , c = 'def', ...tail] = Lazy.range(10, 12);
  out.push(a, c, tail, Lazy.range(5, 1).first ?? 'empty', Lazy.range(0, 4).map((x, i) => x + i).take(0).toArray());
  function* inner() { const got = yield 1; const more = yield `got ${got}`; return more; }
  function* outer() { const r = yield* inner(); yield 'ret ' + r; }
  const o = outer();
  out.push(o.next('ignored'), o.next('A'), o.next('B'), o.next(), o.next());
  return JSON.stringify(out);
}
