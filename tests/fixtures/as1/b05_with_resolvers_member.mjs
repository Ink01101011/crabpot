const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
const r = Promise.withResolvers();
r.promise.then((v) => log('resolved', v));
log('keys', Object.keys(r));
r.resolve('first');
r.resolve('second');
r.reject(new Error('late'));
const r2 = Promise.withResolvers();
r2.promise.catch((e) => log('rejected', e));
r2.reject(new Error('r2'));
log('sync end');
