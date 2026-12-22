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
function run(x) { return x > 0 ? x * 2 : Promise.resolve(-x); }
function handle(r) { if (r instanceof Promise) { log('async path'); return r.then((v) => v + 1); } log('sync path'); return r + 1; }
log('sync answer', handle(run(3)));
const out = handle(run(-4));
log('is promise', out instanceof Promise);
out.then((v) => log('async answer', v));
log('sync end');
