const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
const err = new TypeError('te');
Promise.allSettled([Promise.resolve(1), Promise.reject(err), 3, Promise.reject(new Error('plain'))]).then((rs) => {
  for (const r of rs) log(r.status, r.status === 'fulfilled' ? r.value : r.reason, Object.keys(r));
  log('same', rs[1].reason === err);
});
Promise.allSettled([]).then((rs) => log('empty', rs));
log('sync end');
