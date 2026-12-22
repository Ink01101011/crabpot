const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (typeof x === 'bigint') return `${x}n`;
  if (typeof x === 'symbol') return x.toString();
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x, (k, v) => v instanceof Error ? `${v.name}: ${v.message}` : v === undefined ? '<undefined>' : v); } catch (e) { return String(x); }
}
async function run() {
  const order = [];
  const p = Promise.resolve(1).then(async (v) => { order.push('h1 ' + v); await null; order.push('h1 after'); return v + 1; });
  const q = p.then(async (v) => { order.push('h2 ' + v); return Promise.resolve(v * 10); });
  const r = await q;
  log('r', r, order);
  const all = await Promise.all([1, 2, 3].map(async (x, i) => { await null; return x * 10 + i; }));
  log('all', all);
  const settled = await Promise.allSettled([async () => 1, async () => { throw new Error('no'); }].map((f) => f()));
  log('settled', settled.map((s) => s.status));
  const first = await Promise.race([2, 1].map(async (x) => { for (let i = 0; i < x; i++) await null; return x; }));
  log('race', first);
}
run().then(() => log('done'));
log('sync end');
