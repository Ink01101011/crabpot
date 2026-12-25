const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
async function* source(n: number, log: string[]) {
  try {
    for (let i = 1; i <= n; i++) { await sleep(1); log.push('src ' + i); yield i; }
  } finally { log.push('src closed ' + n); }
}
async function* map<T, U>(it: AsyncIterable<T>, f: (x: T) => Promise<U> | U) {
  for await (const x of it) yield await f(x);
}
async function* batch<T>(it: AsyncIterable<T>, size: number) {
  let buf: T[] = [];
  for await (const x of it) {
    buf.push(x);
    if (buf.length === size) { yield buf; buf = []; }
  }
  if (buf.length) yield buf;
}
async function* take<T>(it: AsyncIterable<T>, n: number) {
  if (n <= 0) return 'none';
  for await (const x of it) { yield x; if (--n === 0) break; }
  return 'taken';
}
class Pool {
  active = 0; peak = 0;
  waiting: (() => void)[] = [];
  size: number;
  constructor(size: number) { this.size = size; }
  async run<T>(task: () => Promise<T>): Promise<T> {
    if (this.active >= this.size) await new Promise<void>((r) => this.waiting.push(r));
    this.active++;
    this.peak = Math.max(this.peak, this.active);
    try { return await task(); }
    finally { this.active--; this.waiting.shift()?.(); }
  }
}
export async function probe() {
  const log: string[] = [];
  const out: unknown[] = [];
  for await (const b of batch(take(map(source(20, log), (x) => x * x), 5), 2)) out.push(b);
  const pool = new Pool(2);
  const order: number[] = [];
  const results = await Promise.all([5, 1, 3, 2, 4].map((d, i) => pool.run(async () => {
    await sleep(d * 40);
    order.push(i);
    if (d === 3) throw new Error(`task ${i}`);
    return d * 10;
  }).catch((e: Error) => e.message)));
  out.push(results, order, pool.peak, pool.active);
  const settled = await Promise.allSettled([sleep(1).then(() => 'a'), Promise.reject(new TypeError('b')), 3]);
  out.push(settled.map((s) => (s.status === 'fulfilled' ? s.value : `${s.reason.name}:${s.reason.message}`)));
  out.push(await Promise.race([sleep(30).then(() => 'slow'), sleep(2).then(() => 'fast')]));
  try { await Promise.any([Promise.reject(1), Promise.reject(2)]); }
  catch (e: any) { out.push(e.name, e.errors); }
  const g = take(source(3, log), 1);
  out.push(await g.next(), await g.next(), await g.next());
  out.push(await take(source(1, log), 0).next(), log);
  return JSON.stringify(out);
}
