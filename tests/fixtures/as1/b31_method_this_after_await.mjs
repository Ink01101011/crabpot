const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
class Counter {
  constructor() { this.n = 0; }
  async bump(by) { const before = this.n; await null; this.n = before + by; return this.n; }
  async run() { await this.bump(1); await this.bump(2); return this.n; }
}
const c = new Counter();
c.run().then((v) => log('run', v, c.n));
const d = new Counter();
Promise.all([d.bump(1), d.bump(10)]).then((v) => log('race on field', v, d.n));
log('sync end');
