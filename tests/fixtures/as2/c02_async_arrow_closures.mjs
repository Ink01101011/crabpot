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
function make(base) {
  let count = 0;
  const inc = async (n) => { count += n; await null; log('inc', base, n, count); return count; };
  const read = async () => count;
  return { inc, read };
}
const a = make('a');
const b = make('b');
a.inc(1).then((v) => log('a1', v));
b.inc(5).then((v) => log('b1', v));
a.inc(2).then((v) => log('a2', v));
a.read().then((v) => log('a get', v));
const fail = async (x) => { if (x > 1) throw new RangeError('big ' + x); return x; };
fail(1).then((v) => log('ok', v));
fail(2).catch((e) => log('caught', e));
const expr = async (x) => x * 2;
expr(21).then((v) => log('expr', v));
log('sync end');
