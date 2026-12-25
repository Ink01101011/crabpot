class Clock {
  now = 0;
  #timers: { at: number; id: number; fn: () => void }[] = [];
  #id = 0;
  after(ms: number, fn: () => void) {
    this.#timers.push({ at: this.now + ms, id: ++this.#id, fn });
    return this.#id;
  }
  cancel(id: number) { this.#timers = this.#timers.filter((t) => t.id !== id); }
  async advance(ms: number) {
    const end = this.now + ms;
    for (;;) {
      this.#timers.sort((a, b) => a.at - b.at || a.id - b.id);
      const t = this.#timers[0];
      if (!t || t.at > end) break;
      this.#timers.shift();
      this.now = t.at;
      t.fn();
      await null;
    }
    this.now = end;
  }
}
class Deferred<T> {
  resolve!: (v: T) => void;
  reject!: (e: unknown) => void;
  promise: Promise<T>;
  constructor() { this.promise = new Promise<T>((res, rej) => { this.resolve = res; this.reject = rej; }); }
}
function debounce<A extends unknown[]>(clock: Clock, ms: number, fn: (...a: A) => void) {
  let id: number | null = null;
  return (...args: A) => {
    if (id !== null) clock.cancel(id);
    id = clock.after(ms, () => { id = null; fn(...args); });
  };
}
export async function probe() {
  const clock = new Clock();
  const log: string[] = [];
  const save = debounce(clock, 10, (v: string) => log.push(`save ${v}@${clock.now}`));
  const load = debounce(clock, 10, (v: string) => log.push(`load ${v}@${clock.now}`));
  save('a'); load('x');
  await clock.advance(5);
  save('b');
  const d = new Deferred<number>();
  d.promise.then((v) => log.push('then ' + v)).finally(() => log.push('fin'));
  clock.after(7, () => d.resolve(42));
  clock.after(8, () => d.resolve(43));
  await clock.advance(20);
  queueMicrotask(() => log.push('micro'));
  process.nextTick(() => log.push('tick'));
  Promise.resolve().then(() => log.push('p1')).then(() => log.push('p2'));
  setTimeout(() => { log.push('timeout'); setImmediate(() => log.push('immediate')); }, 0);
  log.push('sync');
  await new Promise((r) => setTimeout(r, 5));
  const bad = new Deferred<string>();
  bad.reject(new RangeError('nope'));
  try { await bad.promise; } catch (e) { log.push(String(e)); }
  const defs = [1, 2, 3].map(() => new Deferred<number>());
  const all = Promise.all(defs.map((x) => x.promise));
  [2, 0, 1].forEach((i) => defs[i].resolve(i * i));
  log.push(JSON.stringify(await all), String(await d.promise), String(clock.now));
  async function f(n: number): Promise<number> { if (!n) return 0; const v = await f(n - 1); log.push('depth ' + n); return v + n; }
  const [p, q] = [f(3), f(2)];
  log.push('sum ' + (await p + await q));
  return JSON.stringify(log);
}
