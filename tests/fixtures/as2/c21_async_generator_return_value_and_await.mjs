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
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function* ticker(limit) {
  for (let i = 0; i < limit; i++) {
    await sleep(5);
    yield i;
  }
  return Promise.resolve('ticker done');
}
async function* empty() {}
async function main() {
  const it = ticker(3);
  const results = [];
  let r = await it.next();
  while (!r.done) {
    results.push(r.value);
    r = await it.next();
  }
  log('results', results, 'final', r);
  log('empty', await empty().next());
  const values = [];
  for await (const v of ticker(4)) values.push(v * 10);
  log('values', values);
  const g = ticker(2);
  const all = await Promise.all([g.next(), g.next(), g.next(), g.next()]);
  log('all', all);
}
main().then(() => log('main done'));
setTimeout(() => log('timer 7'), 7);
log('sync end');
