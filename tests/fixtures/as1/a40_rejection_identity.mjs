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
class MyErr extends Error { constructor(m) { super(m); this.name = 'MyErr'; this.extra = 42; } }
const err = new MyErr('mine');
async function f() { await null; throw err; }
f().catch((e) => log('same object', e === err, e.extra, e instanceof MyErr));
async function g() { throw 17; }
g().catch((e) => log('non-error reason', e, typeof e));
log('sync end');
