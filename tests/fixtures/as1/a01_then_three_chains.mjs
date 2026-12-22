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
const a = Promise.resolve('a'), b = Promise.resolve('b'), c = Promise.resolve('c');
a.then(() => log('a1')).then(() => log('a2')).then(() => log('a3'));
b.then(() => log('b1')).then(() => log('b2')).then(() => log('b3'));
c.then(() => log('c1')).then(() => log('c2')).then(() => log('c3'));
log('sync end');
