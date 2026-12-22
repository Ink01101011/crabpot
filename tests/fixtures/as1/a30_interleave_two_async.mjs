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
async function worker(name, n) { for (let i = 0; i < n; i++) { log(name, i); await null; } log(name, 'done'); return name; }
const a = worker('A', 3);
const b = worker('B', 2);
Promise.all([a, b]).then((v) => log('both', v));
log('sync end');
