const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
Promise.reject(42).catch((e) => log('number', e, typeof e));
Promise.reject('str').then(null, (e) => log('string', e, typeof e));
async function f() { throw 'thrown string'; }
f().catch((e) => log('async throw', e, typeof e));
Promise.reject({ code: 7 }).catch((e) => log('object', e));
Promise.resolve().then(() => { throw 99; }).catch((e) => log('handler throws', e));
log('sync end');
