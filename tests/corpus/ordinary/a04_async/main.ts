class Mutex {
  #tail: Promise<void> = Promise.resolve();
  async lock<T>(fn: () => Promise<T>): Promise<T> {
    const prev = this.#tail;
    let release!: () => void;
    this.#tail = new Promise<void>((r) => (release = r));
    await prev;
    try { return await fn(); } finally { release(); }
  }
}
class Retry {
  attempts: string[] = [];
  async run<T>(label: string, fn: (n: number) => Promise<T>, times = 3): Promise<T> {
    let error: unknown;
    for (let n = 1; n <= times; n++) {
      try { const v = await fn(n); this.attempts.push(`${label}:${n}:ok`); return v; }
      catch (e) { this.attempts.push(`${label}:${n}:${(e as Error).message}`); error = e; }
    }
    throw new AggregateError([error], `${label} failed`);
  }
}
const delay = <T>(ms: number, v: T) => new Promise<T>((r) => setTimeout(() => r(v), ms));
export async function probe() {
  const m = new Mutex();
  const log: string[] = [];
  let balance = 100;
  async function withdraw(n: number) {
    return m.lock(async () => {
      const seen = balance;
      await delay(20, null);
      if (seen < n) { log.push('deny ' + n); return false; }
      balance = seen - n;
      log.push('ok ' + n + ' ' + balance);
      return true;
    });
  }
  const results = await Promise.all([withdraw(60), withdraw(60), withdraw(10)]);
  const r = new Retry();
  const flaky = await r.run('flaky', async (n) => { if (n < 3) throw new Error('boom' + n); return n * 7; });
  let failed = '';
  try { await r.run('dead', () => Promise.reject(new Error('no')), 2); }
  catch (e) { const a = e as AggregateError; failed = `${a.name} ${a.message} ${a.errors.length}`; }
  const order: string[] = [];
  const a = delay(60, 'a').then((v) => { order.push(v); return v.toUpperCase(); });
  const b = delay(20, 'b').then((v) => { order.push(v); throw new TypeError(v); }).catch((e) => e.message + '!');
  const c = (async () => { order.push('c-sync'); await null; order.push('c-after'); return 'c'; })();
  order.push('main');
  const all = await Promise.all([a, b, c, 'plain', 5]);
  for await (const v of [delay(1, 1), 2, delay(0, 3)]) order.push('fa' + v);
  return JSON.stringify([results, balance, log, flaky, r.attempts, failed, order, all]);
}
