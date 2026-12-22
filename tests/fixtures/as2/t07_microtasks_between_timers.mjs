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
setTimeout(() => { log('t1'); Promise.resolve().then(() => log('t1 micro')); queueMicrotask(() => log('t1 qm')); }, 0);
setTimeout(() => { log('t2'); Promise.resolve().then(() => log('t2 micro')); }, 0);
setImmediate(() => { log('i1'); Promise.resolve().then(() => log('i1 micro')); });
setImmediate(() => log('i2'));
log('sync end');
