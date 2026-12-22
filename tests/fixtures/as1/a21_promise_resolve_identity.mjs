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
const p = Promise.resolve(1);
log('identity', Promise.resolve(p) === p);
const th = { then(r) { log('thenable then called'); r('from thenable'); } };
const q = Promise.resolve(th);
log('resolve(thenable) is promise', q instanceof Promise, q === th);
q.then((v) => log('q', v));
Promise.resolve().then(() => log('t1')).then(() => log('t2')).then(() => log('t3'));
log('sync end');
